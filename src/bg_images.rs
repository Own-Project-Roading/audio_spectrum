// src/bg_images.rs - Background image loading and cycling

use egui::{ColorImage, TextureHandle, Context};
use std::time::Instant;

pub struct BgImageManager {
    textures: Vec<TextureHandle>,
    current_idx: usize,
    last_switch: Instant,
}

impl BgImageManager {
    pub fn new() -> Self {
        Self {
            textures: Vec::new(),
            current_idx: 0,
            last_switch: Instant::now(),
        }
    }

    pub fn load_images(&mut self, paths: &[String], ctx: &Context) {
        self.textures.clear();
        self.current_idx = 0;
        for path in paths {
            if let Ok(img) = image::open(path) {
                let img = img.to_rgba8();
                let (w, h) = img.dimensions();
                let pixels: Vec<egui::Color32> = img.pixels()
                    .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                    .collect();
                let color_image = ColorImage { size: [w as usize, h as usize], pixels };
                let handle = ctx.load_texture(
                    format!("bg_{}", path),
                    color_image,
                    egui::TextureOptions::LINEAR,
                );
                self.textures.push(handle);
            }
        }
    }

    pub fn update(&mut self, interval_secs: f32) {
        if self.textures.len() > 1 && self.last_switch.elapsed().as_secs_f32() >= interval_secs {
            self.current_idx = (self.current_idx + 1) % self.textures.len();
            self.last_switch = Instant::now();
        }
    }

    pub fn current_texture(&self) -> Option<&TextureHandle> {
        self.textures.get(self.current_idx)
    }
}
