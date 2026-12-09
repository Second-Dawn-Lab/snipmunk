# Snipmunk roadmap

Status: Phases 1 to 7.5 are done (Phase 7 ✅; the scrolling screenshot is parked for v0.3). The product has three modes: Screenshots (one clipboard list), Recording (current recording + project tabs) and Documents (step recorder, guide editor, templates, export and `.snpd` files: Phase 7.5 ✅, up to 7.5-D). Phase 8, polish and the first release for Windows, is done (8-A to 8-D), and **v0.1.0 and v0.1.1 are released**. Next: the Microsoft Store submission and an AlternativeTo listing, then v0.2.0 (portable zip and the Esc and Ctrl+C shortcuts) and v0.3 (scrolling screenshot, webcam bubble resize).

## Phase 1: Repo setup ✅
Project folder, README, license, `.gitignore`, roadmap and icon placeholder.

## Phase 2: App shell ✅
- Widget-style window with a custom title bar, remembered size and position
- Start with Windows, tray icon, close behaviour (keep running, quit or ask)
- Desktop shortcut and Start menu shortcut from the installer
- Settings window
- Session storage foundation: sessions, groups and captures are kept on disk automatically (`%AppData%\SecondDawn\snipmunk\sessions`), so nothing is lost when the app closes or crashes; the UI is wired to it
- Main window layout (no real capture or editing yet): group tabs, capture list, preview, annotation toolbar, copy bar

## Phase 2.1: Layout, theme, languages and right-to-left ✅
UI and UI state only: buttons for later features are in their final place, with icons, tooltips, menus and translations, but disabled or marked "Coming soon".
- Top bar like the Snipping Tool's: Add capture with a mode menu (rectangle, window, full screen, freeform), delay, screenshot/recording switch, New session, Edit in Paint, Save, Copy, Share, Zoom and a More menu
- Annotation toolbar with pen, highlighter and eraser popovers, a shapes sub-toolbar (emoji, shapes, fill, outline), text, crop, rotate, blur, text actions (OCR) and undo/redo
- Delete asks first and deletes all selected captures
- Neutral light and dark theme with the Snipmunk colors as accents only, checked against WCAG AA
- 12 languages (English, German, Spanish, French, Italian, Dutch, Polish, Turkish, Simplified and Traditional Chinese, Arabic, Urdu), with the system language as the default and correct plurals
- Right-to-left layout for Arabic and Urdu (Persian and Hebrew are ready for later)

## Phase 3: Capture and tabbed settings ✅ (with the 3.1 fixes)
- **Capture flow**: the screen is grabbed first, then one overlay per monitor shows the frozen screenshot, dimmed outside the selection, with a red selection border, the red crosshair and a mode bar
- **Modes**: rectangle (live size in physical pixels), window (the window under the pointer), full screen and freeform (lasso, transparent outside the path); keys 1 to 4, Esc or right click cancels
- **Delay** (0, 3, 5, 10 seconds) with a countdown badge, also chosen in the overlay's mode bar (the screen is grabbed after the countdown); Esc cancels
- **Global hotkey**, default **Ctrl+Alt+PrintScreen**, changeable in the settings with conflict warnings, and working inside Snipmunk's own windows too; also the Add capture button (with its mode menu) and the tray item
- Magnifier loupe, multi-monitor and mixed-DPI math in tested pure modules
- Result: PNG and thumbnail in the session folder, added to the active group, named after the window, optionally copied to the clipboard; Snipmunk comes to the front or shows a small toast
- Snipmunk's own windows are left out of Snipmunk's captures (the main and settings windows only while the screen is grabbed, so other tools can still capture Snipmunk)
- **Settings tabs + search**: General, Capture, Sessions, Copy & paste, About, with a search box that jumps to a setting
- Still to verify with real hardware: two monitors with different scaling, and what Windows does with the PrtScn combo (see `docs/manual-tests-phase-3.md`)

