#[cfg(not(target_arch = "wasm32"))]
use eframe::egui;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Stockholm Rust")
            .with_inner_size(egui::vec2(960.0, 640.0)),
        ..Default::default()
    };

    eframe::run_native(
        "Stockholm Rust",
        native_options,
        Box::new(|cc| Ok(Box::new(stockholm_rust_website::StockholmRustApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
