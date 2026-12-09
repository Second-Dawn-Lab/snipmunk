//! Portable mode: Snipmunk runs from any folder (an unzipped download, a USB stick) and keeps everything next to the program.
//! See docs/portable.md.
//!
//! * It is on when a file named `portable` (no extension) lies next to the running exe. That is decided once, at the start
//!   (`init`), and never again; the installed build and the Microsoft Store build never look for the file.
//! * Then ALL of Snipmunk's own data is in `<exe folder>\data\`: settings, captures, recordings, guides, templates, thumbnails,
//!   temporary files and the web view's user data folder. `store::app_dir`, `store::temp_root`, the default save folders and
//!   `webview::window` take their places from here; nothing else in the program decides where its data lives.
//! * Nothing is written to Windows: no "Start with Windows" entry, no file types, no shortcuts (those are the installer's).
//! * Updates are only announced, never downloaded or installed (see `updates.rs`).

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The file next to the exe that turns portable mode on.
pub const MARKER: &str = "portable";
/// The folder next to the exe that holds all the data.
pub const DATA_FOLDER: &str = "data";

/// The data folder, or `None` when this is not a portable start. Set once by `init`.
static DATA: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Is there a `portable` file next to this exe?
pub fn marker_beside(exe: &Path) -> bool {
    exe.parent()
        .is_some_and(|folder| folder.join(MARKER).is_file())
}

/// The data folder of the exe, when it is to run portable: there is a marker, and this is a plain build (the installed
/// and the Store builds are never portable: `allowed` is false for the Store build and for a packaged process).
pub fn data_folder_for(exe: &Path, allowed: bool) -> Option<PathBuf> {
    if !allowed || !marker_beside(exe) {
        return None;
    }
    Some(exe.parent()?.join(DATA_FOLDER))
}

/// Can files be made in `dir` (it is made if it is not there)? A small file is written and removed again.
pub fn check_writable(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let probe = dir.join(format!(".write-test-{}", std::process::id()));
    std::fs::write(&probe, b"snipmunk")?;
    std::fs::remove_file(&probe)
}

/// What the start found out.
#[derive(Debug, PartialEq, Eq)]
pub enum Start {
    /// Go on (portable, with a data folder that can be written, or not portable).
    Ready,
    /// Portable, but this folder cannot be written: tell the person and quit.
    CannotWrite(PathBuf),
}

/// Decide the mode. Called once, first thing in `run`; every folder the program uses is worked out after it.
pub fn init() -> Start {
    let allowed = !cfg!(feature = "store") && !crate::store::packaged();
    let data = std::env::current_exe()
        .ok()
        .and_then(|exe| data_folder_for(&exe, allowed));
    let start = match &data {
        Some(dir) if check_writable(dir).is_err() => Start::CannotWrite(dir.clone()),
        _ => Start::Ready,
    };
    let _ = DATA.set(data);
    start
}

/// The data folder of a portable start.
pub fn data_dir() -> Option<&'static Path> {
    DATA.get().and_then(|d| d.as_deref())
}

/// Is this a portable start?
pub fn active() -> bool {
    data_dir().is_some()
}

/// Where everything lies below a portable data folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// Settings, captures, guides, templates, the window's place, the export staging folder.
    pub app: PathBuf,
    /// What Windows' temp folder is otherwise: the current recording, the cache of an open project, exports in the making.
    pub temp: PathBuf,
    /// The web view's user data folder.
    pub webview: PathBuf,
    /// The defaults of the places Windows' Videos, Pictures and Documents folders are otherwise.
    pub recordings: PathBuf,
    pub pictures: PathBuf,
    pub guides: PathBuf,
}

/// The folders of a portable data folder.
pub fn folders(data: &Path) -> Folders {
    Folders {
        app: data.to_path_buf(),
        // (not `temp`: the export staging folder, `<app>\temp`, is emptied at every start and every end)
        temp: data.join("work"),
        webview: data.join("webview"),
        recordings: data.join("Recordings"),
        pictures: data.join("Pictures"),
        guides: data.join("Guides"),
    }
}

/// The folders of this run, when it is portable.
pub fn current() -> Option<Folders> {
    data_dir().map(folders)
}