## Phase 4: Session gallery and groups ✅ (with the 4.1 fixes)
- **Views**: the capture list as a list, medium thumbnails (160 px) or large thumbnails (260 px), remembered (`galleryView`, also in Settings, Sessions). Thumbnails are made at 520 px; thumbnails of earlier versions are upgraded in the background. The list is virtualized, so a group with hundreds of captures stays smooth.
- **Selection**: click, Ctrl+click, Shift+click (range), Ctrl+A, Esc, the check boxes; each group keeps its own selection.
- **Reorder and move by dragging** (pointer events, so they work next to the native file drop): reorder inside a group (switches the sort to Custom order and saves it: this is the copy order of Phase 6), drag onto a group tab to move, drag group tabs to reorder them, auto-scroll at the edges.
- **Context menu and keyboard**: Rename (inline, F2), Duplicate, Move to, Delete (Copy and Save are there, greyed out until Phase 6); arrow keys (mirrored in right-to-left), Shift+arrows, Page Up / Down, Home / End, Enter, Del.
- **Drag images in**: PNG, JPG, WebP, BMP and GIF (first frame) from Explorer onto the list or a group tab; images dragged from a browser when it hands over a file (a bare web address only shows a hint, nothing is downloaded). Imported captures are copied into the session folder like screenshots.
- **Groups**: colour (9, yellow since 4.1) and emoji (12) per group, rename, delete with the choice to move or delete the captures (the last group stays), tab strip with scrolling, fading edges and a list of all groups.
- **New session**: "Ask me" offers *Keep the current captures* or *Start fresh*; "Delete them" starts fresh without asking.
- **4.1 fixes**: submenus are real flyouts (open on hover after about 300 ms, on click and with → / ←; flip or shift when there is no room; a safe triangle keeps them open while the pointer crosses other entries; keyboard and RTL aware); a ninth group colour, yellow; new groups get the lowest free "Group N" number in the user's language (renamed groups do not count).
- Not in this phase: dragging captures out into other apps (Phase 6, a native drag with tauri-plugin-drag; the internal drags do not use HTML5 drag and drop, so nothing blocks it), export (Phase 8). See `docs/manual-tests-phase-4.md`.

## Phase 5: Annotation tools ✅
- **Non-destructive**: the original image file is never changed. Marks, crop and rotation are editable objects in the capture's `annotations` (versioned schema, old captures load fine, duplicates copy them), saved to disk at once.
- **One renderer** (`src/annotate/render.ts`) draws original + annotations + crop/rotation for the preview, the card thumbnails (regenerated after an edit) and, in Phase 6, copy and export.
- **Tools**: Select (move, resize, rotate, multi-select, restyle from the popovers), Pen (smoothed, pressure aware, Shift = straight), Highlighter (one layer per stroke), object Eraser and "Erase all mark-ups", Shapes (rectangle, ellipse, line, arrow, with Fill and Outline), emoji stickers, Text (right-to-left aware, label background), Crop (aspect presets, reset), Rotate and flip, Blur / redact (pixelate, blur, black box: pixels are really replaced), undo and redo per capture, Ctrl+wheel zoom and Space / middle-button pan, tool shortcuts V P H E S T C R B.
- Plain canvas, no drawing library: the renderer is pure and tested.
- Still to come: copy and share of the annotated picture (Phase 6), text recognition and quick redact (Phase 5.5). See `docs/manual-tests-phase-5.md`.

## Phase 5.5: Text recognition and Phase 5 fixes ✅ (with the fixes of Phase 6, part A)
Fixes to Phase 5:
- **Text boxes resize properly**: corner handles scale the text (font size, box and size popover together), left and right handles change the width and the text wraps again, the height always fits; works rotated, at any zoom, with a label background, right-to-left and CJK; one undo step per resize.
- **Mouse wheel**: the wheel zooms at the pointer (also Ctrl + wheel and a touchpad pinch), Shift + wheel pans sideways, Space + drag and middle-button drag still pan. Setting "Mouse wheel": Zoom (default) or Scroll (the wheel pans, Ctrl + wheel zooms). Zoom steps are smooth, and the first zoom no longer stalls (the window is told about the new zoom once the movement has settled).
- **Group names** at startup and for a fresh session are in the interface language.
- **Blur ▾ → Apply redactions permanently**: burns the redactions into the stored picture (atomic write, new thumbnail, redaction marks removed, other marks, crop and rotation stay). Undo and redo bring the earlier picture back from memory only; nothing of it is kept on disk or in temp files, and after quitting the burn-in is final.
- **README privacy notes** about the clipboard copy and about redactions in copies versus the stored original.

