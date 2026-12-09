# Snipmunk portable

A portable copy runs from any folder (an unzipped download, a USB stick) and keeps **everything next to the program**. It writes
nothing to Windows: no installer, no registry entries, no shortcuts. The installed (NSIS) version and the Microsoft Store version
work exactly as before; portable is an extra way to run the same program.

## Use it

1. Download `Snipmunk_x.y.z_portable.zip` from the [latest release](https://github.com/Second-Dawn-Lab/snipmunk/releases/latest).
2. Unzip it where you can write, for example into Documents or onto a USB stick (not into `Program Files`).
3. Run `Snipmunk\Snipmunk.exe`.

Needs 64-bit Windows 10 or 11 and Microsoft's WebView2 (Windows 11 has it; on Windows 10 install the "Evergreen Runtime" from
[Microsoft's WebView2 page](https://developer.microsoft.com/microsoft-edge/webview2/): the zip has no installer that fetches it).
To remove Snipmunk, close it and delete the folder.

## How it is switched on

Portable mode is on when a file named `portable` (no extension) lies next to `Snipmunk.exe`. It is decided once, when the program
starts (`src-tauri/src/portable.rs`). Delete the file and the same exe runs as an ordinary, non-portable program again (it then
uses `%AppData%` and does not see the portable data). The installed and the Store builds never look for the file.

## Where the data is

All of Snipmunk's own data is in `data\` next to the exe:

| Below `data\` | Holds |
|---|---|
| `settings.json`, `window.json`, `recent-*.json` | Settings, the window's place, the lists of recent projects and guides |
| `sessions\` | Screenshots, their marks, thumbnails and recognized text |
| `templates\`, `documents\` | Guide templates (`.snpt`), guides being worked on |
| `Recordings\`, `Guides\`, `Pictures\` | The folders offered first for recording projects (`.snpr`), guides (`.snpd`) and automatically saved screenshots, in place of `Videos\Snipmunk`, `Documents\Snipmunk` and `Pictures\Snipmunk` |
| `temp\` | Pictures prepared for copy, drag, print, share and "Edit in Paint" (emptied at every start and quit) |
| `work\` | What `%Temp%\Snipmunk` is otherwise: the recording that is not saved yet, the open guide, unsaved project edits, export caches |
| `webview\` | The web view's user data (WebView2); its caches are cleared on quit, as always |

Folders you choose yourself (Save as, an export folder, a recordings folder set in Settings) stay where you chose them.

The layout of `data\` is the one of `%AppData%\SecondDawn\snipmunk`, so you can move your data between the two by copying the
contents. Settings that hold a full path (a chosen folder) keep that path.

Settings → About shows "Portable mode", the data folder and a button that opens it.

## What portable does not do

| Installed version | Portable |
|---|---|
| "Start with Windows" (a `Run` entry in the registry) | Not made and never touched; the setting says why it is not available |
| File types `.snpr`, `.snpd`, `.snpt` (registry, installer) | Not registered; open a file from inside Snipmunk (the File menu's Open…) |
| Start menu and desktop shortcuts, uninstall entry | None |
| A web view folder in `%LocalAppData%\lab.seconddawn.snipmunk` | None: Tauri's own web view folder is not made; the web view uses `data\webview` |
| In-app update ("Update and restart") | Never downloads or installs; see below |
| The application id `lab.seconddawn.snipmunk` | `lab.seconddawn.snipmunk.portable.<folder id>`: a portable copy can run next to an installed Snipmunk (or another portable copy in another folder) instead of handing over to it |

If `data\` cannot be created or written (for example after unzipping into `Program Files`), Snipmunk shows a message
("Snipmunk can't write to this folder. Move the Snipmunk folder somewhere you can write, like Documents or a USB stick.") and
quits without opening a window.

## Updates

The check is the installed program's: once a day after a start (Settings → About can switch it off) and on "Check for updates",
against the same `latest.json` of the latest GitHub release. If a newer version is out, a notice says "Snipmunk x.y.z is
available" with the button **Open download page** (the releases page). Nothing is downloaded or installed. To update, unzip the
new zip over the old folder (the `data` folder is not in the zip, so it stays).

## What could still write outside the folder

Snipmunk itself does not, but Windows or other programs may, because of what you do:

- Files you save or export to places you choose, and the folder pickers' own history (Windows keeps a list of recently used
  folders and files in the registry and in Recent Items).
- Windows' Recent Items and jump lists, when a file is opened with another program.
- Other programs you hand pictures to (Paint, the Windows share window, a printer) use their own temp folders.
- The WebView2 runtime itself is installed system-wide and is not part of the zip.
- Windows may keep SmartScreen and Defender reputation data for the exe.

## Build the zip

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

Builds the release program (`pnpm tauri build --no-bundle`; cargo's build folder and the temp files stay on the build drive,
default `E:\SecondDawn\snipmunk\target-release`, never on C:) and writes `dist-portable\Snipmunk_<version>_portable.zip`:

```
Snipmunk\Snipmunk.exe
Snipmunk\portable
Snipmunk\LICENSE
Snipmunk\README.txt
```

The exe is one self-contained file (no DLLs or resources next to it). `-SkipBuild` only packs: it zips the program of an earlier build (`-Exe <path>` names it) and never builds.
`dist-portable` is ignored by git.

The release workflow runs it in that packaging-only mode on the `snipmunk.exe` the installer carries (the signed copy when
SignPath is on) and uploads `Snipmunk_<version>_portable.zip` to the draft release with the installer, its `.sig` and
`latest.json`, which does not mention the zip. See [releasing.md](releasing.md).

## For developers

- Everything that decides where data lives goes through `store::app_dir`, `store::temp_root`, the default folders of
  `recstore.rs` and `webview::window` (they ask `portable::data_dir`). Do not use `std::env::temp_dir`,
  `dirs`, `app.path()` or `%AppData%` directly for Snipmunk's data.
- The windows of `tauri.conf.json` are made in `setup` in portable mode so that the web view gets its user data folder; Tauri would
  otherwise make `%LocalAppData%\<identifier>` for them.
- Tests: `portable.rs` (marker, not writable, folders, message in 12 languages), `store.rs` (the three modes), `updates.rs`
  (what a portable copy is offered), `update.test.ts`.



  Available from version 0.2.0.
