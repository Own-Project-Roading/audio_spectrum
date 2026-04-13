// src/renderer.rs - Spectrum bar rendering with glow and peaks

use egui::{Painter, Rect, Color32, Pos2, Vec2};
use crate::settings::SpectrumColors;

pub struct SpectrumRenderer {
    peaks: Vec<f32>,
    peak_hold: Vec<u32>,
    smoothed: Vec<f32>,
    dynamic_max: f32,
}

impl SpectrumRenderer {
    pub fn new(bins: usize) -> Self {
        Self {
            peaks: vec![0.0; bins],
            peak_hold: vec![0; bins],
            smoothed: vec![0.0; bins],
            dynamic_max: 0.01,
        }
    }

    /// 每帧更新平滑值和峰值拖尾
    pub fn update(&mut self, spectrum: &[f32], peak_hold_frames: u32, peak_decay: f32) {
        let bins = spectrum.len();
        if bins == 0 { return; }
        
        if bins != self.peaks.len() {
            self.peaks.resize(bins, 0.0);
            self.peak_hold.resize(bins, 0);
            self.smoothed.resize(bins, 0.0);
        }
        
        // 1. 极速动态增益跟踪 (AGC)
        let frame_max = spectrum.iter().cloned().fold(0.0, f32::max).max(0.0001);
        
        if frame_max > self.dynamic_max {
            // 极速跟进峰值
            self.dynamic_max = self.dynamic_max * 0.1 + frame_max * 0.9;
        } else {
            // 适度回落
            self.dynamic_max = (self.dynamic_max * 0.99).max(0.001);
        }

        // 柱子跳动的 Attack/Release 平滑系数
        let attack = 0.85; 
        let release = 0.12;

        for i in 0..bins {
            // 2. 伪对数映射 (Power scaling): 
            // 使用 x^0.5 (平方根) 或 x^0.4 来增加动态范围
            // 这会让较小的低频信号在视觉上更明显，同时抑制极大的峰值
            let ratio = (spectrum[i] / self.dynamic_max).clamp(0.0, 1.0);
            let target = ratio.powf(0.6); // 0.6 是一个比较均衡的压缩系数
            
            // 3. 平滑处理
            if target > self.smoothed[i] {
                self.smoothed[i] = self.smoothed[i] * (1.0 - attack) + target * attack;
            } else {
                self.smoothed[i] = self.smoothed[i] * (1.0 - release) + target * release;
            }

            if self.smoothed[i] >= self.peaks[i] {
                self.peaks[i] = self.smoothed[i];
                self.peak_hold[i] = peak_hold_frames;
            } else if self.peak_hold[i] > 0 {
                self.peak_hold[i] -= 1;
            } else {
                self.peaks[i] = (self.peaks[i] - peak_decay).max(0.0);
            }
        }
    }

    /// 在指定矩形内绘制频谱（不含控制栏区域）
    pub fn draw(&self, painter: &Painter, rect: Rect, colors: &SpectrumColors, gap_ratio: f32, min_bar_height: f32) {
        let bins = self.smoothed.len();
        if bins == 0 { return; }

        let total_width = rect.width();
        let max_height = rect.height();
        
        let bar_w = (total_width * (1.0 - gap_ratio)) / bins as f32;
        let gap = if bins > 1 {
            (total_width * gap_ratio) / (bins - 1) as f32
        } else {
            0.0
        };

        let start_x = rect.left();

        for i in 0..bins {
            // 此时 self.smoothed[i] 已经是归一化后的 0.0 ~ 1.0 值
            let norm = self.smoothed[i].clamp(0.0, 1.0);
            
            let bar_h = (norm * (max_height - min_bar_height) + min_bar_height).max(min_bar_height);
            if bar_h < 0.0001 && norm < 0.0001 { continue; }

            let x = start_x + i as f32 * (bar_w + gap);
            
            // 1. 仅绘制主体柱体，彻底取消任何背景阴影或发光层
            let color = lerp_color(colors.bar_bottom_color(), colors.bar_top_color(), norm);
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(x, rect.bottom() - bar_h), Vec2::new(bar_w, bar_h)),
                0.0,
                color,
            );

            // 2. 峰值线（也取消微光层）
            let peak_norm = self.peaks[i].clamp(0.0, 1.0);
            if peak_norm > 0.01 {
                let py = rect.bottom() - (peak_norm * (max_height - min_bar_height) + min_bar_height);
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x, py - 2.0), Vec2::new(bar_w, 2.0)),
                    0.0,
                    colors.peak_color(),
                );
            }
        }
    }

    /// 当未监听时，快速将所有值归零（停止残留动画）
    pub fn reset(&mut self) {
        self.smoothed.iter_mut().for_each(|v| *v = 0.0);
        self.peaks.iter_mut().for_each(|v| *v = 0.0);
        self.peak_hold.iter_mut().for_each(|v| *v = 0);
        self.dynamic_max = 0.01;
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}