Text recognition, local and offline:
- **Engine**: the Windows text recognition (`Windows.Media.Ocr`): word boxes, no model, no download, works offline, uses the languages Windows has the "Optical character recognition" feature for. (`dawn-ocr` has no word boxes and no model engine yet, so it is not used; a model engine such as RapidOCR can be added behind the same functions later.) Languages the machine does not have must be added in Windows; the settings page says so and links to the Windows language settings.
- It reads the capture *with* crop, rotation, flip and redactions applied and *without* the other marks; the result (words with boxes, lines, reading order, direction) is cached per capture and read again when any of those change. A low-priority background worker reads each new capture ("Recognize text automatically after capturing", on by default).
- **Text actions** toolbar: an invisible text layer over the picture (drag to select, double-click a word, Ctrl+C, right-click: Copy / Copy all text / Select all; hover highlight; right-to-left and CJK reading order), **Copy all text**, **Copy as table** (HTML and tab-separated text on the clipboard; disabled when no table is found), **Quick redact** (email addresses and phone numbers, black boxes, one undo step, "Remove all redactions" removes only the Quick redact ones).
- **Settings → Text recognition**: engine, installed languages, language choice, automatic recognition, model state ("none needed"), Quick redact defaults.
- See `docs/manual-tests-phase-5.5.md`.

Fixes from Phase 5.5 testing (done in Phase 6, part A):
- **Text actions look like the Snipping Tool**: the picture is dimmed and the recognized text lines stay bright with a light outline; the selection is on top.
- **Quick redact with more types** (all remembered in the settings): e-mail addresses, phone numbers, credit card numbers (13 to 19 digits, Luhn check), IBANs (country, length, mod-97), passwords and secrets (only the value after a label, labels in all interface languages and common English ones), and the user's own words (Settings, Text recognition; also "Always redact this" in the text layer's menu). No address detection.
- **Text tool rework**: click on empty canvas makes a box at a normal size with a cursor; a click elsewhere finishes it and starts the next; a click on an existing text edits it, a drag moves it; handles scale, rewrap and rotate; Esc / Ctrl+Enter / another tool finish; empty boxes disappear (a small state machine in `src/annotate/textTool.ts`).
- **Screen-based sizes for every tool**: the size popovers mean what is seen on the screen at the current zoom; marks get picture pixels when they are made; existing marks do not change.
- **Apply redactions permanently**: tooltip hint, "n redactions applied permanently", a short flash on the baked areas, "Redactions restored" on undo.

## Phase 6: Copy and share, gallery search ✅ (with 6.1 and the 7 retest fixes)
Everything that leaves the app uses the shared renderer (marks, crop, rotation, flip, redactions with destroyed pixels), in the group's current order. Temp files live only in `%AppData%\SecondDawn\snipmunk\temp` and are deleted at the next copy of that kind and at quit.
- **Copy** (bottom bar: "Copy all (n)" or "Copy 3"; top bar: the capture shown; card menu): Separate (files + HTML + PNG + bitmap on the clipboard), Stack (one picture, 16 px gap, white, centred) and Grid (2 / 3 / 4 columns by count, 16 px gap, white, cells as big as the largest capture of the row). Extremely large pictures (over 16k pixels a side or 200 megapixels) are refused with an offer to copy separately.
- **Drag out**: dragging a card out of the window starts a native drag of the rendered PNG files (the `drag` crate); internal reorder and move drags are unchanged.
- **Save**: PNG, JPEG, WebP (quality), BMP, ZIP; file names by capture name, group + number + name, or date and time; Windows-safe names; never overwrites; remembers format, naming, quality and folder; "Open folder" in the notice.
- **Share** (Windows share sheet), **Edit in Paint** (rendered temp PNG, default editor as fallback), **Print** (Ctrl+P, one capture per page), **Open file** (Ctrl+O, several files), **Open screenshots folder**.
- **Gallery search** (Ctrl+F): capture name, window title and recognized text; accent, case and Arabic-spelling insensitive, CJK substrings, all words must match; "This group" or "All groups" with group badges; the matching words are marked in the preview.
- **6.1 fixes** (from the Phase 6 manual tests): Grid pastes in Word and Paint (24-bit padded clipboard bitmap), an option to leave the file list off the clipboard so Outlook gets the pictures inline, the Text tool makes one box per activation and goes back to Select, small and monospace text is read again enlarged and lines only one pass found are kept, card and IBAN detection tolerates O/l/S/B read for digits (checksums still decide), the Quick redact main button redacts at once, the text layer's right-click menu works, "Open folder" opens the real folder, the list view's check box and trash no longer overlap, every notice is a toast, a clear page when the dev server is gone, the caret goes where the user clicked, and `tauri-plugin-dialog` replaces `rfd`.
- See `docs/manual-tests-phase-6.md`.

