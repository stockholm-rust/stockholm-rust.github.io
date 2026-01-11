use eframe::egui;

pub struct StockholmRustApp {
    ferris_texture: Option<egui::TextureHandle>,
}

impl StockholmRustApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self {
            ferris_texture: None,
        }
    }

    fn load_ferris_texture(&mut self, ctx: &egui::Context) -> &egui::TextureHandle {
        self.ferris_texture.get_or_insert_with(|| {
            let image_bytes = include_bytes!("../assets/ferris.png");
            let image = image::load_from_memory(image_bytes).expect("Failed to load image");
            let size = [image.width() as _, image.height() as _];
            let rgba = image.to_rgba8();
            let pixels = rgba.as_flat_samples();
            ctx.load_texture(
                "ferris",
                egui::ColorImage::from_rgba_unmultiplied(size, pixels.as_slice()),
                egui::TextureOptions::LINEAR,
            )
        })
    }
}

impl eframe::App for StockholmRustApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |_ui| {});

        // Ferris image window in top left
        let texture = self.load_ferris_texture(ctx);
        egui::Window::new("Ferris")
            .id(egui::Id::new("ferris_window"))
            .title_bar(false)
            .resizable(false)
            .default_pos([20.0, 20.0])
            .show(ctx, |ui| {
                ui.image((texture.id(), egui::vec2(150.0, 150.0)));
            });

        // Coming Soon window centered
        let center = ctx.input(|i| i.viewport_rect().center());

        egui::Window::new("Stockholm Rust")
            .id(egui::Id::new("main_window_v3"))
            .collapsible(true)
            .resizable(false)
            .default_size([300.0, 100.0])
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(center)
            .show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.heading("Coming Soon");
                });
            });

        // Discord invite window - bottom right
        let viewport = ctx.input(|i| i.viewport_rect());
        egui::Window::new("main.rs")
            .id(egui::Id::new("discord_window"))
            .collapsible(true)
            .resizable(false)
            .pivot(egui::Align2::RIGHT_BOTTOM)
            .default_pos([viewport.max.x - 20.0, viewport.max.y - 20.0])
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(30, 30, 30))
                    .inner_margin(12.0)
                    .corner_radius(4.0)
                    .show(ui, |ui| {
                        ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(86, 156, 86));
                        ui.monospace("// TODO: Join us on Discord!");
                        ui.add_space(4.0);

                        ui.horizontal(|ui| {
                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(197, 134, 192));
                            ui.monospace("fn");
                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(220, 220, 170));
                            ui.monospace(" join");
                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(212, 212, 212));
                            ui.monospace("() {");
                        });

                        ui.horizontal(|ui| {
                            ui.add_space(16.0);
                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(212, 212, 212));
                            ui.monospace("open(");
                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(206, 145, 120));
                            ui.hyperlink_to("\"discord.gg/3pxp4J36\"", "https://discord.gg/3pxp4J36");
                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(212, 212, 212));
                            ui.monospace(");");
                        });

                        ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(212, 212, 212));
                        ui.monospace("}");
                    });
            });
    }
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start(canvas_id: &str) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast;

    console_error_panic_hook::set_once();
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    let document = web_sys::window()
        .expect("no window")
        .document()
        .expect("no document");
    let canvas = document
        .get_element_by_id(canvas_id)
        .expect("canvas not found")
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .expect("element is not a canvas");

    let web_options = eframe::WebOptions::default();

    eframe::WebRunner::new()
        .start(
            canvas,
            web_options,
            Box::new(|cc| Ok(Box::new(StockholmRustApp::new(cc)))),
        )
        .await?;

    Ok(())
}
