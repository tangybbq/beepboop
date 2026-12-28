//! The window: a row of lamps showing the load, and controls for the sound.

use std::sync::Arc;
use std::time::Duration;

use cpal::Stream;
use eframe::Storage;
use eframe::egui::{self, Color32, Rect, Sense, Stroke, pos2, vec2};

use crate::audio::{self, Controls};
use crate::load::LoadMeter;
use crate::synth::QUIET_LOAD;

const LAMPS: u8 = 20;
const LIT: Color32 = Color32::from_rgb(255, 176, 32);
const UNLIT: Color32 = Color32::from_rgb(62, 46, 22);

/// The highest load that the sound can be set to start above.
const MAX_QUIET_LOAD: f32 = 0.5;

/// What the window can change, which is remembered from one run to the next.
#[derive(Debug, Clone, PartialEq)]
struct Settings {
    sound: bool,
    volume: f32,
    quiet_load: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sound: true,
            volume: Controls::DEFAULT_VOLUME,
            quiet_load: QUIET_LOAD,
        }
    }
}

impl Settings {
    /// Load the settings, using the default for any that are missing or bad.
    fn load(storage: &dyn Storage) -> Self {
        let number = |key, default, max| {
            storage
                .get_string(key)
                .and_then(|text| text.parse().ok())
                .filter(|value| (0.0..=max).contains(value))
                .unwrap_or(default)
        };
        let default = Settings::default();
        Settings {
            sound: storage
                .get_string("sound")
                .and_then(|text| text.parse().ok())
                .unwrap_or(default.sound),
            volume: number("volume", default.volume, 1.0),
            quiet_load: number("quiet_load", default.quiet_load, MAX_QUIET_LOAD),
        }
    }

    fn save(&self, storage: &mut dyn Storage) {
        storage.set_string("sound", self.sound.to_string());
        storage.set_string("volume", self.volume.to_string());
        storage.set_string("quiet_load", self.quiet_load.to_string());
    }

    fn apply(&self, controls: &Controls) {
        let volume = if self.sound { self.volume } else { 0.0 };
        controls.volume.set(volume);
        controls.quiet_load.set(self.quiet_load);
    }
}

struct Window {
    controls: Arc<Controls>,
    settings: Settings,
    /// Whether the load is made up, by `--load`.
    simulated: bool,
    /// The playing sound, or why there is none.
    audio: Result<Stream, String>,
}

/// Show the window, and return once it is closed.
pub fn run(controls: Arc<Controls>, simulated: bool) -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([380.0, 190.0])
        .with_resizable(false)
        .with_icon(icon());
    // Linux desktops match the window to beepboop.desktop by this. It also
    // names the folder for the settings, so other systems keep the old name.
    #[cfg(target_os = "linux")]
    let viewport = viewport.with_app_id("beepboop");
    let options = eframe::NativeOptions {
        viewport,
        #[cfg(windows)]
        wgpu_options: low_power(),
        #[cfg(target_os = "macos")]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
            if !in_app_bundle() {
                builder.with_activation_policy(ActivationPolicy::Accessory);
            }
        })),
        ..Default::default()
    };
    eframe::run_native(
        "Beep Boop",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            let settings = cc.storage.map(Settings::load).unwrap_or_default();
            // Apply these before playing, so that a muted start is silent.
            settings.apply(&controls);
            redraw_on_change(cc.egui_ctx.clone(), controls.clone());
            let audio = audio::play(controls.clone()).map_err(|err| err.to_string());
            Ok(Box::new(Window {
                controls,
                settings,
                simulated,
                audio,
            }))
        }),
    )
}

/// Redraw the window when the load that it shows changes. Drawing any more than
/// that would add to the load for nothing.
fn redraw_on_change(ctx: egui::Context, controls: Arc<Controls>) {
    std::thread::spawn(move || {
        let mut shown = percent(controls.load.get());
        loop {
            std::thread::sleep(LoadMeter::INTERVAL);
            let now = percent(controls.load.get());
            if now != shown {
                shown = now;
                // A plain request_repaint would draw twice.
                ctx.request_repaint_after(Duration::from_millis(1));
            }
        }
    });
}