/// The web view's user data folder, when it is portable (otherwise Tauri's own place below `%LOCALAPPDATA%` is used).
pub fn webview_dir() -> Option<PathBuf> {
    current().map(|f| f.webview)
}

/// The application id of a portable run: not the installed program's, so a portable copy neither joins a running installed
/// Snipmunk (one instance at a time) nor is grouped with it in the taskbar; every folder has its own.
pub fn identifier(base: &str, data: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.to_string_lossy().to_lowercase().hash(&mut hasher);
    format!("{base}.portable.{:08x}", hasher.finish() as u32)
}

// --- the message when the folder cannot be written ---------------------------------------------------------------------------

/// "Snipmunk can't write to this folder ...", in the language of Windows (the settings are in the folder that cannot be read).
pub fn cannot_write_text(lang: &str) -> &'static str {
    match lang {
        "de" => "Snipmunk kann in diesen Ordner nicht schreiben. Verschiebe den Snipmunk-Ordner an einen Ort, an dem du schreiben kannst, zum Beispiel nach „Dokumente“ oder auf einen USB-Stick.",
        "es" => "Snipmunk no puede escribir en esta carpeta. Mueve la carpeta de Snipmunk a un lugar donde puedas escribir, como Documentos o una memoria USB.",
        "fr" => "Snipmunk ne peut pas écrire dans ce dossier. Déplacez le dossier Snipmunk vers un endroit où vous pouvez écrire, par exemple Documents ou une clé USB.",
        "it" => "Snipmunk non può scrivere in questa cartella. Sposta la cartella di Snipmunk in un posto in cui puoi scrivere, come Documenti o una chiavetta USB.",
        "nl" => "Snipmunk kan niet naar deze map schrijven. Verplaats de Snipmunk-map naar een plek waar je kunt schrijven, zoals Documenten of een USB-stick.",
        "pl" => "Snipmunk nie może zapisywać w tym folderze. Przenieś folder Snipmunk w miejsce, w którym możesz zapisywać, na przykład do Dokumentów lub na pendrive.",
        "tr" => "Snipmunk bu klasöre yazamıyor. Snipmunk klasörünü, Belgeler gibi ya da bir USB bellek gibi yazabileceğiniz bir yere taşıyın.",
        "zh-Hans" => "Snipmunk 无法写入此文件夹。请将 Snipmunk 文件夹移到可以写入的位置，例如“文档”或 U 盘。",
        "zh-Hant" => "Snipmunk 無法寫入此資料夾。請將 Snipmunk 資料夾移到可以寫入的位置，例如「文件」或 USB 隨身碟。",
        "ar" => "لا يستطيع Snipmunk الكتابة في هذا المجلد. انقل مجلد Snipmunk إلى مكان يمكنك الكتابة فيه، مثل المستندات أو قرص USB.",
        "ur" => "Snipmunk اس فولڈر میں نہیں لکھ سکتا۔ Snipmunk فولڈر کو ایسی جگہ منتقل کریں جہاں آپ لکھ سکیں، جیسے دستاویزات یا USB اسٹک۔",
        _ => "Snipmunk can't write to this folder. Move the Snipmunk folder somewhere you can write, like Documents or a USB stick.",
    }
}

