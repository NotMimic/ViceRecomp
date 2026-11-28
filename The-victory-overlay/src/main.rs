use eframe::egui;
use std::time::Instant;

const CYAN: egui::Color32 = egui::Color32::from_rgb(92, 226, 239);
const PINK: egui::Color32 = egui::Color32::from_rgb(239, 112, 195);
const MUTED: egui::Color32 = egui::Color32::from_rgb(157, 166, 187);

struct OverlayApp {
    started: Instant,
    visible: bool,
    shader_open: bool,
    opacity: f32,
    scale: f32,
}

impl Default for OverlayApp {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            visible: true,
            shader_open: true,
            opacity: 0.96,
            scale: 1.0,
        }
    }
}

impl OverlayApp {
    fn metric(ui: &mut egui::Ui, label: &str, value: &str) {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).size(9.5).color(MUTED));
            ui.label(egui::RichText::new(value).size(13.0).strong().color(egui::Color32::WHITE));
        });
    }

    fn bar(ui: &mut egui::Ui, label: &str, value: &str, fraction: f32, color: egui::Color32) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).size(10.5).color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(value).size(10.5).strong().color(egui::Color32::WHITE));
            });
        });
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 5.0),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(rect, 3.0, egui::Color32::from_rgb(43, 48, 66));
        let fill = egui::Rect::from_min_size(
            rect.min,
            egui::vec2(rect.width() * fraction.clamp(0.0, 1.0), rect.height()),
        );
        ui.painter().rect_filled(fill, 3.0, color);
    }
}

impl eframe::App for OverlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
            self.visible = !self.visible;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let t = self.started.elapsed().as_secs_f32();
        let fps = 144.0 + (t * 1.35).sin() * 7.0;
        let frame_ms = 1000.0 / fps;
        let gpu = 68.0 + (t * 0.8).sin() * 5.0;
        let cpu = 42.0 + (t * 1.1).cos() * 4.0;
        let cache = 92.0 + (t * 0.25).sin() * 1.0;
        let translated = 2.4 + (t * 0.7).sin().abs() * 0.6;

        ctx.request_repaint_after(std::time::Duration::from_millis(80));

        egui::TopBottomPanel::bottom("controls").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("PREVIEW CONTROLS").strong().color(CYAN).size(10.0));
                ui.label(egui::RichText::new("F3: show/hide").color(MUTED).size(10.0));
                ui.separator();
                ui.label(egui::RichText::new("Opacity").color(MUTED).size(10.0));
                ui.add(egui::Slider::new(&mut self.opacity, 0.55..=1.0).show_value(false));
                ui.label(egui::RichText::new("Scale").color(MUTED).size(10.0));
                ui.add(egui::Slider::new(&mut self.scale, 0.8..=1.2).show_value(false));
                ui.checkbox(&mut self.shader_open, "Shader details");
            });
        });

        if !self.visible {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("HUD HIDDEN  ·  PRESS F3").size(18.0).color(CYAN).strong());
                });
            });
            return;
        }

        let alpha = (244.0 * self.opacity).round() as u8;
        let panel = egui::Color32::from_rgba_premultiplied(
            (13.0 * self.opacity) as u8,
            (17.0 * self.opacity) as u8,
            (31.0 * self.opacity) as u8,
            alpha,
        );
        let width = 280.0 * self.scale;
        egui::Area::new("vicerecomp_hud".into())
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-24.0, 24.0))
            .interactable(true)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(panel)
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(99, 63, 119)))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(width - 24.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("V").size(23.0).strong().color(PINK));
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("ViceRecomp").size(16.0).strong().color(egui::Color32::WHITE));
                                ui.label(egui::RichText::new("PERFORMANCE HUD").size(8.5).strong().color(CYAN));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new("DEMO").size(9.0).strong().color(PINK));
                            });
                        });
                        ui.add_space(7.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(format!("{fps:.0}")).size(38.0).strong().color(CYAN));
                                ui.label(egui::RichText::new("FPS").size(9.0).strong().color(MUTED));
                            });
                            ui.add_space(18.0);
                            ui.vertical(|ui| {
                                ui.add_space(7.0);
                                ui.label(egui::RichText::new(format!("{frame_ms:.2} ms")).size(16.0).strong().color(egui::Color32::WHITE));
                                ui.label(egui::RichText::new("FRAME TIME").size(9.0).color(MUTED));
                                ui.add_space(5.0);
                                ui.label(egui::RichText::new(format!("GPU render: {:.2} ms", frame_ms * 0.88)).size(10.0).color(MUTED));
                            });
                        });
                        ui.add_space(5.0);
                        ui.separator();
                        ui.label(egui::RichText::new("SYSTEM PERFORMANCE").size(9.0).strong().color(PINK));
                        ui.add_space(4.0);
                        egui::Grid::new("system_metrics").num_columns(2).spacing([20.0, 7.0]).show(ui, |ui| {
                            Self::metric(ui, "GPU LOAD", &format!("{gpu:.0}%"));
                            Self::metric(ui, "CPU LOAD", &format!("{cpu:.0}%"));
                            ui.end_row();
                            Self::metric(ui, "GPU TEMP", "64 °C");
                            Self::metric(ui, "VRAM", "5.2 / 12 GB");
                            ui.end_row();
                            Self::metric(ui, "RAM", "10.4 / 32 GB");
                            Self::metric(ui, "RENDER API", "D3D12");
                            ui.end_row();
                        });
                        ui.add_space(5.0);
                        Self::bar(ui, "VRAM", "5.2 / 12 GB", 5.2 / 12.0, CYAN);
                        ui.add_space(4.0);
                        Self::bar(ui, "RAM", "10.4 / 32 GB", 10.4 / 32.0, PINK);
                        ui.add_space(7.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("SHADER STATISTICS").size(10.0).strong().color(CYAN));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(if self.shader_open { "−" } else { "+" }).clicked() {
                                    self.shader_open = !self.shader_open;
                                }
                            });
                        });
                        if self.shader_open {
                            ui.add_space(4.0);
                            egui::Grid::new("shader_metrics").num_columns(2).spacing([14.0, 5.0]).show(ui, |ui| {
                                Self::metric(ui, "PIPELINES SEEN", "60,000");
                                Self::metric(ui, "PENDING", "124");
                                ui.end_row();
                                Self::metric(ui, "VERTEX SHADERS", "1,240");
                                Self::metric(ui, "PIXEL SHADERS", "2,860");
                                ui.end_row();
                                Self::metric(ui, "COMPUTE SHADERS", "420");
                                Self::metric(ui, "CACHE HIT RATE", &format!("{cache:.0}%"));
                                ui.end_row();
                            });
                            ui.add_space(4.0);
                            Self::bar(ui, "SHADER CACHE", &format!("{cache:.0}%"), cache / 100.0, PINK);
                            ui.add_space(5.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("TRANSLATION").size(9.5).color(MUTED));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(format!("{translated:.2} ms avg")).size(10.0).strong().color(egui::Color32::WHITE));
                                });
                            });
                            ui.label(egui::RichText::new("Shader figures are sample data in this preview").size(8.5).italics().color(MUTED));
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("F3  HIDE HUD").size(8.5).color(MUTED));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new("VICE CITY THEME").size(8.5).color(PINK));
                            });
                        });
                    });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([600.0, 420.0])
            .with_title("ViceRecomp Overlay — Rust Preview"),
        ..Default::default()
    };
    eframe::run_native(
        "ViceRecomp Overlay",
        options,
        Box::new(|_cc| Ok(Box::<OverlayApp>::default())),
    )
}
