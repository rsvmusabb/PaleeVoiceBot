use palee_voice_bot::state::{due_milestones, State};
use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/state.json")
}

#[test]
fn fixture_loads_with_exact_schema() {
    let path = fixture_path();
    if !path.exists() {
        return;
    }
    let state = State::load(&path);
    assert_eq!(state.session_start, 1795020485);
    assert_eq!(
        state.milestones_fired,
        vec![3600, 21600, 43200, 86400, 172800, 259200, 604800, 1209600]
    );
    assert_eq!(state.crown_holder, Some(869538959607365663));
    assert_eq!(state.session_members.len(), 20);
    assert_eq!(state.voice_time.len(), 20);
    assert_eq!(
        state.names.get("1472198044878508105").map(|s| s.as_str()),
        Some("DHOEE")
    );
    assert_eq!(state.active_joins.len(), 2);
    assert_eq!(due_milestones(&state, 10_000_000), vec![2592000]);
}

#[test]
fn round_trip_keeps_every_value() {
    let path = fixture_path();
    if !path.exists() {
        return;
    }
    let state = State::load(&path);
    let tmp = std::env::temp_dir().join("palee-state-roundtrip.json");
    let _ = std::fs::remove_file(&tmp);
    let _ = std::fs::remove_file(tmp.with_extension("json.bak"));
    state.save(&tmp);
    let back = State::load(&tmp);
    assert_eq!(back.session_start, state.session_start);
    assert_eq!(back.milestones_fired, state.milestones_fired);
    assert_eq!(back.voice_time, state.voice_time);
    assert_eq!(back.achievements, state.achievements);
    assert_eq!(back.crown_holder, state.crown_holder);
    assert_eq!(back.session_members, state.session_members);
    assert_eq!(back.active_joins, state.active_joins);
    assert_eq!(back.names, state.names);
    let _ = std::fs::remove_file(&tmp);
    let _ = std::fs::remove_file(tmp.with_extension("json.bak"));
}

#[test]
fn corrupt_state_falls_back_to_backup() {
    let dir = std::env::temp_dir().join("palee-state-fallback");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("state.json");
    let backup = dir.join("state.json.bak");
    let mut good = State::default();
    good.voice_time.insert("123".to_string(), 456);
    good.save(&path);
    std::fs::write(&path, "{ rusak").unwrap();
    let loaded = State::load(&path);
    assert_eq!(loaded.session_start, 1795020485);
    assert_eq!(loaded.voice_time.get("123").copied(), Some(456));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(&backup);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn missing_state_starts_from_anchor() {
    let dir = std::env::temp_dir().join("palee-state-missing");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("state.json");
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
    let loaded = State::load(&path);
    assert_eq!(loaded.session_start, 1795020485);
    assert!(loaded.milestones_fired.is_empty());
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
    let _ = std::fs::remove_dir(&dir);
}
