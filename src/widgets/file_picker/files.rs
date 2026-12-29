//! What there is on the computer.

use super::PickerWords;
use egui::Context;
use std::{
    ffi::{OsStr, OsString},
    io,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, channel},
    time::SystemTime,
};

/// Does slow work without holding up the app, which is woken when it is done. An error when the system has no room for it.
pub(super) fn later<T: Send + 'static>(ctx: &Context, work: impl FnOnce() -> T + Send + 'static) -> io::Result<Receiver<T>> {
    let ((send, receive), ctx) = (channel(), ctx.clone());
    std::thread::Builder::new().spawn(move || {
        // Nobody waits any more when the picker is closed or went elsewhere.
        let _ = send.send(work());
        ctx.request_repaint();
    })?;
    Ok(receive)
}

#[derive(Debug, Clone)]
pub(super) struct Entry {
    pub name: OsString,
    /// The name as it is shown, and as it is compared.
    pub shown: String,
    pub lower: String,
    pub folder: bool,
    pub hidden: bool,
    pub size: u64,
    pub changed: Option<SystemTime>,
}

#[derive(Debug, Clone)]
pub(super) struct Place {
    pub name: String,
    pub path: PathBuf,
}

/// Whether a file or a folder can have this name.
pub(super) fn usable_name(name: &str) -> bool {
    let forbidden = |c: char| std::path::is_separator(c) || c.is_control() || (cfg!(windows) && r#"<>:"|?*"#.contains(c));
    if cfg!(windows) && device(name) {
        return false;
    }
    !name.is_empty() && name != "." && name != ".." && !name.contains(forbidden) && !(cfg!(windows) && name.ends_with('.'))
}

/// Whether Windows takes this name for a device, with any ending. What is saved to `NUL` is lost without an error.
pub(super) fn device(name: &str) -> bool {
    let name = name.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered = name.strip_prefix("COM").or_else(|| name.strip_prefix("LPT"));
    ["CON", "PRN", "AUX", "NUL"].contains(&&*name) || numbered.is_some_and(|n| n.len() == 1 && ('1'..='9').any(|c| n.starts_with(c)))
}

/// A name to show, with a mark for each character that would break the line or not be seen, so that no file passes for another.
pub(super) fn visible(name: &OsStr) -> String {
    let unseen = |c: char| {
        c.is_control() || matches!(c, '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
    };
    name.to_string_lossy().replace(unseen, "\u{FFFD}")
}

pub(super) fn read(folder: &Path) -> io::Result<Vec<Entry>> {
    let entry = |e: std::fs::DirEntry| {
        // What a link leads to, or the link itself when that is gone.
        let about = std::fs::metadata(e.path()).or_else(|_| e.metadata()).ok();
        let name = e.file_name();
        let shown = visible(&name);
        Entry {
            lower: shown.to_lowercase(),
            hidden: shown.starts_with('.') || hidden(&e),
            shown,
            name,
            folder: about.as_ref().is_some_and(std::fs::Metadata::is_dir),
            size: about.as_ref().map_or(0, std::fs::Metadata::len),
            changed: about.and_then(|a| a.modified().ok()),
        }
    };
    Ok(std::fs::read_dir(folder)?.flatten().map(entry).collect())
}

#[cfg(windows)]
fn hidden(entry: &std::fs::DirEntry) -> bool {
    const HIDDEN: u32 = 0x2;
    entry.metadata().is_ok_and(|about| std::os::windows::fs::MetadataExt::file_attributes(&about) & HIDDEN != 0)
}

#[cfg(not(windows))]
fn hidden(_: &std::fs::DirEntry) -> bool {
    false
}

/// The user's folders and the drives.
pub(super) fn places(words: &PickerWords) -> Vec<Place> {
    let mut places = vec![];
    if let Some(home) = std::env::home_dir() {
        places.push(Place { name: words.home.clone(), path: home.clone() });
        let named = |path: PathBuf| Some(Place { name: visible(path.file_name()?), path });
        let config = std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
        // On Linux they have names in the user's language, which this file lists.
        let own = match std::fs::read_to_string(config.join("user-dirs.dirs")) {
            Ok(list) if !cfg!(any(windows, target_os = "macos")) => user_folders(&list, &home),
            _ => ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Videos", "Movies"].map(|name| home.join(name)).into(),
        };
        places.extend(own.into_iter().filter(|path| *path != home && path.is_dir()).filter_map(named));
    }
    if cfg!(windows) {
        let drives = ('A'..='Z').map(|c| format!("{c}:\\")).filter(|drive| Path::new(drive).exists());
        places.extend(drives.map(|drive| Place { name: drive.clone(), path: drive.into() }));
    } else {
        places.push(Place { name: words.computer.clone(), path: "/".into() });
        let user = std::env::var("USER").unwrap_or_default();
        for root in [PathBuf::from("/run/media").join(&user), PathBuf::from("/media").join(&user), "/Volumes".into()] {
            // Without a name, these would be the folders of every user.
            if user.is_empty() && !root.starts_with("/Volumes") {
                continue;
            }
            let drives = read(&root).unwrap_or_default().into_iter().filter(|e| e.folder && !e.hidden);
            places.extend(drives.map(|e| Place { path: root.join(&e.name), name: e.shown }));
        }
    }
    places
}

/// The folders in the list that Linux desktops keep, which has lines such as `XDG_MUSIC_DIR="$HOME/Musique"`.
pub(super) fn user_folders(list: &str, home: &Path) -> Vec<PathBuf> {
    ["DESKTOP", "DOCUMENTS", "DOWNLOAD", "MUSIC", "PICTURES", "VIDEOS"]
        .iter()
        .filter_map(|name| {
            let start = format!("XDG_{name}_DIR=");
            let value = list.lines().find_map(|line| line.trim().strip_prefix(&start))?.trim_matches('"');
            Some(match value.strip_prefix("$HOME") {
                Some(rest) => home.join(rest.trim_start_matches('/')),
                None => value.into(),
            })
        })
        .collect()
}
