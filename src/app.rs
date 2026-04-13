// src/app.rs - Main application state and UI loop

use egui::{Context, Rect, Vec2, Pos2, Color32, Sense, FontId, Align2};
use parking_lot::Mutex;
use std::sync::Arc;

use crate::audio::AudioCapture;
use crate::bg_images::BgImageManager;
use crate::renderer::SpectrumRenderer;
use crate::settings::Settings;
use crate::settings_panel::show_settings_panel;

const CTRL_BAR_H: f32 = 52.0;

fn setup_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates: &[&str] = &[
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "C:/Windows/Fonts/simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/wqy-microhei/wqy-microhei.ttc",
    ];
    for path in candidates {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert("cjk".to_owned(), egui::FontData::from_owned(data));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(family).or_default().insert(0, "cjk".to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

pub struct AudioSpectrumApp {
    settings: Settings,
    audio: AudioCapture,
    spectrum: Arc<Mutex<Vec<f32>>>,
    renderer: SpectrumRenderer,
    bg_manager: BgImageManager,
    images_dirty: bool,
    bins_dirty: bool,
    error_msg: Option<String>,
    ctrl_visible: bool,
    ctrl_hover_timer: f32,
}

impl AudioSpectrumApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let settings = Settings::load();
        let spectrum = Arc::new(Mutex::new(vec![0.0f32; settings.spectrum_bins]));
        Self {
            audio: AudioCapture::new(Arc::clone(&spectrum)),
            spectrum,
            renderer: SpectrumRenderer::new(settings.spectrum_bins),
            settings,
            bg_manager: BgImageManager::new(),
            images_dirty: true, // 加载后标记为需要刷新背景图
            bins_dirty: false,
            error_msg: None,
            ctrl_visible: true,
            ctrl_hover_timer: 3.0,
        }
    }

    fn toggle_listen(&mut self) {
        if self.settings.listening {
            self.audio.stop();
            self.renderer.reset();
            self.settings.listening = false;
        } else {
            match self.audio.start(self.settings.spectrum_bins, self.settings.keep_awake) {
                Ok(_) => self.settings.listening = true,
                Err(e) => self.error_msg = Some(e),
            }
        }
        self.settings.save();
    }

    /// 用独立 painter（指定 layer）绘制背景
    fn paint_background(&mut self, ctx: &Context, painter: &egui::Painter, rect: Rect) {
        use crate::settings::BackgroundMode;

        if self.images_dirty {
            self.bg_manager.load_images(&self.settings.image_paths, ctx);
            self.images_dirty = false;
        }

        match self.settings.bg_mode {
            BackgroundMode::SolidColor => {
                painter.rect_filled(rect, 0.0, self.settings.bg_color32());
            }
            BackgroundMode::Image => {
                self.bg_manager.update(self.settings.image_switch_interval_secs);
                if let Some(tex) = self.bg_manager.current_texture() {
                    painter.image(
                        tex.id(), rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    painter.rect_filled(rect, 0.0, self.settings.bg_color32());
                }
            }
        }
    }
}

impl eframe::App for AudioSpectrumApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // ── 0. 处理关键配置变更（如分桶数切换） ──
        if self.bins_dirty {
            // 1. 强制锁住共享 buffer 并立即调整大小（必须使用 .lock() 确保原子性）
            {
                let mut s = self.spectrum.lock();
                *s = vec![0.0; self.settings.spectrum_bins];
            }
            // 2. 重置渲染器状态，防止旧分桶数据残留
            self.renderer.reset();

            if self.settings.listening {
                self.audio.stop();
                match self.audio.start(self.settings.spectrum_bins, self.settings.keep_awake) {
                    Ok(_) => {}
                    Err(e) => self.error_msg = Some(e),
                }
            }
            self.bins_dirty = false;
        }

        // 处理 ESC 键退出全屏
        if self.settings.fullscreen && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.settings.fullscreen = false;
            self.settings.save();
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }

        // 同步全屏状态
        #[cfg(not(target_arch = "wasm32"))]
        {
            let is_full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            if is_full != self.settings.fullscreen {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.settings.fullscreen));
            }
        }

        // 更新频谱数据
        if self.settings.listening {
            let data = self.spectrum.lock().clone();
            self.renderer.update(&data, self.settings.peak_hold_frames, self.settings.peak_decay);
            ctx.request_repaint();
        }

        // 全屏时鼠标静止 3 秒后隐藏控制栏
        let mouse_moved = ctx.input(|i| i.pointer.delta().length() > 1.0);
        let mouse_in_window = ctx.input(|i| i.pointer.has_pointer());

        if mouse_moved || mouse_in_window {
            self.ctrl_visible = true;
            self.ctrl_hover_timer = 3.0;
        }
        let dt = ctx.input(|i| i.unstable_dt).min(0.1);
        if self.settings.fullscreen {
            if self.ctrl_hover_timer > 0.0 {
                self.ctrl_hover_timer -= dt;
                ctx.request_repaint();
            }
            if self.ctrl_hover_timer <= 0.0 {
                self.ctrl_visible = false;
            }
        } else {
            self.ctrl_visible = true;
            self.ctrl_hover_timer = 3.0;
        }

        let show_ctrl = !self.settings.fullscreen || self.ctrl_visible;

        // ── CentralPanel 处理 UI 交互与渲染 ──
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();

                // 0. 强制清除整个窗口背景，彻底解决“多层残留”问题
                painter.rect_filled(rect, 0.0, self.settings.bg_color32());

                let spectrum_rect = if self.settings.fullscreen {
                    rect // 全屏时频谱图占满整个窗口
                } else if show_ctrl {
                    Rect::from_min_size(
                        rect.min,
                        Vec2::new(rect.width(), rect.height() - CTRL_BAR_H),
                    )
                } else {
                    rect
                };

                // 1. 绘制背景
                self.paint_background(ctx, &painter, spectrum_rect);

                // 2. 绘制频谱（仅监听时）
                if self.settings.listening {
                    self.renderer.draw(
                        &painter, 
                        spectrum_rect, 
                        &self.settings.spectrum_colors, 
                        self.settings.gap_ratio, 
                        self.settings.min_bar_height,
                    );
                }

                // 3. 控制栏背景
                let ctrl_rect = if show_ctrl {
                    let r = Rect::from_min_size(
                        Pos2::new(rect.left(), spectrum_rect.bottom()),
                        Vec2::new(rect.width(), CTRL_BAR_H),
                    );
                    painter.rect_filled(r, 0.0, Color32::from_rgb(12, 12, 20));
                    Some(r)
                } else {
                    None
                };

                // 4. 错误提示背景与文字
                if let Some(ref err) = self.error_msg {
                    let r = Rect::from_center_size(
                        Pos2::new(rect.center().x, rect.top() + 44.0),
                        Vec2::new(440.0, 40.0),
                    );
                    painter.rect_filled(r, 8.0, Color32::from_rgba_unmultiplied(180, 30, 30, 230));
                    painter.text(
                        r.center(), Align2::CENTER_CENTER,
                        format!("⚠ {}", err),
                        FontId::proportional(13.5),
                        Color32::WHITE,
                    );
                    
                    // 交互：点击消除错误
                    if ui.allocate_rect(r, Sense::click()).clicked() {
                        self.error_msg = None;
                    }
                    ctx.request_repaint_after(std::time::Duration::from_secs(4));
                }

                // 5. 控制栏按钮交互
                if let Some(r) = ctrl_rect {
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(r), |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.add_space(16.0);

                            // 监听开关
                            let listen_label = if self.settings.listening { "⏹  停止监听" } else { "▶  开始监听" };
                            let listen_color = if self.settings.listening {
                                Color32::from_rgb(210, 55, 55)
                            } else {
                                Color32::from_rgb(40, 185, 100)
                            };
                            if ui.add(
                                egui::Button::new(egui::RichText::new(listen_label).size(14.0))
                                    .fill(listen_color)
                                    .min_size(Vec2::new(120.0, 34.0))
                            ).clicked() {
                                self.toggle_listen();
                            }

                            ui.add_space(10.0);

                            // 设置按钮
                            if ui.add(
                                egui::Button::new(egui::RichText::new("⚙  设置").size(14.0))
                                    .fill(Color32::from_rgba_unmultiplied(60, 60, 80, 220))
                                    .min_size(Vec2::new(80.0, 34.0))
                            ).clicked() {
                                self.settings.show_settings = !self.settings.show_settings;
                            }

                            ui.add_space(10.0);

                            // 全屏切换
                            let fs_icon = if self.settings.fullscreen { "⊠  退出全屏" } else { "⛶  全屏" };
                            if ui.add(
                                egui::Button::new(egui::RichText::new(fs_icon).size(14.0))
                                    .fill(Color32::from_rgba_unmultiplied(60, 60, 80, 220))
                                    .min_size(Vec2::new(100.0, 34.0))
                            ).clicked() {
                                self.settings.fullscreen = !self.settings.fullscreen;
                                self.settings.save();
                            }
                        });
                    });
                }
            });

        // 设置面板（浮窗）
        if self.settings.show_settings {
            let mut images_dirty = false;
            let mut bins_dirty = false;
            if show_settings_panel(ctx, &mut self.settings, &mut images_dirty, &mut bins_dirty) {
                self.settings.save();
                if self.settings.listening {
                    self.audio.update_keep_awake(self.settings.keep_awake);
                }
            }
            if images_dirty { self.images_dirty = true; }
            if bins_dirty { self.bins_dirty = true; }
        }
    }
}
