//! Where each mode saves its files, and what "Open folder" and "Show in folder" open. Only paths are worked out here;
//! opening them is `export::open_folder`.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::recstore;
use crate::settings::Settings;

/// The mode of the main window.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Screenshots,
    Recording,
    Documents,
}

/// The folder the files of a mode are saved in, by the settings (an empty setting: the default folder, which in a portable
/// copy lies in its data folder).
///
/// Screenshots can go to two places. With automatic saving on it is the screenshot folder. Without it, files are made only by
/// Save, so it is where the Save dialog starts: the export folder, else the folder used last.
pub fn save_folder(mode: Mode, s: &Settings) -> PathBuf {
    match mode {
        Mode::Recording => recstore::resolve(&s.projects_dir, recstore::default_recordings_dir),
        Mode::Documents => recstore::resolve(&s.doc_guides_dir, recstore::default_guides_dir),
        Mode::Screenshots => {
            if !s.auto_save_screenshots {
                if !s.export_folder.trim().is_empty() {
                    return PathBuf::from(s.export_folder.trim());
                }
                // A folder that was used once and is gone is not made again.
                let last = Path::new(s.last_save_folder.trim());
                if last.is_dir() {
                    return last.to_path_buf();
                }
            }
            recstore::resolve(&s.auto_save_dir, recstore::default_pictures_dir)
        }
    }
}

/// What to show for an item: its saved file (or recording) when there is one, else the save folder of its mode, made first
/// when it is not there yet.
pub fn target(saved: Option<PathBuf>, mode: Mode, s: &Settings) -> std::io::Result<PathBuf> {
    if let Some(p) = saved.filter(|p| p.exists()) {
        return Ok(p);
    }
    let dir = save_folder(mode, s);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(p: &Path) -> String {
        p.to_string_lossy().into_owned()
    }

    fn settings(root: &Path) -> Settings {
        Settings {
            auto_save_dir: text(&root.join("shots")),
            projects_dir: text(&root.join("videos")),
            doc_guides_dir: text(&root.join("guides")),
            ..Default::default()
        }
    }

    #[test]
    fn each_mode_has_its_own_folder() {
        let d = crate::testdir::new();
        let s = settings(d.path());
        assert_eq!(save_folder(Mode::Screenshots, &s), d.path().join("shots"));
        assert_eq!(save_folder(Mode::Recording, &s), d.path().join("videos"));
        assert_eq!(save_folder(Mode::Documents, &s), d.path().join("guides"));
    }

    #[test]
    fn empty_settings_mean_the_default_folders() {
        let s = Settings::default();
        assert_eq!(
            save_folder(Mode::Screenshots, &s),
            recstore::default_pictures_dir()
        );
        assert_eq!(
            save_folder(Mode::Recording, &s),
            recstore::default_recordings_dir()
        );
        assert_eq!(
            save_folder(Mode::Documents, &s),
            recstore::default_guides_dir()
        );
    }

    #[test]
    fn screenshots_without_automatic_saving_follow_the_save_dialog() {
        let d = crate::testdir::new();
        let mut s = settings(d.path());
        s.last_save_folder = text(d.path());
        assert_eq!(save_folder(Mode::Screenshots, &s), d.path());
        s.export_folder = text(&d.path().join("exports"));
        assert_eq!(save_folder(Mode::Screenshots, &s), d.path().join("exports"));
        s.auto_save_screenshots = true;
        assert_eq!(save_folder(Mode::Screenshots, &s), d.path().join("shots"));
        s.auto_save_screenshots = false;
        s.export_folder.clear();
        s.last_save_folder = text(&d.path().join("gone"));
        assert_eq!(save_folder(Mode::Screenshots, &s), d.path().join("shots"));
    }

    #[test]
    fn a_saved_file_is_shown_and_an_unsaved_item_gets_the_folder() {
        let d = crate::testdir::new();
        let s = settings(d.path());
        let file = d.path().join("a.png");
        std::fs::write(&file, b"x").unwrap();
        assert_eq!(
            target(Some(file.clone()), Mode::Screenshots, &s).unwrap(),
            file
        );
        assert_eq!(
            target(None, Mode::Screenshots, &s).unwrap(),
            d.path().join("shots")
        );
    }

    #[test]
    fn a_moved_or_deleted_file_falls_back_to_the_folder() {
        let d = crate::testdir::new();
        let s = settings(d.path());
        let gone = d.path().join("gone.png");
        assert_eq!(
            target(Some(gone), Mode::Screenshots, &s).unwrap(),
            d.path().join("shots")
        );
    }

    #[test]
    fn a_folder_that_is_not_there_is_made() {
        let d = crate::testdir::new();
        let mut s = settings(d.path());
        s.doc_guides_dir = text(&d.path().join("a").join("b"));
        assert!(!d.path().join("a").exists());
        assert!(target(None, Mode::Documents, &s).unwrap().is_dir());
    }
}
