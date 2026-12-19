use eframe::egui;

use super::{card, repaint_while_working, Job, DANGER};
use crate::apps::models::InstalledApp;
use crate::settings::{RetentionMode, Settings};

const MODES: [(&str, RetentionMode); 4] = [
    ("Inherit global default", RetentionMode::Inherit),
    ("Keep all old versions", RetentionMode::KeepAll),
    ("Keep last 2 old versions", RetentionMode::KeepLast(2)),
    ("Auto-delete old versions", RetentionMode::DeleteAll),
];

fn mode_label(mode: RetentionMode) -> &'static str {
    MODES
        .iter()
        .find(|(_, m)| *m == mode)
        .map_or("Inherit global default", |(label, _)| label)
}

/// Dropdown for one app's retention policy; saves settings on change.
fn policy_combo(
    ui: &mut egui::Ui,
    app_id: &str,
    settings: &mut Settings,
    error: &mut Option<String>,
) {
    let current = settings.policy_for(app_id);
    let mut selected = current;

    egui::ComboBox::from_id_salt(("retention", app_id))
        .selected_text(mode_label(current))
        .width(200.0)
        .show_ui(ui, |ui| {
            for (label, mode) in MODES {
                ui.selectable_value(&mut selected, mode, label);
            }
        });

    if selected != current {
        settings.set_policy(app_id, selected);
        if let Err(e) = settings.save() {
            *error = Some(e.to_string());
        }
    }
}

#[derive(Default)]
pub struct AppsPage {
    scan_job: Option<Job<crate::error::Result<Vec<InstalledApp>>>>,
    apps: Vec<InstalledApp>,
    filter: String,
    error: Option<String>,
}

impl AppsPage {
    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &mut Settings) {
        if let Some(result) = self.scan_job.as_mut().and_then(Job::poll) {
            match result {
                Ok(apps) => self.apps = apps,
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        let scanning = self.scan_job.as_ref().is_some_and(Job::is_running);
        repaint_while_working(ui, &self.scan_job);

        ui.heading("Apps & Updates");
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !scanning,
                    egui::Button::new(if scanning {
                        "Scanning…"
                    } else {
                        "Scan installed apps"
                    }),
                )
                .clicked()
            {
                self.error = None;
                self.scan_job = Some(Job::spawn(crate::apps::registry::scan));
            }
            if let Some(err) = &self.error {
                ui.label(egui::RichText::new(err).color(DANGER));
            }
        });
        ui.add_space(6.0);

        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("Filter by name…")
                .desired_width(280.0),
        );
        ui.add_space(8.0);

        if self.apps.is_empty() {
            card(ui, |ui| {
                if scanning {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0));
                        ui.weak("Reading the registry…");
                    });
                } else {
                    ui.weak("No apps yet — hit “Scan installed apps”.");
                }
            });
            return;
        }

        let filter = self.filter.to_lowercase();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            egui::Grid::new("apps_grid")
                .num_columns(4)
                .spacing([16.0, 5.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Name");
                    ui.strong("Version");
                    ui.strong("Publisher");
                    ui.strong("Old versions after update");
                    ui.end_row();

                    let mut shown = 0usize;
                    for app in &self.apps {
                        if !app.name.to_lowercase().contains(&filter) {
                            continue;
                        }
                        shown += 1;
                        ui.label(&app.name);
                        ui.weak(app.version.clone().unwrap_or_else(|| "?".into()));
                        ui.weak(app.publisher.clone().unwrap_or_else(|| "—".into()));
                        policy_combo(ui, &app.id, settings, &mut self.error);
                        ui.end_row();
                    }

                    ui.weak(format!(
                        "{shown} of {} apps · one-click updates and per-app auto-clean land \
                         with the winget integration",
                        self.apps.len()
                    ));
                });
        });
    }
}