/// Show the message in a native box (no window of Snipmunk exists yet) with the folder that could not be written.
pub fn show_cannot_write(dir: &Path) {
    let lang = crate::language::resolve("system");
    let text = format!("{}\n\n{}", cannot_write_text(lang), dir.display());
    #[cfg(windows)]
    {
        use windows::core::HSTRING;
        use windows::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, MB_ICONERROR, MB_OK, MB_RIGHT, MB_RTLREADING, MB_SETFOREGROUND,
            MESSAGEBOX_STYLE,
        };
        let mut style: MESSAGEBOX_STYLE = MB_OK | MB_ICONERROR | MB_SETFOREGROUND;
        if matches!(lang, "ar" | "ur") {
            style |= MB_RTLREADING | MB_RIGHT;
        }
        let (text, title) = (HSTRING::from(text), HSTRING::from("Snipmunk"));
        // SAFETY: both strings live through the call; there is no owner window.
        unsafe {
            MessageBoxW(None, &text, &title, style);
        }
    }
    #[cfg(not(windows))]
    eprintln!("{text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exe_in(dir: &Path) -> PathBuf {
        dir.join("Snipmunk.exe")
    }

    #[test]
    fn a_file_called_portable_next_to_the_exe_turns_portable_mode_on() {
        let dir = crate::testdir::new();
        let exe = exe_in(dir.path());
        assert!(!marker_beside(&exe));
        assert_eq!(data_folder_for(&exe, true), None);
        std::fs::write(dir.path().join(MARKER), b"").unwrap();
        assert!(marker_beside(&exe));
        assert_eq!(
            data_folder_for(&exe, true),
            Some(dir.path().join(DATA_FOLDER))
        );
    }

    #[test]
    fn only_a_file_counts_not_a_folder_and_not_another_name() {
        let dir = crate::testdir::new();
        let exe = exe_in(dir.path());
        std::fs::create_dir(dir.path().join(MARKER)).unwrap();
        assert!(!marker_beside(&exe), "a folder named portable");
        std::fs::remove_dir(dir.path().join(MARKER)).unwrap();
        std::fs::write(dir.path().join("portable.txt"), b"").unwrap();
        std::fs::write(dir.path().join("portable.exe"), b"").unwrap();
        assert!(!marker_beside(&exe), "other names");
    }

    #[test]
    fn the_installed_and_the_store_builds_ignore_the_marker() {
        let dir = crate::testdir::new();
        std::fs::write(dir.path().join(MARKER), b"").unwrap();
        // (`allowed` is false for the Store build and for a packaged process)
        assert_eq!(data_folder_for(&exe_in(dir.path()), false), None);
    }

    #[test]
    fn a_folder_that_can_be_made_and_written_is_fine_and_is_left_clean() {
        let dir = crate::testdir::new();
        let data = dir.path().join(DATA_FOLDER);
        check_writable(&data).unwrap();
        assert!(data.is_dir());
        assert_eq!(std::fs::read_dir(&data).unwrap().count(), 0);
        // (again, with the folder there already)
        check_writable(&data).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_not_writable() {
        let dir = crate::testdir::new();
        // A file where the data folder should be: like a place that is not ours to write to, creating it fails.
        let data = dir.path().join(DATA_FOLDER);
        std::fs::write(&data, b"in the way").unwrap();
        assert!(check_writable(&data).is_err());
        assert!(check_writable(&data.join("deeper")).is_err());
    }

    #[test]
    fn everything_of_a_portable_run_lies_below_its_data_folder() {
        let data = Path::new("D:\\Tools\\Snipmunk\\data");
        let f = folders(data);
        for p in [
            &f.app,
            &f.temp,
            &f.webview,
            &f.recordings,
            &f.pictures,
            &f.guides,
        ] {
            assert!(p.starts_with(data), "{}", p.display());
        }
        // The export staging folder (`<app>\temp`, emptied at every start) is not the place of the current recording.
        assert_ne!(f.temp, f.app.join("temp"));
        assert_ne!(f.webview, f.temp);
    }

    #[test]
    fn a_portable_run_has_an_id_of_its_own_per_folder() {
        let base = "lab.seconddawn.snipmunk";
        let a = identifier(base, Path::new("D:\\A\\data"));
        assert!(a.starts_with("lab.seconddawn.snipmunk.portable."));
        assert_ne!(a, base);
        assert_eq!(
            a,
            identifier(base, Path::new("d:\\a\\DATA")),
            "case does not matter"
        );
        assert_ne!(a, identifier(base, Path::new("D:\\B\\data")));
    }

    #[test]
    fn the_message_exists_in_every_language_of_the_program() {
        for lang in crate::settings::LANGUAGES {
            let lang: &str = lang;
            let text = cannot_write_text(lang);
            assert!(text.contains("Snipmunk"), "{lang}");
            if lang != "en" {
                assert_ne!(text, cannot_write_text("en"), "{lang} is translated");
            }
        }
        assert_eq!(
            cannot_write_text("en"),
            "Snipmunk can't write to this folder. Move the Snipmunk folder somewhere you can write, like Documents or a USB stick."
        );
    }

    #[test]
    fn a_test_run_is_not_portable() {
        // (the folder of the test program has no marker, and the mode was not decided here)
        assert!(!active());
        assert_eq!(current(), None);
    }
}
