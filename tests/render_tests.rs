use image::GenericImageView;
use palee_voice_bot::certificate::make_certificate;
use palee_voice_bot::leaderboard::make_leaderboard;
use palee_voice_bot::render::Assets;
use palee_voice_bot::state::State;
use std::path::PathBuf;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn assets() -> Assets {
    Assets::load(&manifest_dir().join("assets")).expect("assets harus ada")
}

fn out_dir() -> PathBuf {
    let dir = manifest_dir().join("tests/output");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn renders_synthetic_leaderboard_and_certificate() {
    let assets = assets();
    let out = out_dir();
    let entries = vec![
        ("DHOEE".to_string(), 56_494),
        ("Rio Derry".to_string(), 37_933),
        ("Nabil".to_string(), 8_441),
        ("Faiz".to_string(), 4_049),
        ("Zakia".to_string(), 941),
    ];
    let board = out.join("leaderboard-synth.png");
    make_leaderboard(&entries, 11 * 3600 + 26 * 60, &board, &assets).unwrap();
    let img = image::open(&board).unwrap();
    assert_eq!(img.dimensions(), (1000, 408 + 5 * 80 + 100));

    let cert = out.join("certificate-synth.png");
    make_certificate(
        "SANTAI 1 JAM NONSTOP",
        "DHOEE & Para Penjaga Santai",
        "11 Desember 2026",
        1,
        &cert,
        &assets,
    )
    .unwrap();
    let img = image::open(&cert).unwrap();
    assert_eq!(img.dimensions(), (1200, 800));
}

#[test]
fn renders_from_live_state_copy() {
    let fixture = manifest_dir().join("tests/fixtures/state.json");
    if !fixture.exists() {
        return;
    }
    let state = State::load(&fixture);
    let assets = assets();
    let out = out_dir();
    let now = 1797200000;
    let active: std::collections::HashMap<u64, i64> = state
        .active_joins
        .iter()
        .filter_map(|(k, v)| k.parse::<u64>().ok().map(|u| (u, *v)))
        .collect();
    let totals = palee_voice_bot::state::leaderboard_totals(&state, &active, now);
    let entries = palee_voice_bot::state::resolve_leaderboard_entries(
        &totals,
        &Default::default(),
        &state.names,
        &Default::default(),
        10,
    );
    assert_eq!(entries.len(), 10);
    assert_eq!(entries[0].0, "MAS MAUL");
    let board = out.join("leaderboard-live.png");
    let elapsed = state.session_elapsed(now);
    make_leaderboard(&entries, elapsed, &board, &assets).unwrap();
    let img = image::open(&board).unwrap();
    assert_eq!(img.dimensions(), (1000, 408 + 10 * 80 + 100));

    let cert = out.join("certificate-live.png");
    make_certificate(
        "SANTAI 30 HARI NONSTOP",
        "MAS MAUL, CHLOE, DHOEE & 17 lainnya",
        "11 Desember 2026",
        9,
        &cert,
        &assets,
    )
    .unwrap();
    let img = image::open(&cert).unwrap();
    assert_eq!(img.dimensions(), (1200, 800));
}

#[test]
fn renders_empty_leaderboard() {
    let assets = assets();
    let out = out_dir();
    let board = out.join("leaderboard-empty.png");
    make_leaderboard(&[], 3600, &board, &assets).unwrap();
    let img = image::open(&board).unwrap();
    assert_eq!(img.dimensions(), (1000, 700));
}
