use std::collections::HashSet;

use eframe::egui;

use super::{card, format_bytes, format_date, repaint_while_working, Job, DANGER, OK, WARN};
use crate::clean::models::{CleanReport, ScannedTarget, SuggestedFile};

type ScanResult = (crate::error::Result<Vec<ScannedTarget>>, Vec<SuggestedFile>);

#[derive(Default)]
pub struct CleanerPage {
    scan_job: Option<Job<ScanResult>>,
    clean_job: Option<Job<crate::error::Result<CleanReport>>>,
    targets: Vec<ScannedTarget>,
    suggestions: Vec<SuggestedFile>,
    /// Targets switched off by the user.
    excluded: HashSet<String>,
    /// Suggestion paths the user wants to KEEP.
    kept: HashSet<String>,
    expanded: Option<String>,
    report: Option<CleanReport>,
    /// Set after a clean finishes so the next frame rescans.
    need_rescan: bool,
    error: Option<String>,
}

impl CleanerPage {
    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &crate::settings::Settings) {
        self.poll_jobs(ui);
        if self.need_rescan && !self.is_working() {
            self.need_rescan = false;
            self.start_scan(settings);
        }
        let working = self.is_working();

        ui.heading("Cleaner");
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !working,
                    egui::Button::new(if working { "Scanning…" } else { "Scan" }),
                )
                .clicked()
            {
                self.start_scan(settings);
            }
            if let Some(err) = &self.error {
                ui.label(egui::RichText::new(err).color(DANGER));
            }
            if let Some(report) = &self.report {
                ui.label(
                    egui::RichText::new(format!(
                        "Freed {} ({} items) · {} failed (in use or protected)",
                        format_bytes(report.freed_bytes),
                        report.removed_count,
                        report.failed.len()
                    ))
                    .color(OK),
                );
            }
        });
        ui.label(
            egui::RichText::new(
                "Scaffold note: deletion is permanent for now — Recycle-Bin support is on the \
                 roadmap. Uncheck anything you want to keep.",
            )
            .weak()
            .size(12.0),
        );
        ui.add_space(6.0);

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for target in &self.targets {
                target_card(ui, target, &mut self.excluded, &mut self.expanded);
            }

            if !self.targets.is_empty() {
                ui.add_space(4.0);
                let (paths, total) = self.selected();
                if ui
                    .add_enabled(
                        !working && !paths.is_empty(),
                        egui::Button::new(
                            egui::RichText::new(format!(
                                "Clean selected ({})",
                                format_bytes(total)
                            ))
                            .strong(),
                        ),
                    )
                    .clicked()
                {
                    self.start_clean(paths, settings);
                }
            }

            ui.add_space(16.0);
            ui.heading("Suggested deletions");
            ui.weak("Old installers and big stale files found in your Downloads folder.");
            ui.add_space(6.0);
            if let Some(paths) =
                suggestions_card(ui, &self.suggestions, &mut self.kept, working)
            {
                self.start_clean(paths, settings);
            }
        });
    }

    fn is_working(&self) -> bool {
        self.scan_job.as_ref().is_some_and(Job::is_running)
            || self.clean_job.as_ref().is_some_and(Job::is_running)
    }

    fn poll_jobs(&mut self, ui: &egui::Ui) {
        if let Some((targets, suggestions)) = self.scan_job.as_mut().and_then(Job::poll) {
            match targets {
                Ok(t) => {
                    self.targets = t;
                    self.suggestions = suggestions;
                    self.kept = self.suggestions.iter().map(|f| f.path.clone()).collect();
                    self.report = None;
                }
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        if let Some(result) = self.clean_job.as_mut().and_then(Job::poll) {
            match result {
                Ok(report) => {
                    self.report = Some(report);
                    self.need_rescan = true;
                }
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        repaint_while_working(ui, &self.scan_job);
        repaint_while_working(ui, &self.clean_job);
    }

    fn start_scan(&mut self, settings: &crate::settings::Settings) {
        self.error = None;
        self.report = None;
        let exclusions = settings.cleaner_exclusions.clone();
        self.scan_job = Some(Job::spawn(move || {
            let targets = crate::clean::scan_targets(&exclusions);
            let suggestions = crate::clean::suggest::scan();
            (targets, suggestions)
        }));
    }

    fn start_clean(&mut self, paths: Vec<String>, settings: &crate::settings::Settings) {
        self.error = None;
        let exclusions = settings.cleaner_exclusions.clone();
        self.clean_job = Some(Job::spawn(move || {
            crate::clean::delete::remove_all(&paths, &exclusions)
        }));
    }

    /// Paths + total size of every entry under the included targets.
    fn selected(&self) -> (Vec<String>, u64) {
        let mut paths = Vec::new();
        let mut total = 0u64;
        for target in &self.targets {
            if self.excluded.contains(target.id.as_str()) {
                continue;
            }
            total += target.size_bytes;
            paths.extend(target.entries.iter().map(|e| e.path.clone()));
        }
        (paths, total)
    }
}

/// One cleanup target: include-checkbox, sizes, expandable item list.
fn target_card(
    ui: &mut egui::Ui,
    target: &ScannedTarget,
    excluded: &mut HashSet<String>,
    expanded: &mut Option<String>,
) {
    let mut included = !excluded.contains(target.id.as_str());
    let is_expanded = expanded.as_deref() == Some(target.id.as_str());

    card(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.checkbox(&mut included, "").changed() {
                if included {
                    excluded.remove(target.id.as_str());
                } else {
                    excluded.insert(target.id.to_string());
                }
            }
            ui.strong(&target.label);
            if target.requires_admin {
                ui.label(egui::RichText::new("[admin]").color(WARN).size(11.0));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new(if is_expanded {
                            "hide"
                        } else {
                            "review items"
                        })
                        .size(12.0)),
                    )
                    .clicked()
                {
                    *expanded = if is_expanded {
                        None
                    } else {
                        Some(target.id.to_string())
                    };
                }
                ui.weak(format!(
                    "{:?} · {} · {} files",
                    target.kind,
                    format_bytes(target.size_bytes),
                    target.file_count
                ));
            });
        });
        ui.weak(&target.description);

        if is_expanded {
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
                    for entry in &target.entries {
                        ui.horizontal(|ui| {
                            if entry.is_dir {
                                ui.weak("[dir]");
                            }
                            ui.label(file_name(&entry.path));
                            ui.weak(format_bytes(entry.size_bytes));
                            ui.weak(format_date(entry.modified_ms));
                        });
                    }
                    if target.truncated {
                        ui.weak("…and more (list truncated)");
                    }
                });
        }
    });
}

