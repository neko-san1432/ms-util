use eframe::egui;

use super::{card, DANGER};

#[derive(Default)]
pub struct SettingsPage {
    save_error: Option<String>,
}

impl SettingsPage {
    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &mut crate::settings::Settings) {
        ui.heading("Settings");
        ui.add_space(8.0);

        card(ui, |ui| {
            if ui
                .checkbox(
                    &mut settings.auto_clean_after_update,
                    "Auto-clean after updates",
                )
                .changed()
            {
                self.save(settings, ui);
            }
            ui.weak(
                "Run the post-update cleaner automatically once an update finishes successfully.",
            );

            ui.add_space(6.0);
            if ui
                .checkbox(
                    &mut settings.default_retain_old_versions,
                    "Default: retain old versions",
                )
                .changed()
            {
                self.save(settings, ui);
            }
            ui.weak(
                "Global fallback used by apps whose per-app policy is “Inherit”. \
                 Off = old versions are deleted after updates; on = old versions are kept.",
            );
        });

        card(ui, |ui| {
            ui.strong("Cleaner exclusions");
            ui.weak(
                "Path fragments the cleaner must never touch, one per line. Editing lands in a \
                 later milestone — for now they live in the settings file below.",
            );
        });

        card(ui, |ui| {
            ui.strong("Storage");
            match crate::settings::Settings::path() {
                Ok(path) => {
                    ui.weak(path.display().to_string());
                    if ui.button("Open settings folder").clicked() {
                        if let Some(parent) = path.parent() {
                            let _ = std::process::Command::new("explorer")
                                .arg(parent)
                                .spawn();
                        }
                    }
                }
                Err(e) => {
                    ui.label(egui::RichText::new(e.to_string()).color(DANGER));
                }
            }
        });

        if let Some(err) = &self.save_error {
            ui.label(egui::RichText::new(err).color(DANGER));
        }
    }

    fn save(&mut self, settings: &crate::settings::Settings, _ui: &mut egui::Ui) {
        self.save_error = settings.save().err().map(|e| e.to_string());
    }
}
