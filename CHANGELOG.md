# Changelog

## 0.2.1 (2026-12-31)

Released as commit `7751034` on `main`. There is no Git tag or crates.io
release; pin the commit with `rev` (see the README).

### Fixed

- `PresetManager::load_preset_file` reads the component and controller state
  from the `.vstpreset` chunk list. Before, everything after the header
  (controller state, metadata and the chunk list included) was returned as
  component state, which a plug-in may reject or misread, and
  `controller_state` was always empty.

### Changed

- A file with a VST3 header that is truncated, has a broken chunk list or has no
  component chunk is now an error. Files without the header are still returned
  whole as component state.

## 0.2.0 (2026-12-20)

Released as commit `2373022` on `main`. There is no Git tag or crates.io
release; pin the commit with `rev` (see the README).

### Breaking

- Public enums (`Vst3Error`, `ProcessMode`, `SymbolicSampleSize`,
  `PresetOrigin`, `PluginKind`) are `#[non_exhaustive]`: matches outside the
  crate need a `_` arm (#10).
- On macOS, `VstInstance::terminate` called from a thread that cannot reach the
  main thread now returns an error instead of panicking; dropping such an
  instance leaks the plug-in rather than unloading it under itself (#6).

### Fixed

- A panic during `terminate` no longer lets drop unload the library while the
  plug-in may still run; a later `terminate` returns an error (#9).
- The scanner helper is found as `plugin-scanner.exe` on Windows (#8), though
  Windows is not supported in 0.x.

### Changed

- Dependencies use caret version requirements instead of exact `=` pins (#12).
- The VST Compatible logo is no longer in the repository or package; the
  package has an explicit file list (#11).

### Documentation

- How to ship the `plugin-scanner` helper with an application (#8).
- macOS threading rules for `terminate` and drop (#5).
- crates.io metadata and docs.rs targets for macOS and Linux (#3).
- The 0.x releases support macOS and Linux (#11).

## 0.1.0

Git tag `v0.1.0` only; not published to crates.io.
