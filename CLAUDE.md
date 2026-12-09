# Snipmunk: notes for Claude

## Platform code
- Windows-only APIs (the `windows` crate, WinRT, Win32, Media Foundation, WASAPI, UI Automation, hooks, registry) live only in platform-specific modules (for example `*_win.rs` or a `platform/windows/` folder).
- Shared logic (editor, formats, settings, commands, UI) must not call Windows APIs directly; it goes through a small interface or trait that the Windows module implements.
- New features: put the platform part behind such an interface from the start, so a macOS implementation can be added later without touching shared code.
- Don't refactor existing code for this now; only follow it in new or changed code.

## Standing rules
- Licenses: MIT, Apache, BSD, ISC, zlib or MPL only.
- Strings go in all 12 locales.
- `cargo fmt` only with `-p snipmunk`.
- Gates: `eslint .`, typecheck, JS tests, `cargo fmt -p snipmunk --check`, `clippy -D warnings` with and without `--features store`, and `cargo test` when Rust changed.
- Test instances only with `SNIPMUNK_NO_REAL_CAPTURE=1`, and their WebView2 data outside the user's real profile.
- No real screen, microphone, webcam or input on the developer's desktop.
- Never create, print or store secrets.
- Keep testing light.
