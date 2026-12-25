#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod data;
mod domain;
mod infra;
mod presentation;

use crate::app::controller::SepuluhJariApp;
use crate::infra::fonts::install_system_fonts;
use egui::CornerRadius;
use std::sync::Arc;

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icons/app_icon.png");

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(ICON_PNG_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

fn load_egui_icon(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(ICON_PNG_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    Some(ctx.load_texture("sepuluh_jari_logo", color_img, egui::TextureOptions::LINEAR))
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Sepuluh Jari 1.0")
        .with_inner_size([1020.0, 815.0])
        .with_min_inner_size([880.0, 680.0])
        .with_decorations(false);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Sepuluh Jari 1.0",
        options,
        Box::new(|cc| {
            install_system_fonts(&cc.egui_ctx);
            let mut visuals = egui::Visuals::light();
            visuals.window_corner_radius = CornerRadius::same(3);
            cc.egui_ctx.set_visuals(visuals);
            let icon = load_egui_icon(&cc.egui_ctx);
            Ok(Box::new(SepuluhJariApp::new(icon)))
        }),
    )
}
