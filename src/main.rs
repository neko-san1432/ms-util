// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod clean;
mod error;
mod settings;
mod ui;

use eframe::egui;

use crate::settings::Settings;
use ui::{AppsPage, CleanerPage, DashboardPage, SettingsPage};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Dashboard,
    Apps,
    Cleaner,
    Settings,
}

struct MSUtilApp {
    page: Page,
    settings: Settings,
    dashboard: DashboardPage,
    apps_page: AppsPage,
    cleaner: CleanerPage,
    settings_page: SettingsPage,
}

impl MSUtilApp {
    fn new() -> Self {
        Self {
            page: Page::Dashboard,
            settings: Settings::load().unwrap_or_default(),
            dashboard: DashboardPage::default(),
            apps_page: AppsPage::default(),
            cleaner: CleanerPage::default(),
            settings_page: SettingsPage::default(),
        }
    }

    fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        const PAGES: [(Page, &str); 4] = [
            (Page::Dashboard, "Dashboard"),
            (Page::Apps, "Apps & Updates"),
            (Page::Cleaner, "Cleaner"),
            (Page::Settings, "Settings"),
        ];

        ui.add_space(14.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new("  MS Util")
                    .strong()
                    .size(17.0)
                    .color(ui::ACCENT),
            )
            .selectable(false),
        );
        ui.add_space(10.0);
        ui.separator();

        for (page, label) in PAGES {
            let selected = self.page == page;
            if ui
                .selectable_label(selected, egui::RichText::new(format!("  {label}  ")).size(14.0))
                .clicked()
            {
                self.page = page;
            }
        }

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(10.0);
            ui.weak("  scaffold v0.1.0");
        });
    }
}

impl eframe::App for MSUtilApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("nav")
            .exact_size(190.0)
            .show(ui, |ui| self.draw_sidebar(ui));

        egui::CentralPanel::default().show(ui, |ui| match self.page {
            Page::Dashboard => self.dashboard.ui(ui, &self.settings),
            Page::Apps => self.apps_page.ui(ui, &mut self.settings),
            Page::Cleaner => self.cleaner.ui(ui, &self.settings),
            Page::Settings => self.settings_page.ui(ui, &mut self.settings),
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([920.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "MS Util",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(MSUtilApp::new()))
        }),
    )
}
