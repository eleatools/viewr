//! What it says.

use std::time::SystemTime;

/// What a [`FilePicker`](crate::FilePicker) says. Change it for an app in another language:
///
/// ```
/// let picker = viewr::FilePicker::open().words(|w| {
///     w.open = "Ouvrir".into();
///     w.cancel = "Annuler".into();
/// });
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[allow(missing_docs)]
pub struct PickerWords {
    pub open: String,
    pub choose: String,
    pub save: String,
    pub cancel: String,
    pub up: String,
    pub home: String,
    pub computer: String,
    pub search: String,
    pub hidden: String,
    pub new_folder: String,
    pub create: String,
    pub folder_name: String,
    pub file_name: String,
    pub name: String,
    pub size: String,
    pub changed: String,
    pub reading: String,
    pub empty: String,
    /// Under a name that cannot be given to a file or a folder.
    pub bad_name: String,
    pub replace: String,
    pub replace_title: String,
    /// `{}` stands for the name of the file.
    pub replace_text: String,
    /// How long ago a file was changed: less than a minute, and otherwise with `{}` in place of the number.
    pub now: String,
    pub minutes: String,
    pub hours: String,
    pub days: String,
    pub years: String,
}

impl Default for PickerWords {
    fn default() -> Self {
        Self {
            open: "Open".into(),
            choose: "Choose".into(),
            save: "Save".into(),
            cancel: "Cancel".into(),
            up: "Up".into(),
            home: "Home".into(),
            computer: "Computer".into(),
            search: "Search here".into(),
            hidden: "Hidden files".into(),
            new_folder: "New folder".into(),
            create: "Create".into(),
            folder_name: "Folder name".into(),
            file_name: "File name".into(),
            name: "Name".into(),
            size: "Size".into(),
            changed: "Changed".into(),
            reading: "Reading…".into(),
            empty: "Nothing here".into(),
            bad_name: "This name cannot be used".into(),
            replace: "Replace".into(),
            replace_title: "Replace the file?".into(),
            replace_text: "“{}” is already in this folder. What is in it now will be lost.".into(),
            now: "Just now".into(),
            minutes: "{} min ago".into(),
            hours: "{} h ago".into(),
            days: "{} d ago".into(),
            years: "{} y ago".into(),
        }
    }
}

/// A size in words, such as 1.2 MB.
pub(super) fn length(bytes: u64) -> String {
    const STEP: f64 = 1000.0;
    let (mut size, mut unit) = (bytes as f64, "B");
    for next in ["kB", "MB", "GB", "TB"] {
        // Not 1000.0 of one unit, but 1.0 of the next.
        if size < STEP - 0.05 {
            break;
        }
        (size, unit) = (size / STEP, next);
    }
    if unit == "B" { format!("{bytes} B") } else { format!("{size:.1} {unit}") }
}

/// How long ago something was. Unlike a date, it needs no time zone, which the standard library does not know.
pub(super) fn ago(words: &PickerWords, now: SystemTime, then: SystemTime) -> String {
    const HOUR: u64 = 60;
    const DAY: u64 = 24 * HOUR;
    const YEAR: u64 = 365 * DAY;
    let minutes = now.duration_since(then).map_or(0, |d| d.as_secs() / 60);
    let (text, count) = match minutes {
        0 => (&words.now, 0),
        1..HOUR => (&words.minutes, minutes),
        HOUR..DAY => (&words.hours, minutes / HOUR),
        // Up to two years in days, as there is little between one and two.
        DAY.. if minutes < 2 * YEAR => (&words.days, minutes / DAY),
        _ => (&words.years, minutes / YEAR),
    };
    text.replace("{}", &count.to_string())
}