/// The load as shown, in whole percent.
fn percent(load: f32) -> u8 {
    (load * 100.0).round() as u8
}

/// The icon for the window and the taskbar.
#[cfg(not(target_os = "macos"))]
fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../windows/icon.png"))
        .expect("the icon should be a good PNG")
}

/// An empty icon, which keeps the Mac app's own in place of egui's logo.
#[cfg(target_os = "macos")]
fn icon() -> egui::IconData {
    egui::IconData::default()
}

/// Draw with the graphics chip that uses the least power, where there is a
/// choice. This window needs very little.
#[cfg(windows)]
fn low_power() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        setup.power_preference = wgpu::PowerPreference::LowPower;
    }
    options
}

/// Whether this was opened as a Mac app, rather than run from a terminal.
///
/// macOS counts a program run from a terminal as part of the terminal. If it
/// has a Dock icon, that stays after the program ends, for as long as anything
/// else from the terminal is running, and quitting it kills all of that. So
/// only the app, which macOS keeps separate, may have a Dock icon.
#[cfg(target_os = "macos")]
fn in_app_bundle() -> bool {
    std::env::current_exe().is_ok_and(|path| is_in_app_bundle(&path))
}

#[cfg(target_os = "macos")]
fn is_in_app_bundle(path: &std::path::Path) -> bool {
    path.parent()
        .is_some_and(|dir| dir.ends_with("Contents/MacOS"))
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| self.contents(ui));
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        self.settings.save(storage);
    }
}

impl Window {
    fn contents(&mut self, ui: &mut egui::Ui) {
        // Show only whole percents, so that every visible change is redrawn.
        let percent = percent(self.controls.load.get());
        let load = f32::from(percent) / 100.0;
        let settings = &mut self.settings;

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.heading(format!("CPU {percent}%"));
            if self.simulated {
                ui.weak("simulated");
            }
        });
        lamps(ui, load, settings.quiet_load);
        ui.add_space(8.0);

        egui::Grid::new("controls")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Sound");
                ui.checkbox(&mut settings.sound, "On");
                ui.end_row();

                ui.label("Volume");
                ui.add_enabled(settings.sound, percent_slider(&mut settings.volume, 1.0));
                ui.end_row();

                ui.label("Silent at or below");
                ui.add(percent_slider(&mut settings.quiet_load, MAX_QUIET_LOAD));
                ui.end_row();
            });

        if let Err(err) = &self.audio {
            ui.colored_label(ui.visuals().error_fg_color, format!("No sound: {err}"));
        }

        settings.apply(&self.controls);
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
    use std::collections::HashMap;

    use super::*;

    #[derive(Default)]
    struct Memory(HashMap<String, String>);

    impl Storage for Memory {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn settings_are_remembered() {
        let mut memory = Memory::default();
        assert_eq!(Settings::load(&memory), Settings::default());

        let settings = Settings {
            sound: false,
            volume: 0.31,
            quiet_load: 0.07,
        };
        settings.save(&mut memory);
        assert_eq!(Settings::load(&memory), settings);
    }

    #[test]
    fn bad_settings_fall_back_to_defaults() {
        let mut memory = Memory::default();
        for (key, value) in [("sound", "maybe"), ("volume", "NaN"), ("quiet_load", "9")] {
            memory.set_string(key, value.to_owned());
        }
        assert_eq!(Settings::load(&memory), Settings::default());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn app_bundles_are_recognized() {
        let bundled = |path: &str| is_in_app_bundle(path.as_ref());
        assert!(bundled(
            "/Applications/Beep Boop.app/Contents/MacOS/beepboop"
        ));
        assert!(!bundled("/src/beepboop/target/release/beepboop"));
        assert!(!bundled("beepboop"));
    }

    #[test]
    fn lamps_light_from_the_left() {
        assert_eq!(brightness(0.0, 0), 0.0);
        assert_eq!(brightness(1.0, LAMPS - 1), 1.0);
        assert_eq!(brightness(0.5, 9), 1.0);
        assert_eq!(brightness(0.5, 10), 0.0);
        assert!((brightness(0.125, 2) - 0.5).abs() < 0.001);
    }
}
