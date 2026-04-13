// src/settings.rs - App settings and state

use egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct SpectrumColors {
    pub bar_bottom: [u8; 4],
    pub bar_top: [u8; 4],
    pub peak: [u8; 4],
}

impl Default for SpectrumColors {
    fn default() -> Self {
        Self {
            bar_bottom: [0, 255, 255, 255], // 青色
            bar_top: [255, 0, 255, 255],    // 紫色
            peak: [255, 255, 255, 255],     // 白色
        }
    }
}

impl SpectrumColors {
    pub fn bar_bottom_color(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(self.bar_bottom[0], self.bar_bottom[1], self.bar_bottom[2], self.bar_bottom[3])
    }
    pub fn bar_top_color(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(self.bar_top[0], self.bar_top[1], self.bar_top[2], self.bar_top[3])
    }
    pub fn peak_color(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(self.peak[0], self.peak[1], self.peak[2], self.peak[3])
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum BackgroundMode {
    SolidColor,
    Image,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(skip)]
    pub listening: bool,
    #[serde(skip)]
    pub fullscreen: bool,
    pub spectrum_colors: SpectrumColors,
    pub bg_mode: BackgroundMode,
    pub bg_color: [u8; 3],
    pub image_paths: Vec<String>,
    pub image_switch_interval_secs: f32,
    pub show_settings: bool,
    pub spectrum_bins: usize,
    pub gap_ratio: f32,
    pub peak_hold_frames: u32,
    pub peak_decay: f32,
    pub min_bar_height: f32,
    pub keep_awake: bool,
}

const SETTINGS_FILE: &str = "settings.json";

impl Default for Settings {
    fn default() -> Self {
        Self {
            listening: false,
            fullscreen: false,
            spectrum_colors: SpectrumColors::default(),
            bg_mode: BackgroundMode::SolidColor,
            bg_color: [15, 15, 25],
            image_paths: Vec::new(),
            image_switch_interval_secs: 1.0,
            show_settings: false,
            spectrum_bins: 100,
            gap_ratio: 0.1, // 默认 10% 间隔
            peak_hold_frames: 25,
            peak_decay: 0.008,
            min_bar_height: 0.0,
            keep_awake: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        if let Ok(content) = std::fs::read_to_string(SETTINGS_FILE) {
            if let Ok(settings) = serde_json::from_str(&content) {
                return settings;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Ok(content) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(SETTINGS_FILE, content);
        }
    }

    pub fn bg_color32(&self) -> Color32 {
        Color32::from_rgb(self.bg_color[0], self.bg_color[1], self.bg_color[2])
    }
}
