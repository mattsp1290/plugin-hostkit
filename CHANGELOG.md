# Changelog

## 0.2.0 (unreleased)

First release intended for crates.io. Version 0.1.0 exists only as the `v0.1.0`
Git tag.

### Breaking

- Public enums (`Vst3Error`, `ProcessMode`, `SymbolicSampleSize`,
  `PresetOrigin`, `PluginKind`) are `#[non_exhaustive]`: matches outside the
  crate need a `_` arm, and `ProcessMode` and `SymbolicSampleSize` can no
  longer be cast with `as` outside the crate (#10).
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