## Phase 7: Screen recording, effects, export and projects ✅ (scrolling screenshot parked)
Done (Part A, fixes from the 6.1 retest): Copy ▾ with "Copy as files", "Redact only this" in the text layer's menu, the Save dialog's folder row, marks that lock like the Snipping Tool's, hold-to-shape for the pen and highlighter.

Done in the recorder sessions (details in `docs/manual-tests-phase-7.md`):
- Native recorder (Windows.Graphics.Capture without the cursor, Media Foundation H.264, crash-safe 10 s segments with lossless join and recovery, pause/resume), system sound (WASAPI loopback) and microphone as separate tracks, cursor track, webcam as its own video (generated camera tested), floating bar, Ctrl+Alt+R.
- Player with cursor halo/size, click effects (ripple, burst), webcam overlay, trim, effects panel; export dialog (MP4 or GIF, quality, resolution, aspect ratio with bars or crop); Copy, drag and Share use the default export, named after the recording.
- Session 7-B3 so far: export fixes (Original is the full size, resolution list limited to the recording, size estimate from the real bitrate, trimmed exports seek instead of decoding from the start), export dialog with elapsed/left time and a finished view, player timeline with scrubbing / frame step / trim mode, edit-webcam handles, device pickers in the quick menu, **screenshots are one list without groups** (old groups are merged by capture time; the group engine stays in the code for Documents), "Delete all…", and the **package format of project files** (`src-tauri/src/package.rs`: one stored ZIP with a manifest, append-only small saves, atomic creation, crash repair) with commands to save, inspect, change the effects of and "Save as" a `.snpr`.
- Session 7-B4: the **recording model change** is done: the recording mode shows the current recording (in `%TEMP%\Snipmunk\current`) or one opened `.snpr` project; Save as project, Open (Ctrl+O), Save (Ctrl+S), Save as, Close, Recent projects, the questions before a new recording and before Quit, a journal of unsaved project edits, low-disk warning, the file association, and the player reading a project straight from the file by offset. Small fixes (Save count, list header, playhead, webcam border colour and thickness) are in too.
- Session 7-B5: the recording flow is fixed (a new recording closes an open project and is what you see afterwards; Discard recording; one Quit/restart path), the project header is one compact bar (rename, status chip, File menu, one main button), the **live webcam bubble** is done (excluded from capture, draggable and resizable from the countdown on; its place becomes the overlay), the `.snpr` icon with a video badge is registered by the installer hook, and the format is written down in `docs/snpr-format.md` (unknown data is kept on save; a newer major version is refused).
- Session 7-B6 (the last of Phase 7): the header (File menu left, status right) and **tabs** (current recording first, projects after it; unsaved dot, Ctrl+Tab, Ctrl+W, only the active tab loads media); **lip sync** fixed (webcam pictures dated by the camera's own time, the webcam begins at its first real picture; a test measures webcam, screen and sound offsets) with a "Webcam sync" slider (`effects.webcam.syncMs`); **Split and delete parts** (`effects.cuts`, undo/redo; format 1.1) honoured by the player, export, Copy and Share; the **scrolling screenshot**; `scripts\build-installer.bat`.
- Session 7-B7: tabs with a clear shape and `Name*` for unsaved (the recording tab has a × too), a redesigned webcam sync control, the **scrolling screenshot is now MANUAL scrolling** (you scroll; Snipmunk watches the area and places every picture on a growing canvas: up or down, sticky header/footer once, lazy images, "Scroll slower" when too fast; auto scrolling was removed because it failed in Chrome and Notepad++), tray Quit that exits at once when nothing is unsaved (the dialog was missing in screenshot mode) and asks "Stop and keep the recording?" while recording, and a clearer installer script. **Phase 7 is done.**
- **Carried to Phase 8**: a GPU export path (the decoder is the limit at 3440x1440); the installer registration of `.snpr` is untested until an installer is built.

## Phase 7.5: Documents mode (Tango-style guides) ✅
A free, offline, account-free step guide recorder for any Windows app: each step is one picture plus an automatically written text.
- **7.5-A Step recorder ✅**: the third mode (Documents), the list of guides and a read-only guide view; the recorder (mouse and keyboard hooks on their own thread, live pictures of the monitors, UI Automation on its own thread, double-click and typing grouping, shortcuts, pause, Auto/Manual, floating bar, start/step shortcuts, tray item, crash recovery); the step text in 12 languages as structured parts; the storage (`docs/documents-storage.md`); Settings → Documents. Tests in `docs/manual-tests-phase-7.5.md`.
- **7.5-B Step editor and guide files ✅**: one open guide with the `.snpd` file (`docs/snpd-format.md`; New / Open / Save / Save as, Recent, working folder with crash recovery, cropped pictures and burned-in redactions); blocks of steps and rich text (TipTap) with insert buttons, paste handling and image drop; the step editor (inline text, description, reorder, multi-select, duplicate, per-step zoom, crop, marker, annotations, blur / pixelate / black box); one document-wide undo/redo; "Record more steps"; the fixes of the 7.5-A hand test (shortcut, own-window filter, window and app names, formal German, countdown, marker shapes). Not done: the OCR quick redact on step pictures (moved to 7.5-C), reuse of the screenshot annotator code (the guide has its own SVG layer). Tests in `docs/manual-tests-phase-7.5.md`.
- **7.5-B2 Fixes after the first hand test ✅**: the grey step pictures (lazy loading of cropped pictures), taskbar / Start menu / tray / desktop texts, Store app names, Chromium accessibility, caption buttons, the guide tab and sidebar, the centred mode switch. See "7.5-B2" in `docs/manual-tests-phase-7.5.md`.
- **7.5-B3 Editor polish ✅**: one bar style for the recording, guide and screenshot overlay bars, the recording bar at the top; the "+" menu and scroll-jump fixes (block containment), Alt+arrows, selection by click; images and tables in text blocks (resize, align, crop, column widths, table toolbar); the icon step toolbar; Expand area and the picture area per step; shell steps show the shell; New guide area modes (active app, full screen, chosen window, chosen area). See "7.5-B3" in `docs/manual-tests-phase-7.5.md`.
- **7.5-C Templates and export ✅**: fixes (drag auto-scroll, page width and zoom, the frame of a guide's area, the recording mode left alone); templates in three levels (`docs/templates.md`) with a picture frame; export to PDF, Word, Markdown and HTML and "Copy as"; Quick redact on step pictures. See "7.5-C" in `docs/manual-tests-phase-7.5.md`.
- **7.5-C2 Fixes after the hand test ✅**: Quick redact finds what it missed, scans in seconds and also masks texts; step names never show what a text control holds; one docked step toolbar; template menu, number colours, header and footer texts, background picture options, cover edited in place, contents in the page view; export dialog layout; smaller debug build and `scripts/clean-build.bat`. See "7.5-C2" in `docs/manual-tests-phase-7.5.md`.
- **7.5-C3 Layout rework and fixes ✅**: a tabbed sidebar (Guide, Step, Steps outline) that folds and resizes; the tools row on the selected step; zoom and pan with every frame setting; the Blank template and a template for new guides; the editor at page size with page breaks, cover and contents on pages of their own; background picture sizing; Quick redact reads lines that were dropped and covers what follows a label; an OCR debug view in development builds. See "7.5-C3" in `docs/manual-tests-phase-7.5.md`.
- **7.5-C4 Paged canvas, cover and contents designs ✅**: the editor shows real pages with header, footer and background, laid out by the same code as print and PDF; Print preview and Print; fit page width / whole page; six cover designs with layout controls; four contents designs with leaders and options; table alignment; small sidebar fixes. See "7.5-C4" in `docs/manual-tests-phase-7.5.md`.
- **7.5-C5 UI consistency ✅**: one File icon menu in all three modes, one row above the guide pages with the zoom in it, Export and "Copy as" in a bottom bar, a red "New guide", own templates can be deleted from the gallery, no Settings icon in the title bar. See "7.5-C5" in `docs/manual-tests-phase-7.5.md`.
- **7.5-D Guide edit tools and UI consistency ✅**: the File button at the far left; one header style in Recording and Documents; the step tools as an icon grid in the Step tab; callouts typed in place, with shapes and colours, also beside the picture; spotlight and magnifier; zoom inside the chosen picture area, with a step's own setting over the guide's default. See "7.5-D" in `docs/manual-tests-phase-7.5.md`.
- **Video editor = a separate Second Dawn app** (after Documents): it opens `.snpr` (see `docs/snpr-format.md`) and normal video files and has the editing features (auto-zoom on clicks, cursor smoothing, multi-clip timeline); the shared rendering may move to a dawn-core crate. Snipmunk keeps a quick review only: play, trim, effects, export, copy, share, project files.
- Later: Stack/Grid options.
- Later for guide marks: move, resize, rotate and order for the other marks (arrows, boxes, texts); callout, magnifier and spotlight have their handles since 7.5-D.

## Phase 8: Polish and the first release (v0.1.0, Windows) ✅
- **8-A Fixes, close = quit, lightweight ✅**: a step's chosen picture area survives saving and reopening; Quick redact also masks the words of callouts and text marks; closing the window quits (the tray icon only with "Keep running in the tray"), the web view's caches are cleared on quit and the window appears with its first painted frame; every window made only when needed and destroyed after use, one web view environment with one renderer process, code loaded per mode; a repeatable memory and start-up measurement (`docs/performance.md`); unused `windows` crate features removed. Tests in `docs/manual-tests-phase-8.md`.
- **8-B Release setup ✅** (v0.1.0 and v0.1.1 released): the release pipeline as Owl-L's (Node 24 actions, both Cargo.lock entries, version **0.1.0**); the **in-app updater** (Settings → About, a quiet daily check, "Update and restart" through the unsaved-changes dialog); the installer with `.snpt` files (import after a question), one data question at uninstall and no registry left behind; the **Microsoft Store variant** and MSIX script (`docs/store.md`); `PRIVACY.md`. Not done here: code signing (SignPath application), the Store submission and its sideload test, Node 24 in the other repositories. Tests in `docs/manual-tests-phase-8.md`.
- **8-C Documentation ✅**: the README with screenshots, the user guide (`docs/user-guide/`), its pictures made by `scripts/make-docs-media.mjs` from generated content, and the Second Dawn main README.
- **8-D Clean-up ✅**: unused dependencies, code, texts and styles removed; development commands and the parked scrolling screenshot are no longer compiled into released builds; the update restart has its own wording; in the preview and in exports, the cursor stays in step with the picture (also with the software encoder and in long recordings).
- Still open from the Phase 8 list: a GPU export path everywhere; avoid reading text twice (OCR); code signing (SignPath application).

## Next
- **Microsoft Store submission**: the MSIX sideload test, then Partner Center (see `docs/store.md`).
- **AlternativeTo listing**.

## v0.2.0: portable version and shortcuts
- **Portable zip** (`Snipmunk_x.y.z_portable.zip`): all data in a `data` folder next to the exe, nothing written to Windows, update notice with a link to the download page (see `docs/portable.md`). The release workflow attaches it to every release draft.
- **Esc and Ctrl+C shortcuts.**

## v0.3: after 0.2.0
- **Scrolling screenshot, rebuilt** on a browser extension and the real scroll position (parked in 7-B8 after it failed real tests; the code is kept behind `SNIPMUNK_EXPERIMENTAL_SCROLL=1` in debug builds):
  - (a) A **Snipmunk browser extension for Chrome/Edge** that renders the full page in the browser (like Safari's full-page screenshot on iPhone) and sends it to Snipmunk.
  - (b) For **other apps**: read the real scroll position (scrollbar info / UI Automation) to place the frames, frame-to-frame matching only for fine-tuning, and per-frame detection of rows that stay still (sticky bars wherever they appear, floating decorations).
  - (c) **Test windows that copy the real failures**: a sticky bar that sticks mid-page, floating images, a GitHub-like sticky tab bar, a code editor with repetitive lines (YAML).
- **Webcam bubble resize during recording** (failed in the hand test of 7-B6).
- **Quick redact**: the remaining edge cases without a callout, if any turn up.
- **What users report** after the first release.

## Phase 9: macOS (later)
macOS support (ScreenCaptureKit behind the platform abstraction). **Linux is dropped for now.**
