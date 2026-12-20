mod flags;
mod sober;

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, process::Command, sync::mpsc};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
enum Theme {
    #[default]
    Dark,
    Light,
    Ocean,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    enabled: Vec<String>,
    sober_mode: String,
    fps_unlock: bool,
    fps_cap: u32,
    theme: Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: vec![], sober_mode: "balanced".into(), fps_unlock: false, fps_cap: 240, theme: Theme::Dark }
    }
}

fn settings_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty()) // XDG spec: empty = unset
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("trix/config.toml")
}

impl Settings {
    fn load() -> Self {
        fs::read_to_string(settings_path()).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default()
    }
    fn save(&self) -> Result<(), String> {
        let p = settings_path();
        fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&p, toml::to_string_pretty(self).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }
}

/// Trix is installed with git clone, so updates = new commits upstream.
fn check_update() -> Option<String> {
    let dir = env!("CARGO_MANIFEST_DIR");
    let git = |args: &[&str]| Command::new("git").arg("-C").arg(dir).args(args).output().ok().filter(|o| o.status.success());
    git(&["fetch", "--quiet"])?;
    let n: u32 = String::from_utf8_lossy(&git(&["rev-list", "--count", "HEAD..@{u}"])?.stdout).trim().parse().ok()?;
    (n > 0).then(|| format!("{n} new commit(s) available. Update: run install.sh again (or git pull && cargo build --release in {dir})"))
}

struct App {
    s: Settings,
    search: String,
    status: Vec<String>,
    update: Option<String>,
    update_rx: mpsc::Receiver<Option<String>>,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let (tx, update_rx) = mpsc::channel();
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(check_update());
            ctx.request_repaint();
        });
        let s = Settings::load();
        apply_theme(&cc.egui_ctx, s.theme);
        Self { s, search: String::new(), status: vec![], update: None, update_rx }
    }

    fn set(&mut self, id: &str, on: bool) {
        self.s.enabled.retain(|e| e != id);
        if on {
            let t = flags::find(id).unwrap();
            self.s.enabled.retain(|e| flags::find(e).is_none_or(|o| !flags::conflicts(t, o)));
            self.s.enabled.push(id.into());
        }
    }

    fn launch(&mut self) {
        self.status.clear();
        if sober::is_running() {
            self.status.push("Sober is running. Close it first so the flags can be applied.".into());
            return;
        }
        let flags: Vec<_> = flags::TWEAKS
            .iter()
            .filter(|t| self.s.enabled.iter().any(|e| e == t.id))
            .flat_map(|t| t.flags.iter().copied())
            .collect();
        let fps = self.s.fps_unlock.then_some(self.s.fps_cap);
        match sober::apply(&flags, &self.s.sober_mode, fps) {
            Ok(notes) => {
                self.status = notes;
                match sober::launch() {
                    Ok(()) => self.status.push("Sober started.".into()),
                    Err(e) => self.status.push(format!("Could not start Sober (is the flatpak installed?): {e}")),
                }
            }
            Err(e) => self.status.push(e),
        }
    }
}

fn apply_theme(ctx: &egui::Context, theme: Theme) {
    let mut v = match theme {
        Theme::Light => egui::Visuals::light(),
        _ => egui::Visuals::dark(),
    };
    if theme == Theme::Ocean {
        v.selection.bg_fill = egui::Color32::from_rgb(0, 110, 180);
        v.hyperlink_color = egui::Color32::from_rgb(90, 190, 255);
        v.panel_fill = egui::Color32::from_rgb(14, 24, 36);
        v.window_fill = v.panel_fill;
    }
    ctx.set_visuals(v);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Ok(u) = self.update_rx.try_recv() {
            self.update = u;
        }
        let before = (self.s.enabled.clone(), self.s.sober_mode.clone(), self.s.fps_unlock, self.s.fps_cap, self.s.theme);

        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Trix");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for (t, name) in [(Theme::Ocean, "Ocean"), (Theme::Light, "Light"), (Theme::Dark, "Dark")] {
                        ui.selectable_value(&mut self.s.theme, t, name);
                    }
                    ui.label("Theme:");
                });
            });
            if let Some(u) = &self.update {
                ui.colored_label(egui::Color32::from_rgb(230, 180, 40), u);
            }
        });

        egui::Panel::bottom("bottom").show(ui, |ui| {
            ui.add_space(6.0);
            if ui.add_sized([ui.available_width(), 40.0], egui::Button::new(egui::RichText::new("▶ Launch Roblox").size(20.0))).clicked() {
                self.launch();
            }
            for s in &self.status {
                ui.label(s);
            }
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Sober graphics mode:");
                for m in ["performance", "balanced", "quality"] {
                    ui.selectable_value(&mut self.s.sober_mode, m.into(), m);
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.s.fps_unlock, "FPS unlocker, cap:");
                ui.add_enabled(self.s.fps_unlock, egui::DragValue::new(&mut self.s.fps_cap).range(30..=1000).suffix(" fps"));
            })
            .response
            .on_hover_text("Roblox blocks the FPS flag, so Trix edits FramerateCap in GlobalBasicSettings_13.xml");
            ui.horizontal(|ui| {
                ui.label("Presets:");
                for p in flags::PRESETS {
                    if ui.button(p.name).clicked() {
                        self.s.enabled = p.tweaks.iter().map(|s| s.to_string()).collect();
                        self.s.sober_mode = p.sober_mode.into();
                    }
                }
                if ui.button("Clear").clicked() {
                    self.s.enabled.clear();
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("🔍");
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search flags…").desired_width(f32::INFINITY));
            });
            let q = self.search.to_lowercase();
            let matches = |t: &flags::Tweak| {
                q.is_empty()
                    || t.name.to_lowercase().contains(&q)
                    || t.desc.to_lowercase().contains(&q)
                    || t.flags.iter().any(|(k, _)| k.to_lowercase().contains(&q))
            };
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for cat in flags::CATEGORIES {
                    let items: Vec<_> = flags::TWEAKS.iter().filter(|t| t.category == *cat && matches(t)).collect();
                    if items.is_empty() {
                        continue;
                    }
                    egui::CollapsingHeader::new(*cat).default_open(true).show(ui, |ui| {
                        for t in items {
                            let mut on = self.s.enabled.iter().any(|e| e == t.id);
                            ui.horizontal(|ui| {
                                let label = if on { "ON " } else { "OFF" };
                                if ui.toggle_value(&mut on, label).changed() {
                                    self.set(t.id, on);
                                }
                                ui.label(egui::RichText::new(t.name).strong());
                                if t.perf > 0 {
                                    ui.label(egui::RichText::new("★".repeat(t.perf as usize)).color(egui::Color32::GOLD))
                                        .on_hover_text("FPS impact");
                                }
                            })
                            .response
                            .on_hover_text(t.flags.iter().map(|(k, v)| format!("{k} = {v:?}")).collect::<Vec<_>>().join("\n"));
                            ui.label(egui::RichText::new(t.desc).small().weak());
                            ui.add_space(4.0);
                        }
                    });
                }
            });
        });

        if before != (self.s.enabled.clone(), self.s.sober_mode.clone(), self.s.fps_unlock, self.s.fps_cap, self.s.theme) {
            apply_theme(ui.ctx(), self.s.theme);
            if let Err(e) = self.s.save() {
                self.status = vec![format!("Could not save settings: {e}")];
            }
        }
    }
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 720.0])
            .with_app_id("trix")
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/trix.png")).expect("bundled icon is a valid PNG")),
        ..Default::default()
    };
    eframe::run_native("Trix", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
