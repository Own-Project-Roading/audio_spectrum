// src/main.rs - Entry point

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod app;
mod bg_images;
mod renderer;
mod settings;
mod settings_panel;

use app::AudioSpectrumApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Audio Spectrum Visualizer")
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([400.0, 300.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Audio Spectrum Visualizer",
        options,
        Box::new(|cc| Ok(Box::new(AudioSpectrumApp::new(cc)))),
    )
}
