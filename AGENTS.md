# Contributing with agents

Keep the experience quiet, beautiful, inexpensive to run, and easy to extend.
Read README.md and DESIGN.md before changing the renderer or scene lifecycle.

- One Rust implementation must build for native Linux and WebAssembly.
- Each piece owns original procedural visuals and an original soundscape.
- Keep audio modest, user-controllable, and gesture-initiated in browsers,
  except in the screensaver build.
- Preserve UTC-hour determinism; use fixed-width integer arithmetic.
- Avoid unnecessary abstractions while the catalog has one piece.
- Add comments only when the reason cannot be expressed by the code.
- Run formatting, tests, Clippy, native release, and wasm release builds.
- Inspect render captures and audio before claiming aesthetic improvements.
- Report the actual hardware and browser tested; do not infer performance on
  other devices from one successful run.
- Keep generated builds and captures out of source control.
