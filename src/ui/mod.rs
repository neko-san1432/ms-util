mod apps;
mod cleaner;
mod dashboard;
mod settings;

pub use apps::AppsPage;
pub use cleaner::CleanerPage;
pub use dashboard::DashboardPage;
pub use settings::SettingsPage;

use eframe::egui;

/// Runs work on a background thread and delivers the result on a later
/// frame, so scans never freeze the UI. Poll it once per frame.
pub struct Job<T> {
    rx: Option<std::sync::mpsc::Receiver<T>>,
}

impl<T> Job<T> {
    pub fn is_running(&self) -> bool {
        self.rx.is_some()
    }
}

impl<T: Send + 'static> Job<T> {
    pub fn spawn<F>(work: F) -> Self
    where
        F: FnOnce() -> T + Send + 'static,
    {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(work());
        });
        Self { rx: Some(rx) }
    }

    pub fn poll(&mut self) -> Option<T> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(value) => {
                self.rx = None;
                Some(value)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                None
            }
        }
    }
}

/// Ask egui for periodic repaints while a job runs; otherwise the finished
/// thread would sit unnoticed until the next input event.
pub fn repaint_while_working<T>(ui: &egui::Ui, job: &Option<Job<T>>) {
    if job.as_ref().is_some_and(Job::is_running) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(150));
    }
}

/// A grouped panel ("card") with a little breathing room after it.
pub fn card<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let inner = egui::Frame::group(ui.style())
        .inner_margin(12.0)
        .show(ui, content)
        .inner;
    ui.add_space(8.0);
    inner
}

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x5e, 0xea, 0xd4);
pub const DANGER: egui::Color32 = egui::Color32::from_rgb(0xf8, 0x71, 0x71);
pub const OK: egui::Color32 = egui::Color32::from_rgb(0x4a, 0xde, 0x80);
pub const WARN: egui::Color32 = egui::Color32::from_rgb(0xfb, 0xbf, 0x24);

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// `Some(unix ms)` → `YYYY-MM-DD` (civil-from-days, no chrono needed).
pub fn format_date(ms: Option<i64>) -> String {
    let Some(ms) = ms else { return "—".into() };
    let days = ms.div_euclid(86_400_000) + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y}-{m:02}-{d:02}")
}