/// Suggestion list with keep-checkboxes. Returns the paths to delete
/// (everything not kept) when the user confirms.
fn suggestions_card(
    ui: &mut egui::Ui,
    suggestions: &[SuggestedFile],
    kept: &mut HashSet<String>,
    working: bool,
) -> Option<Vec<String>> {
    card(ui, |ui| {
        if suggestions.is_empty() {
            ui.weak("Nothing suggested right now.");
            return None;
        }

        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                for file in suggestions {
                    ui.horizontal(|ui| {
                        let mut keep = kept.contains(file.path.as_str());
                        if ui.checkbox(&mut keep, "").changed() {
                            if keep {
                                kept.insert(file.path.clone());
                            } else {
                                kept.remove(file.path.as_str());
                            }
                        }
                        ui.label(file_name(&file.path));
                        ui.weak(format!(
                            "{} · {} · {:?}",
                            format_bytes(file.size_bytes),
                            format_date(file.modified_ms),
                            file.reason
                        ));
                    });
                }
            });

        let delete_clicked = ui
            .add(
                egui::Button::new(
                    egui::RichText::new("Delete unchecked suggestions").color(DANGER),
                ),
            )
            .clicked();

        if delete_clicked && !working {
            let paths: Vec<String> = suggestions
                .iter()
                .filter(|f| !kept.contains(f.path.as_str()))
                .map(|f| f.path.clone())
                .collect();
            if !paths.is_empty() {
                return Some(paths);
            }
        }
        None
    })
}

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}
