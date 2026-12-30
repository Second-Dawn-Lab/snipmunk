//! Snipmunk backend: window and tray lifecycle, settings and the session store.

mod audio;
mod bubble;
mod capture;
mod commands;
mod compose;
mod cursor;
mod docexport;
mod effects;
mod error;
mod export;
mod folders;
mod freeform;
mod gallery;
mod geometry;
mod gifexport;
mod guides;
mod hotkey;
mod import;
mod language;
mod lifecycle;
mod mp4join;
mod naming;
mod ocr;
mod output;
mod package;
mod placement;
mod popups;
mod portable;
mod projects;
mod recording;
mod recstore;
mod render;
mod scrollshot;
mod secret;
mod sessions;
mod settings;
mod snpd;
mod startup;
mod steprec;
mod steptext;
// Only the parked scrolling screenshot uses it (see `scrollshot::experimental`).
#[cfg(debug_assertions)]
mod stitch;
mod store;
mod templates;
#[cfg(test)]
mod testdir;
mod thumbs;
mod titlebar;
mod tray;
mod updates;
mod webcam;
mod webview;
mod winlist;

use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use commands::AppState;

pub fn run() {
    // First of all: is this a portable start (a `portable` file next to the exe)? Decided here, once. When the folder cannot
    // be written there is nothing to run: a native message says so, and Snipmunk ends without a window.
    if let portable::Start::CannotWrite(folder) = portable::init() {
        portable::show_cannot_write(&folder);
        return;
    }
    startup::note("main");
    let mut context = tauri::generate_context!();
    // Portable: an application id of its own (see `portable::identifier`), and the windows of the configuration are made in
    // `setup`, so the web view gets its user data folder next to the exe.
    let mut configured_windows = Vec::new();
    if let Some(data) = portable::data_dir() {
        let id = portable::identifier(&context.config().identifier, data);
        context.config_mut().identifier = id;
        configured_windows = webview::defer_configured_windows(context.config_mut());
    }
    // Before any window exists: Windows groups the program's windows (taskbar, jump list, notifications) under this
    // name, the same one the installer gives the Start menu shortcut. (A packaged app has its id from the package.)
    if !store::packaged() {
        startup::set_app_id(&context.config().identifier);
    }
    // The Store build keeps its data in the package's own folder, where other programs can open the files too.
    store::use_package_folders();
    let builder = tauri::Builder::default();
    // The only network access: asks GitHub for latest.json when an update check is run (see updates.rs). The Store
    // updates its own build.
    #[cfg(not(feature = "store"))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        // Must be registered first: a second launch just brings the running window forward.
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            // Started again while it was still leaving: it comes back once it is gone.
            if lifecycle::quitting() {
                lifecycle::reopen_after_quit(args, cwd);
                return;
            }
            tray::show_main(app);
            projects::handle_args(app, &args);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .manage({
            // What a crash left in the temp folder (staged copies, drags, prints) goes now.
            export::clear_temp();
            AppState::load()
        })
        .manage(capture::Capture::new())
        .manage(recording::Recorder::new())
        .manage(steprec::GuideRec::default())
        .manage(hotkey::HotkeyManager::new())
        .manage(render::RenderJob::default())
        .manage(tray::Tray::default())
        .manage(updates::Updates::default())
        .register_uri_scheme_protocol("snipmunk-img", commands::serve_image)
        .register_uri_scheme_protocol("snipmunk-cam", bubble::serve_cam)
        .register_uri_scheme_protocol("snipmunk-cap", capture::serve)
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::set_settings,
            commands::open_settings,
            commands::quit_app,
            commands::close_action,
            commands::hide_main,
            commands::get_hotkey_status,
            commands::check_shortcut,
            hotkey::shortcut_fired,
            commands::open_url,
            commands::set_active_group,
            commands::get_current_session,
            commands::create_group,
            commands::rename_group,
            commands::delete_group,
            commands::rename_capture,
            commands::delete_capture,
            commands::reorder_captures,
            gallery::move_captures,
            gallery::duplicate_captures,
            gallery::reorder_groups,
            gallery::set_group_color,
            gallery::set_group_emoji,
            gallery::import_image,
            gallery::set_annotations,
            gallery::set_capture_thumbnail,
            gallery::replace_capture_image,
            recording::start_recording,
            recording::stop_recording,
            recording::discard_recording,
            recording::pause_recording,
            render::render_recording,
            render::cancel_render,
            commands::default_folders,
            commands::portable_info,
            commands::audio_devices,
            commands::webcam_devices,
            effects::set_effects,
            package::project_save,
            projects::project_open,
            projects::project_close,
            projects::project_rename,
            projects::project_commit,
            projects::project_save_copy,
            projects::project_recent,
            projects::project_recent_remove,
            projects::project_journal,
            bubble::bubble_resize,
            projects::cancel_quit,
            projects::take_pending_open,
            projects::take_pending_guide,
            projects::take_pending_templates,
            templates::templates_peek,
            projects::current_recording,
            projects::discard_current_recording,
            render::export_recording,
            render::estimate_export,
            commands::take_settings_tab,
            commands::refresh_recordings,
            recording::unfinished_recordings,
            recording::recover_recording,
            recording::drop_unfinished_recording,
            recording::cancel_countdown,
            recording::recbar_fit,
            recording::recording_state,
            recording::video_starts,
            export::export_begin,
            export::export_stage,
            export::export_save,
            export::export_zip,
            export::export_clipboard,
            export::export_open_editor,
            export::open_folder,
            export::show_in_explorer,
            export::open_file,
            export::pick_project_save,
            export::pick_project_open,
            export::pick_guide_save,
            export::pick_guide_open,
            export::open_save_folder,
            export::captures_saved,
            export::share_supported,
            export::pictures_folder,
            export::export_share,
            export::export_drag,
            export::pick_folder,
            export::pick_images,
            export::read_picked_file,
            ocr::ocr_status,
            ocr::ocr_get,
            ocr::ocr_texts,
            ocr::ocr_recognize,
            ocr::copy_text,
            ocr::copy_table,
            ocr::open_os_settings,
            // A command with a `cfg` line is for development (and, where it says so, measurement) builds: a released
            // program does not have it.
            #[cfg(any(debug_assertions, feature = "measure-guard"))]
            gallery::debug_seed_session,
            steprec::guide_start,
            steprec::guide_record_more,
            steprec::guide_pause,
            steprec::guide_resume,
            steprec::guide_take_step,
            steprec::guide_state,
            steprec::guide_bar_fit,
            steprec::guide_stop,
            steprec::guide_cancel,
            #[cfg(debug_assertions)]
            steprec::dev_guide_start,
            #[cfg(debug_assertions)]
            steprec::dev_guide_inject,
            #[cfg(all(windows, debug_assertions))]
            steprec::dev_guide_scenario,
            #[cfg(debug_assertions)]
            steprec::dev_guide_bar,
            snpd::doc_state,
            snpd::doc_read,
            snpd::doc_write,
            snpd::doc_close,
            #[cfg(debug_assertions)]
            snpd::doc_new,
            snpd::doc_open,
            snpd::doc_save,
            snpd::doc_recent,
            snpd::doc_recent_remove,
            snpd::doc_add_image,
            snpd::doc_add_step_image,
            snpd::doc_add_blank_step,
            docexport::doc_export_picture,
            docexport::export_write,
            docexport::pick_export_save,
            docexport::export_pdf,
            docexport::export_cancel,
            docexport::doc_ocr,
            docexport::doc_ink,
            templates::templates_list,
            templates::templates_save,
            templates::templates_use,
            templates::templates_rename,
            templates::templates_delete,
            templates::templates_export,
            templates::templates_import,
            templates::templates_export_many,
            templates::pick_templates_open,
            guides::guide_recover,
            #[cfg(any(debug_assertions, feature = "measure-guard"))]
            guides::dev_guide_seed,
            #[cfg(debug_assertions)]
            scrollshot::experimental_scroll,
            #[cfg(debug_assertions)]
            scrollshot::scroll_done,
            #[cfg(debug_assertions)]
            scrollshot::scroll_cancel,
            #[cfg(all(windows, debug_assertions))]
            scrollshot::dev_scroll_test,
            titlebar::set_maximize_rect,
            capture::start_capture,
            #[cfg(any(debug_assertions, feature = "measure-guard"))]
            capture::dev_capture_guard,
            capture::capture_overlay_info,
            capture::capture_overlay_ready,
            capture::capture_cancel,
            capture::capture_set_mode,
            capture::capture_set_delay,
            capture::capture_finish,
            popups::toast_open,
            popups::countdown_value,
            popups::toast_info,
            #[cfg(any(debug_assertions, feature = "measure-guard"))]
            capture::dev_overlay_timing,
            startup::app_ready,
            updates::update_state,
            updates::update_check,
            updates::update_install,
        ])
        .setup(move |app| {
            // (portable only: the main window is made here)
            webview::make_configured_windows(app.handle(), &configured_windows)?;
            // (the main window and its web view exist from here on)
            startup::note("setup");
            let settings = app.state::<AppState>().settings.lock().unwrap().clone();
            // A project file given on the command line (double-click in Explorer) is opened by the page once it is ready.
            projects::handle_args(app.handle(), &std::env::args().collect::<Vec<_>>());
            if let Some(main) = app.get_webview_window("main") {
                webview::disable_browser_accelerators(&main);
                // The window is created hidden: it gets the theme's background and its old place before it is shown.
                lifecycle::paint_background(&main, &settings.theme);
                placement::restore(&main);
            }
            // Also installs the capture shortcut and the tray icon.
            commands::apply(app.handle(), &settings);
            // Sessions saved by earlier versions get sharp thumbnails for the large gallery view (background thread).
            thumbs::spawn_upgrade(app.handle().clone());
            // A start by Windows itself (`--hidden`, from the autostart entry or the Store package's start-up task) stays
            // out of sight: in the tray when Snipmunk is to keep running there, else minimized. Every other start, and
            // the one right after an update, shows the window as soon as its page has painted (see `startup`).
            let quiet = startup::launched_hidden(std::env::args());
            let updated = updates::started_by_update();
            if quiet && !updated {
                startup::start_out_of_sight(app.handle(), &settings.close_action);
            } else {
                startup::show_when_painted(app.handle());
            }
            updates::check_after_start(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    if let Some(w) = window.app_handle().get_webview_window("main") {
                        placement::track(&w);
                        lifecycle::follow(&w);
                    }
                }
                WindowEvent::Focused(_) => {
                    if let Some(w) = window.app_handle().get_webview_window("main") {
                        lifecycle::follow(&w);
                    }
                }
                WindowEvent::CloseRequested { api, .. } => {
                    let behavior = window
                        .app_handle()
                        .state::<AppState>()
                        .settings
                        .lock()
                        .unwrap()
                        .close_action
                        .clone();
                    api.prevent_close();
                    placement::flush();
                    match crate::projects::close_behavior(&behavior) {
                        crate::projects::CloseBehavior::Hide => {
                            tray::hide_to_tray(window.app_handle())
                        }
                        crate::projects::CloseBehavior::Quit => {
                            crate::projects::request_quit(window.app_handle())
                        }
                        // The frontend shows the dialog and answers with `close_action`.
                        crate::projects::CloseBehavior::Ask => {
                            let _ = window.emit("close-requested", ());
                        }
                    }
                }
                _ => {}
            }
        })
        .build(context)
        .expect("error while building Snipmunk")
        .run(|app, event| {
            // While quitting, the windows go before the process does: that alone must not end it.
            if let tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } = &event
            {
                if lifecycle::quitting() {
                    api.prevent_exit();
                }
            }
            if let tauri::RunEvent::Exit = event {
                lifecycle::clear_at_end(app);
                startup::note("quit-done");
                // (after everything is cleared away)
                lifecycle::reopen_if_asked(app);
            }
        });
}
