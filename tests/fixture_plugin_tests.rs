//! Real-instrument lifecycle test against `VST3_TEST_PLUGIN`.
//!
//! Uses `harness = false` so the lifecycle runs on the process's main thread:
//! on macOS, `terminate` dispatches to the main thread, and libtest's worker
//! threads have no main event loop to dispatch to.
mod common;

use plugin_hostkit::preset::PresetManager;
use plugin_hostkit::{ProcessConfig, Vst3Bundle, VstInstance};

fn main() {
    // Print the sentinel only after the instance and library are dropped, so a
    // crash during teardown fails the run.
    if fixture_lifecycle_produces_audio() {
        println!("fixture: passed");
    }
}

/// Returns `false` when the fixture is absent and the test was skipped.
fn fixture_lifecycle_produces_audio() -> bool {
    let Some(path) = std::env::var_os("VST3_TEST_PLUGIN") else {
        assert_ne!(
            std::env::var("REQUIRE_TEST_PLUGIN").as_deref(),
            Ok("1"),
            "VST3_TEST_PLUGIN required"
        );
        println!("SKIPPED: VST3_TEST_PLUGIN unset");
        return false;
    };
    eprintln!("fixture: loading");
    let bundle = Vst3Bundle::from_path(std::path::Path::new(&path)).expect("fixture bundle");
    let mut instance =
        VstInstance::load(&bundle.binary_path.expect("fixture binary")).expect("load");
    // Rejection happens before native editor calls or owner-pointer use.
    assert!(unsafe { plugin_hostkit::EditorView::from_instance(&instance) }.is_err());
    eprintln!("fixture: initialize");
    instance.initialize().expect("initialize");
    eprintln!("fixture: restore state from a .vstpreset file");
    let state = instance.get_state().expect("get_state");
    assert!(!state.is_empty(), "fixture has component state");
    let preset_dir = tempfile::tempdir().expect("preset dir");
    let preset_path = preset_dir.path().join("Fixture.vstpreset");
    let bytes = common::vstpreset(&[(b"Comp", &state), (b"Info", b"<MetaInfo/>")]);
    std::fs::write(&preset_path, bytes).expect("write preset");
    let preset = PresetManager::load_preset_file(&preset_path).expect("load preset");
    assert_eq!(preset.component_state, state);
    instance
        .set_state(&preset.component_state)
        .expect("set_state");
    assert_eq!(instance.get_state().expect("get_state"), state);
    eprintln!("fixture: setup_processing");
    instance
        .setup_processing(ProcessConfig::default())
        .expect("setup_processing");
    eprintln!("fixture: activate");
    instance.activate().expect("activate");
    let mut channels =
        vec![vec![0.0; 512]; instance.primary_output_channels().expect("output layout")];
    assert!(!channels.is_empty(), "instrument needs output channels");
    let mut audible = false;
    eprintln!("fixture: validate buffer boundaries");
    let mut too_short = [0.0f32; 1];
    let mut normal = [0.0f32; 512];
    assert!(
        instance
            .process(&[], &mut [&mut normal, &mut too_short])
            .is_err()
    );
    assert!(instance.process(&[], &mut []).is_err());
    let mut oversized = vec![vec![0.0f32; 513]; channels.len()];
    let mut output: Vec<_> = oversized.iter_mut().map(Vec::as_mut_slice).collect();
    assert!(instance.process(&[], &mut output).is_err());
    let mut output: Vec<_> = channels.iter_mut().map(Vec::as_mut_slice).collect();
    assert!(instance.process(&[(512, 60, 100, 0)], &mut output).is_err());
    assert!(instance.process(&[(0, 60, 100, 16)], &mut output).is_err());
    eprintln!("fixture: process");
    for block in 0..16 {
        let mut output: Vec<_> = channels.iter_mut().map(Vec::as_mut_slice).collect();
        let events: &[(u32, u8, u8, u8)] = if block == 0 { &[(0, 60, 100, 0)] } else { &[] };
        instance.process(events, &mut output).expect("process");
        assert!(channels.iter().flatten().all(|v| v.is_finite()));
        audible |= channels.iter().flatten().any(|v| v.abs() > 1e-6);
    }
    eprintln!("fixture: deactivate");
    instance.deactivate().expect("deactivate");
    #[cfg(target_os = "macos")]
    {
        // No main run loop runs here, so a worker cannot reach the main thread:
        // terminate must refuse without consuming the instance.
        eprintln!("fixture: terminate from a worker is refused");
        instance = std::thread::spawn(move || {
            let mut on_worker = instance;
            assert!(on_worker.terminate().is_err());
            on_worker
        })
        .join()
        .expect("worker panicked");
    }
    eprintln!("fixture: terminate");
    instance.terminate().expect("terminate");
    // A finished terminate is idempotent; drop then unloads the library.
    instance.terminate().expect("second terminate");
    assert!(unsafe { plugin_hostkit::EditorView::from_instance(&instance) }.is_err());
    assert!(audible, "note-on must produce non-silent audio");
    true
}
