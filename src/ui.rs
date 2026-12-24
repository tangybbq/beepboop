//! The window: a row of lamps showing the load, and controls for the sound.

use std::sync::Arc;

use eframe::egui::{self, Color32, Rect, Sense, Stroke, pos2, vec2};

use crate::audio::Controls;
use crate::load::LoadMeter;

const LAMPS: u8 = 20;
const LIT: Color32 = Color32::from_rgb(255, 176, 32);
const UNLIT: Color32 = Color32::from_rgb(62, 46, 22);

struct Window {
    controls: Arc<Controls>,
    /// Whether the load is made up, by `--load`.
    simulated: bool,
    sound: bool,
    volume: f32,
    quiet_load: f32,
}

/// Show the window, and return once it is closed.
pub fn run(controls: Arc<Controls>, simulated: bool) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([380.0, 190.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Beep Boop",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(Window {
                sound: true,
                volume: controls.volume.get(),
                quiet_load: controls.quiet_load.get(),
                controls,
                simulated,
            }))
        }),
    )
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| self.contents(ui));
        // Redraw only as often as the load changes. Drawing constantly would
        // itself add to the load.
        ui.ctx().request_repaint_after(LoadMeter::INTERVAL);
    }
}

impl Window {
    fn contents(&mut self, ui: &mut egui::Ui) {
        let load = self.controls.load.get();

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.heading(format!("CPU {:.0}%", load * 100.0));
            if self.simulated {
                ui.weak("simulated");
            }
        });
        lamps(ui, load, self.quiet_load);
        ui.add_space(8.0);

        egui::Grid::new("controls")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Sound");
                ui.checkbox(&mut self.sound, "On");
                ui.end_row();

                ui.label("Volume");
                ui.add_enabled(self.sound, percent_slider(&mut self.volume, 1.0));
                ui.end_row();

                ui.label("Silent at or below");
                ui.add(percent_slider(&mut self.quiet_load, 0.5));
                ui.end_row();
            });

        let volume = if self.sound { self.volume } else { 0.0 };
        self.controls.volume.set(volume);
        self.controls.quiet_load.set(self.quiet_load);
    }
}

fn percent_slider(value: &mut f32, max: f32) -> egui::Slider<'_> {
    egui::Slider::new(value, 0.0..=max)
        .step_by(0.01)
        .custom_formatter(|value, _| format!("{:.0}%", value * 100.0))
        .custom_parser(|text| {
            let percent: f64 = text.trim().trim_end_matches('%').parse().ok()?;
            Some(percent / 100.0)
        })
}

/// Draw the load as a row of lamps, with a tick where the sound begins.
fn lamps(ui: &mut egui::Ui, load: f32, quiet_load: f32) {
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let painter = ui.painter();
    let spacing = area.width() / f32::from(LAMPS);

    for lamp in 0..LAMPS {
        let rect = Rect::from_min_size(
            pos2(area.left() + f32::from(lamp) * spacing + 1.5, area.top()),
            vec2(spacing - 3.0, 20.0),
        );
        painter.rect_filled(rect, 2.0, UNLIT.lerp_to_gamma(LIT, brightness(load, lamp)));
    }

    let x = area.left() + quiet_load * area.width();
    let tick = Stroke::new(2.0, ui.visuals().text_color());
    painter.vline(x, area.top() + 22.0..=area.bottom(), tick);
}

/// How brightly a lamp is lit, from 0 to 1. The last lit lamp is partly lit.
fn brightness(load: f32, lamp: u8) -> f32 {
    (load * f32::from(LAMPS) - f32::from(lamp)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_light_from_the_left() {
        assert_eq!(brightness(0.0, 0), 0.0);
        assert_eq!(brightness(1.0, LAMPS - 1), 1.0);
        assert_eq!(brightness(0.5, 9), 1.0);
        assert_eq!(brightness(0.5, 10), 0.0);
        assert!((brightness(0.125, 2) - 0.5).abs() < 0.001);
    }
}
