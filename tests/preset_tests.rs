//! Integration tests for VST3 preset management.

mod common;
use common::create_fake_preset;
use plugin_hostkit::Vst3Error;
use plugin_hostkit::preset::{PresetData, PresetManager};

#[test]
fn load_preset_via_manager() {
    let tmp = tempfile::tempdir().unwrap();
    let preset_path = create_fake_preset(tmp.path(), "TestPreset");

    // Use the public load_preset_file API
    let data = PresetManager::load_preset_file(&preset_path).unwrap();
    assert!(!data.component_state.is_empty());
}

/// Bytes of a `.vstpreset` file laid out the way the VST3 SDK writes it: a
/// 48-byte header, the chunk data, then the chunk list the header points to.
fn vstpreset(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut data = b"VST3".to_vec();
    data.extend_from_slice(&1i32.to_le_bytes()); // format version
    data.extend_from_slice(b"0123456789ABCDEF0123456789ABCDEF"); // class ID
    data.extend_from_slice(&0i64.to_le_bytes()); // chunk list offset, set below
    let mut list = b"List".to_vec();
    list.extend_from_slice(&(chunks.len() as i32).to_le_bytes());
    for (id, bytes) in chunks {
        list.extend_from_slice(*id);
        list.extend_from_slice(&(data.len() as i64).to_le_bytes());
        list.extend_from_slice(&(bytes.len() as i64).to_le_bytes());
        data.extend_from_slice(bytes);
    }
    let list_offset = data.len() as i64;
    data[40..48].copy_from_slice(&list_offset.to_le_bytes());
    data.extend_from_slice(&list);
    data
}

fn load_bytes(data: &[u8]) -> Result<PresetData, Vst3Error> {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("Preset.vstpreset");
    std::fs::write(&path, data).unwrap();
    PresetManager::load_preset_file(&path)
}

#[test]
fn component_and_controller_chunks_are_separated() {
    let preset = load_bytes(&vstpreset(&[
        (b"Comp", &[10, 20, 30, 40, 50]),
        (b"Cont", &[60, 70]),
        (b"Info", b"<?xml version=\"1.0\"?><MetaInfo/>"),
    ]))
    .unwrap();
    assert_eq!(preset.component_state, [10, 20, 30, 40, 50]);
    assert_eq!(preset.controller_state, [60, 70]);
}

#[test]
fn chunks_are_found_by_id_not_position() {
    let preset = load_bytes(&vstpreset(&[
        (b"Info", b"<MetaInfo/>"),
        (b"Cont", &[60, 70]),
        (b"Comp", &[10, 20]),
    ]))
    .unwrap();
    assert_eq!(preset.component_state, [10, 20]);
    assert_eq!(preset.controller_state, [60, 70]);
}

#[test]
fn controller_chunk_is_optional() {
    let preset = load_bytes(&vstpreset(&[(b"Comp", &[1, 2, 3])])).unwrap();
    assert_eq!(preset.component_state, [1, 2, 3]);
    assert!(preset.controller_state.is_empty());
}

#[test]
fn file_without_vst3_header_is_raw_component_state() {
    let raw: Vec<u8> = (0..64).collect();
    let preset = load_bytes(&raw).unwrap();
    assert_eq!(preset.component_state, raw);
    assert!(preset.controller_state.is_empty());
}

/// A damaged VST3 file is an error: handing its bytes to the plug-in as state
/// could load the wrong sound.
#[test]
fn damaged_vst3_files_are_rejected() {
    let good = vstpreset(&[(b"Comp", &[1, 2, 3, 4]), (b"Cont", &[5, 6])]);
    assert!(load_bytes(&good).is_ok());
    let list = good.len() - (8 + 2 * 20);

    for len in [4, 47, 48, list, list + 7, good.len() - 1] {
        assert!(load_bytes(&good[..len]).is_err(), "truncated to {len}");
    }

    let patched = |at: usize, bytes: &[u8]| {
        let mut data = good.clone();
        data[at..at + bytes.len()].copy_from_slice(bytes);
        load_bytes(&data)
    };
    for offset in [0, -1, 48, i64::MIN, i64::MAX] {
        assert!(patched(40, &offset.to_le_bytes()).is_err(), "list {offset}");
    }
    for count in [-1, 3, i32::MAX] {
        assert!(patched(list + 4, &count.to_le_bytes()).is_err(), "{count}");
    }
    let (comp_offset, comp_size) = (list + 12, list + 20);
    for value in [-1, good.len() as i64 + 1, i64::MAX] {
        assert!(patched(comp_offset, &value.to_le_bytes()).is_err());
        assert!(patched(comp_size, &value.to_le_bytes()).is_err());
    }

    let no_component = vstpreset(&[(b"Cont", &[5, 6])]);
    assert!(load_bytes(&no_component).is_err());
}

#[test]
fn factory_presets_indexed_correctly() {
    let mut mgr = PresetManager::new("test-synth".into(), "Test Synth".into());
    mgr.add_factory_presets(vec![
        "Init".into(),
        "Warm Pad".into(),
        "Deep Bass".into(),
        "Pluck Lead".into(),
    ]);

    let presets = mgr.presets();
    assert_eq!(presets.len(), 4);
    assert_eq!(presets[0].name, "Init");
    assert_eq!(presets[0].index, 0);
    assert_eq!(presets[3].name, "Pluck Lead");
    assert_eq!(presets[3].index, 3);
    assert!(
        presets
            .iter()
            .all(|p| p.origin == plugin_hostkit::PresetOrigin::Factory)
    );
}

#[test]
fn load_too_small_preset_fails() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("tiny.vstpreset");
    std::fs::write(&path, [0u8; 2]).unwrap();

    assert!(PresetManager::load_preset_file(&path).is_err());
}
