# plugin-hostkit

Rust utilities for hosting VST3 plug-ins: discovery, crash-isolated metadata
scanning, component and controller lifecycle, state, and native editor views.
Extracted from the author's multisamples host, with application types and
product-specific preset scanners removed. MIT licensed; Rust 1.93 or newer.

VST is a registered trademark of Steinberg Media Technologies GmbH.
This project is not affiliated with or endorsed by Steinberg.

## Install

```toml
[dependencies]
plugin-hostkit = { git = "https://github.com/mattsp1290/plugin-hostkit", rev = "7751034f42aa8b71310a91199f5a3c795b34d2b5" }
```

0.2.1 is commit `7751034` on `main`; releases are pinned commits, with no
Git tag or crates.io release. Changes are listed in
[CHANGELOG.md](CHANGELOG.md).

## Load and process

```sh
cargo run --example scan
cargo run --example load -- /path/to/Instrument.vst3
```

The lifecycle is `VstInstance::load` → `initialize` → `setup_processing` →
`activate` → `process` → `deactivate` → `terminate`. `ProcessConfig::new`
accepts the sample rate in hertz as `f64`. See [the load example](examples/load.rs).
`PluginDescriptor` exposes raw subcategories; `PluginKind::from_subcategories`
classifies instruments, effects, and other plugins. `PresetManager` discovers
standard preset files and stores caller-provided factory preset names; querying
factory programs is currently a stub. `PresetManager::load_preset_file` reads the
component and controller state from a `.vstpreset` file's chunk list and returns
an error for a damaged file; a file without a VST3 header is taken as raw
component state. It does not check that the preset belongs to your plug-in.

## Scanner helper

`PluginScanner::bundle_to_info` reads a plug-in's categories from its
`moduleinfo.json` when that file lists them, and otherwise loads the plug-in in a
`plugin-scanner` helper process so that a crash cannot take your app down. If
the helper is missing, that step is skipped without an error and the
subcategories stay empty, so `PluginKind::from_subcategories` returns `Other`.

Cargo does not build binaries from dependencies, so your application ships its
own helper:

1. Add `src/bin/plugin-scanner.rs` containing
   `fn main() { plugin_hostkit::scanner_cli_main() }`
   (see [the downstream wrapper](examples/custom_scanner.rs)).
2. Run `cargo build`, which puts it beside your executable in `target/debug` or
   `target/release`, where the scanner looks by default. `cargo run --bin <app>`
   builds only `<app>`, so build once first.
3. When packaging, put it next to the main executable (in a macOS app bundle,
   `Contents/MacOS/`) and sign it with the app. (Windows is not supported in 0.x; the lookup
   there expects `plugin-scanner.exe`.)
4. Anywhere else, call `scanner::set_scanner_binary(PathBuf)` before the first
   scan.

Blacklisted failures are persisted under the platform's local data directory in
`plugin-hostkit/plugin_blacklist.json`. Call `scanner::set_blacklist_path(PathBuf)`
before the first scan to override that location. Both setters are process-wide;
a late setter returns the rejected path. `clear_blacklist` permits rescanning.

## Platform status

The 0.x releases support macOS and Linux.

| Platform | Evidence |
| --- | --- |
| macOS | Original host used daily by the author; extracted crate tested locally with Vital. CI runs the mandatory SDK fixture test on Apple silicon. AppKit lifecycle and editor operations require the main thread and a serviced event loop. |
| Linux | Extracted crate tested locally on Linux x86_64 with the pinned SDK note-expression instrument, including finite, non-silent audio. CI repeats that mandatory fixture test. |
| Windows | Not supported in 0.x. Conditional code exists but is not validated or tested in CI, and native editor hosting is not implemented. |

## Safety and limitations

Plugins process audio in your process and can crash, hang, or corrupt memory.
Metadata scanning uses a disposable helper with a timeout and persistent blacklist.
For render isolation, use a child process; see
[plugin-render-bridge](https://github.com/mattsp1290/plugin-render-bridge).
On macOS, `VstInstance::terminate` and dropping a live instance run on the
main thread: call them from the main thread or while the main run loop is
running. From a plain worker or a libtest test thread, `terminate` returns an
error and a drop logs it and leaks the plugin.
Native faults terminate the process; the host does not jump through Rust or
foreign frames to recover. `EditorView::from_instance` is unsafe: its instance
must stay alive and initialized until the editor is closed and dropped. Serialize
native UI operations on the main thread and keep its event loop serviced during
worker dispatch and native-owner cleanup. Allow asynchronous GUI startup to run before
closing a view, with the normal application event loop.

The current bus setup is instrument-oriented and accepts Float32 processing. Use
`primary_output_channels()` for the negotiated channel count; `bus_info()` reports
bus counts. Processing rejects mismatched buffers, oversized blocks, and invalid MIDI. Loading a plugin is not a claim
of full compatibility with every plugin or bus arrangement. Diagnostics remain
enabled through `tracing`; the main-thread freeze watchdog is macOS-only.
`watchdog::start_with_prefix` configures its diagnostic filenames.

## Development

```sh
cargo build --all-targets --locked
cargo test --locked -- --nocapture
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --check
cargo doc --no-deps
```

Plugin-dependent tests print `SKIPPED:` when their fixture is absent.
`VST3_TEST_PLUGIN` selects the instrument fixture; `REQUIRE_TEST_PLUGIN=1`
makes a missing fixture fatal. The fixture test sends a note and verifies
finite, non-silent output. The fixture, Vital editor and signal tests use
custom harnesses to preserve main-thread and subprocess behavior.

See [hosting notes](docs/hosting-notes.md), [publication audit](docs/publication-audit.md),
and [third-party notices](THIRD-PARTY-NOTICES.md).
