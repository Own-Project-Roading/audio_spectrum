// src/settings_panel.rs - Settings UI panel

use egui::{Ui, Context, Color32};
use crate::settings::{Settings, BackgroundMode};

pub fn show_settings_panel(
    ctx: &Context,
    settings: &mut Settings,
    images_dirty: &mut bool,
    bins_dirty: &mut bool,
) -> bool {
    let mut open = settings.show_settings;
    let mut changed = false;
    egui::Window::new("⚙ 设置")
        .open(&mut open)
        .resizable(true)
        .min_width(300.0)
        .show(ctx, |ui| {
            changed = draw_settings(ui, settings, images_dirty, bins_dirty);
        });
    settings.show_settings = open;
    changed
}

fn draw_settings(ui: &mut Ui, settings: &mut Settings, images_dirty: &mut bool, bins_dirty: &mut bool) -> bool {
    let mut changed = false;
    ui.heading("📊 频谱显示");
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("频谱数量:");
        if ui.add(egui::Slider::new(&mut settings.spectrum_bins, 1..=300)).changed() {
            *bins_dirty = true;
            changed = true;
        }
    });

    ui.horizontal(|ui| {
        ui.label("频谱间隔比例:");
        if ui.add(egui::Slider::new(&mut settings.gap_ratio, 0.0..=0.75).suffix("%").custom_formatter(|n, _| format!("{:.0}", n * 100.0))).changed() {
            changed = true;
        }
    });

    ui.horizontal(|ui| {
        ui.label("频谱最小高度(px):");
        if ui.add(egui::Slider::new(&mut settings.min_bar_height, 0.0..=100.0)).changed() {
            changed = true;
        }
    });

    ui.add_space(10.0);
    ui.heading("✨ 视觉特效");
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("峰值持有时间(帧):");
        if ui.add(egui::Slider::new(&mut settings.peak_hold_frames, 0..=100)).changed() {
            changed = true;
        }
    });

    ui.horizontal(|ui| {
        ui.label("峰值下降速度:");
        if ui.add(egui::Slider::new(&mut settings.peak_decay, 0.001..=0.05).logarithmic(true)).changed() {
            changed = true;
        }
    });

    ui.add_space(10.0);
    ui.heading("🎨 频谱颜色");
    ui.separator();

    if color_row(ui, "柱底色", &mut settings.spectrum_colors.bar_bottom) { changed = true; }
    if color_row(ui, "柱顶色", &mut settings.spectrum_colors.bar_top) { changed = true; }
    if color_row(ui, "峰值色", &mut settings.spectrum_colors.peak) { changed = true; }

    ui.add_space(10.0);
    ui.heading("🖼 背景设置");
    ui.separator();

    ui.horizontal(|ui| {
        if ui.selectable_value(&mut settings.bg_mode, BackgroundMode::SolidColor, "纯色").changed() {
            changed = true;
        }
        if ui.selectable_value(&mut settings.bg_mode, BackgroundMode::Image, "图片").changed() {
            changed = true;
        }
    });

    match settings.bg_mode {
        BackgroundMode::SolidColor => {
            ui.horizontal(|ui| {
                ui.label("背景颜色:");
                let mut c = Color32::from_rgb(settings.bg_color[0], settings.bg_color[1], settings.bg_color[2]);
                if ui.color_edit_button_srgba(&mut c).changed() {
                    settings.bg_color = [c.r(), c.g(), c.b()];
                    changed = true;
                }
            });
        }
        BackgroundMode::Image => {
            if ui.button("➕ 添加图片").clicked() {
                if let Some(paths) = rfd::FileDialog::new()
                    .add_filter("图片", &["png", "jpg", "jpeg", "webp", "bmp"])
                    .pick_files()
                {
                    for p in paths {
                        if let Some(s) = p.to_str() {
                            settings.image_paths.push(s.to_string());
                            *images_dirty = true;
                            changed = true;
                        }
                    }
                }
            }

            let mut remove_idx = None;
            for (i, path) in settings.image_paths.iter().enumerate() {
                ui.horizontal(|ui| {
                    let name = std::path::Path::new(path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(path);
                    ui.label(format!("{}. {}", i + 1, name));
                    if ui.small_button("🗑").clicked() {
                        remove_idx = Some(i);
                    }
                });
            }
            if let Some(i) = remove_idx {
                settings.image_paths.remove(i);
                *images_dirty = true;
                changed = true;
            }

            if settings.image_paths.len() > 1 {
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.label("切换间隔(秒):");
                    if ui.add(egui::Slider::new(&mut settings.image_switch_interval_secs, 0.5..=30.0)).changed() {
                        changed = true;
                    }
                });
            }
        }
    }

    ui.add_space(10.0);
    ui.heading("🖥 系统设置");
    ui.separator();

    ui.horizontal(|ui| {
        if ui.checkbox(&mut settings.keep_awake, "开启监听时禁止系统休眠").changed() {
            changed = true;
        }
    });

    changed
}

fn color_row(ui: &mut Ui, label: &str, rgba: &mut [u8; 4]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(format!("{label}:"));
        let mut c = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
        if ui.color_edit_button_srgba(&mut c).changed() {
            rgba[0] = c.r(); rgba[1] = c.g(); rgba[2] = c.b(); rgba[3] = c.a();
            changed = true;
        }
    });
    changed
}
