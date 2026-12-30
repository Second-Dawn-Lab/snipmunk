# Getting started

[Guide overview](index.md)

## Install

You need 64-bit Windows 10 or 11.

1. Download `Snipmunk_x.y.z_x64-setup.exe` from the [latest release](https://github.com/Second-Dawn-Lab/snipmunk/releases/latest).
2. Run it. If Windows shows **"Windows protected your PC"** or **"SmartScreen can't be reached"**, click **More info**, then
   **Run anyway**. See [why this happens](faq.md#why-does-windows-warn-me-about-the-installer).
3. Follow the installer. It installs for your user account only. At the end you can add a desktop shortcut.

Snipmunk uses Microsoft's **WebView2**. Windows 11 has it already; on Windows 10 the installer fetches it if it is missing
([more](faq.md#what-is-webview2-and-do-i-need-it)).

### Portable version

No installer: download `Snipmunk_x.y.z_portable.zip` from the latest release, unzip it somewhere you can write (Documents, a USB
stick) and run `Snipmunk.exe`. Everything Snipmunk saves stays in the `data` folder next to the program, and nothing is written to
Windows (no start-up entry, no file types). A portable copy never installs updates: it tells you when a newer version is out and
opens the download page. On Windows 10 install WebView2 yourself first. [Details](../portable.md)

## First start

The window has the same layout in every mode:

![The main window: File menu and Add capture at the top left, the mode switch in the middle, the capture list on the left, the picture and its tools on the right, copy and save at the bottom](../media/main-window.png)

| Where | What |
|---|---|
| Top left | The **File menu** (☰) and the main button of the mode: **Add capture**, **Record** or **New guide** |
| Top middle | The **mode switch** |
| Top right | **⋯** (More): Settings and, for screenshots, Zoom and Open file |
| Bottom | What you can do with the result: copy, save, share or export, and the folder button (**Open folder**) |

In Arabic and Urdu the layout is mirrored.

## The three modes

| Mode | Use it for | Start with |
|---|---|---|
| 📷 **Screenshots** | Collect many captures, annotate them, paste them all at once | **Add capture** or `Ctrl+Alt+PrintScreen` |
| 🎥 **Recording** | Record an area, a window or the full screen | **Record** or `Ctrl+Alt+R` |
| 📄 **Documents** | Turn what you do into a step-by-step guide | **New guide** or `Ctrl+Alt+G` |

The shortcuts work in any program while Snipmunk is running. You can change them in [Settings](settings.md).

## The File menu

The ☰ button holds what you can do with the thing on show. It changes with the mode:

<img src="../media/file-menu.png" alt="The File menu in Screenshots mode: Save, Edit in Paint, Print, Open screenshots folder, Close Snipmunk" width="760" />

| Screenshots | Recording | Documents |
|---|---|---|
| Save… | Open project… | New guide, Open guide… |
| Edit in Paint | Save / Save as… / Save as project… | Save, Save as… |
| Print… | Rename, Show in File Explorer | Rename, Show in File Explorer |
| Open save folder | Open save folder | Open save folder |
| | Close project / Discard recording… | Close guide |
| | Recent projects | Recent guides |

**Open save folder** (and the folder button at the bottom) opens where the mode on show saves its files: screenshots (see
[Screenshots](screenshots.md#drag-out-save-share-print)), recording projects and exports (**Videos\Snipmunk**) or guides
(**Documents\Snipmunk**), or the folder you chose for them in Settings. A folder that is not there yet is made.

Every File menu ends with **Close Snipmunk**.

## Settings

Open **⋯ → Settings**. The search box at the top of the settings window finds a setting by name and jumps to it.
Every page is described in [Settings](settings.md).

## Closing, the tray and start with Windows

By default, closing the window **quits** Snipmunk completely: no background process stays. If a recording or a guide is not
saved, Snipmunk asks first.

To keep the shortcuts ready while the window is closed, choose **Settings → General → When the window is closed**:

- **Quit Snipmunk** (default)
- **Keep running in the tray**: closing hides the window; an icon in the notification area opens it again
- **Ask me**: choose each time

The tray icon's menu has **Open Snipmunk**, **Add capture**, **Record**, **New guide**, **Settings** and **Quit**.

**Start with Windows** is off by default (Settings → General). When on, Snipmunk starts at sign-in, minimized, or in the tray if
you keep it there.

## Updates

Snipmunk updates itself from GitHub Releases:

- It checks **once a day** after a start. Only the version information is requested.
- When a new version exists, a notice offers **Update and restart**. Nothing is installed without your click, and unsaved work
  is asked about first.
- Check by hand with **Settings → About → Check for updates**, or switch **Check for updates automatically** off there.

A Microsoft Store version is planned; the Store will update that one.

Next: [Screenshots](screenshots.md)
