use eframe::egui;

use super::{card, repaint_while_working, format_bytes, Job, ACCENT, DANGER, OK};
use crate::clean::models::ScannedTarget;

#[derive(Default)]
pub struct DashboardPage {
    booted: bool,
    winget_job: Option<Job<bool>>,
    winget_available: Option<bool>,
    scan_job: Option<Job<crate::error::Result<Vec<ScannedTarget>>>>,
    cleanable: Option<u64>,
    scan_error: Option<String>,
}

impl DashboardPage {
    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &crate::settings::Settings) {
        if !self.booted {
            self.booted = true;
            self.winget_job = Some(Job::spawn(crate::apps::winget::available));
            let exclusions = settings.cleaner_exclusions.clone();
            self.scan_job = Some(Job::spawn(move || crate::clean::scan_targets(&exclusions)));
        }

        if let Some(available) = self.winget_job.as_mut().and_then(Job::poll) {
            self.winget_available = Some(available);
        }
        if let Some(result) = self.scan_job.as_mut().and_then(Job::poll) {
            match result {
                Ok(targets) => {
                    self.cleanable = Some(targets.iter().map(|t| t.size_bytes).sum());
                }
                Err(e) => self.scan_error = Some(e.to_string()),
            }
        }
        repaint_while_working(ui, &self.winget_job);
        repaint_while_working(ui, &self.scan_job);

        ui.heading("Dashboard");
        ui.label(
            egui::RichText::new(
                "One place to update what you have installed and clean what you don't need.",
            )
            .weak(),
        );
        ui.add_space(14.0);

        card(ui, |ui| {
            ui.strong("Winget engine");
            match (self.winget_available, self.winget_job.as_ref().map(Job::is_running)) {
                (_, Some(true)) => {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0));
                        ui.weak("checking…");
                    });
                }
                (Some(true), _) | (None, _) => {
                    ui.label(
                        egui::RichText::new("● detected — updates will run through winget.")
                            .color(OK),
                    );
                }
                (Some(false), _) => {
                    ui.label(
                        egui::RichText::new(
                            "● not found — install “App Installer” from the Microsoft Store.",
                        )
                        .color(DANGER),
                    );
                }
            }
            ui.weak("One-click updates land in milestone 2 (src/apps/winget.rs).");
        });

        card(ui, |ui| {
            ui.strong("Reclaimable space");
            if self.scan_job.as_ref().is_some_and(Job::is_running) {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.weak("scanning temp folders and caches…");
                });
            } else if let Some(bytes) = self.cleanable {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format_bytes(bytes)).strong().color(ACCENT));
                    ui.label(
                        egui::RichText::new(
                            "across temp folders and caches. See Cleaner for per-file control.",
                        )
                        .weak(),
                    );
                });
            } else if let Some(err) = &self.scan_error {
                ui.label(egui::RichText::new(err).color(DANGER));
            }
        });

        card(ui, |ui| {
            ui.strong("How auto-clean works");
            ui.weak(
                "After every successful update, MS Util checks each app's retention policy \
                 (inherit → global default, keep all, keep last N, delete all) and removes \
                 superseded installers and old versions only when the policy allows it.",
            );
        });
    }
}
