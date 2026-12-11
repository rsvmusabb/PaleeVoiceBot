use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

pub const SESSION_ANCHOR: i64 = 1795020485;

pub const MILESTONES: [i64; 9] = [
    3600, 21600, 43200, 86400, 172800, 259200, 604800, 1209600, 2592000,
];

#[derive(Debug, Clone)]
pub struct Achievement {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub seconds: i64,
    pub color: u32,
}

pub const ACHIEVEMENTS: [Achievement; 5] = [
    Achievement {
        key: "pendatang",
        name: "🌱 Pendatang Santai",
        desc: "Nongkrong pertama di Santai (10 menit)",
        seconds: 600,
        color: 0xF8A5C2,
    },
    Achievement {
        key: "penikmat",
        name: "☕ Penikmat Santai",
        desc: "Total 1 jam nongkrong di Santai",
        seconds: 3600,
        color: 0xF472B6,
    },
    Achievement {
        key: "rajin",
        name: "🔥 Rajin Nongkrong",
        desc: "Total 5 jam nongkrong di Santai",
        seconds: 5 * 3600,
        color: 0xEC4899,
    },
    Achievement {
        key: "penjaga_malam",
        name: "🌙 Penjaga Malam",
        desc: "Total 12 jam nongkrong di Santai",
        seconds: 12 * 3600,
        color: 0x8B5CF6,
    },
    Achievement {
        key: "legenda",
        name: "💎 Legenda Santai",
        desc: "Total 24 jam nongkrong di Santai",
        seconds: 24 * 3600,
        color: 0xF59E0B,
    },
];

pub const CROWN: Achievement = Achievement {
    key: "raja",
    name: "👑 Raja Santai",
    desc: "#1 paling lama nongkrong di Santai",
    seconds: 0,
    color: 0xFFD700,
};

fn default_session_start() -> i64 {
    SESSION_ANCHOR
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    #[serde(default = "default_session_start")]
    pub session_start: i64,
    #[serde(default)]
    pub milestones_fired: Vec<i64>,
    #[serde(default)]
    pub voice_time: BTreeMap<String, i64>,
    #[serde(default)]
    pub achievements: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub crown_holder: Option<u64>,
    #[serde(default)]
    pub session_members: Vec<u64>,
    #[serde(default)]
    pub active_joins: BTreeMap<String, i64>,
    #[serde(default)]
    pub names: BTreeMap<String, String>,
}

impl Default for State {
    fn default() -> Self {
        State {
            session_start: SESSION_ANCHOR,
            milestones_fired: Vec::new(),
            voice_time: BTreeMap::new(),
            achievements: BTreeMap::new(),
            crown_holder: None,
            session_members: Vec::new(),
            active_joins: BTreeMap::new(),
            names: BTreeMap::new(),
        }
    }
}

impl State {
    pub fn load(path: &Path) -> State {
        for candidate in [path.to_path_buf(), path.with_extension("json.bak")] {
            if let Ok(text) = std::fs::read_to_string(&candidate) {
                if let Ok(state) = serde_json::from_str::<State>(&text) {
                    if candidate != path {
                        tracing::warn!("state.json rusak atau hilang, dipulihkan dari backup");
                    }
                    return state;
                }
            }
        }
        let state = State::default();
        state.save(path);
        state
    }

    pub fn save(&self, path: &Path) {
        let tmp = path.with_extension("json.tmp");
        match serde_json::to_string(self) {
            Ok(text) => {
                if std::fs::write(&tmp, text).is_err() {
                    tracing::warn!("gagal menulis state tmp");
                    return;
                }
                if std::fs::rename(&tmp, path).is_err() {
                    tracing::warn!("gagal memindah state tmp ke state.json");
                    return;
                }
                let backup = path.with_extension("json.bak");
                if std::fs::copy(path, backup).is_err() {
                    tracing::warn!("gagal menulis backup state.json");
                }
            }
            Err(e) => tracing::warn!("gagal serialisasi state: {e}"),
        }
    }

    pub fn session_elapsed(&self, now: i64) -> i64 {
        (now - self.session_start).max(0)
    }
}

pub fn total_time(state: &State, active: &HashMap<u64, i64>, user_id: u64, now: i64) -> i64 {
    let mut total = state
        .voice_time
        .get(&user_id.to_string())
        .copied()
        .unwrap_or(0);
    if let Some(start) = active.get(&user_id) {
        total += (now - start).max(0);
    }
    total
}

pub fn accumulate(state: &mut State, active: &mut HashMap<u64, i64>, user_id: u64, now: i64) {
    let start = active.remove(&user_id);
    state.active_joins.remove(&user_id.to_string());
    if let Some(start) = start {
        let spent = (now - start).max(0);
        if spent > 0 {
            let entry = state.voice_time.entry(user_id.to_string()).or_insert(0);
            *entry += spent;
        }
    }
}

pub fn track_session_member(state: &mut State, user_id: u64) {
    if !state.session_members.contains(&user_id) {
        state.session_members.push(user_id);
    }
}

pub fn remember_name(state: &mut State, user_id: u64, display_name: &str) {
    let key = user_id.to_string();
    if state.names.get(&key).map(|s| s.as_str()) != Some(display_name) {
        state.names.insert(key, display_name.to_string());
    }
}

pub fn due_milestones(state: &State, elapsed: i64) -> Vec<i64> {
    MILESTONES
        .iter()
        .copied()
        .filter(|ms| elapsed >= *ms && !state.milestones_fired.contains(ms))
        .collect()
}

pub fn next_achievement(total: i64) -> Option<&'static Achievement> {
    ACHIEVEMENTS.iter().find(|a| total < a.seconds)
}

pub fn leaderboard_totals(state: &State, active: &HashMap<u64, i64>, now: i64) -> Vec<(u64, i64)> {
    let mut totals: HashMap<u64, i64> = HashMap::new();
    for (k, v) in &state.voice_time {
        if let Ok(uid) = k.parse::<u64>() {
            totals.insert(uid, *v);
        }
    }
    for (uid, start) in active {
        let entry = totals.entry(*uid).or_insert(0);
        *entry += (now - start).max(0);
    }
    let mut top: Vec<(u64, i64)> = totals.into_iter().collect();
    top.sort_by_key(|a| std::cmp::Reverse(a.1));
    top
}

pub fn resolve_leaderboard_entries(
    totals: &[(u64, i64)],
    names: &HashMap<u64, String>,
    state_names: &BTreeMap<String, String>,
    bots: &HashMap<u64, bool>,
    limit: usize,
) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    for (uid, secs) in totals.iter().take(limit) {
        if let Some(name) = state_names.get(&uid.to_string()) {
            if bots.get(uid).copied().unwrap_or(false) {
                continue;
            }
            out.push((name.clone(), *secs));
            continue;
        }
        if let Some(name) = names.get(uid) {
            if bots.get(uid).copied().unwrap_or(false) {
                continue;
            }
            out.push((name.clone(), *secs));
        }
    }
    out
}

pub fn session_names(
    state: &State,
    active: &HashMap<u64, i64>,
    now: i64,
    bot_id: u64,
    members: &HashMap<u64, (String, bool)>,
) -> String {
    let mut named: Vec<(i64, String)> = Vec::new();
    for uid in &state.session_members {
        if *uid == bot_id {
            continue;
        }
        if let Some((name, is_bot)) = members.get(uid) {
            if !is_bot {
                named.push((total_time(state, active, *uid, now), name.clone()));
            }
        } else if let Some(name) = state.names.get(&uid.to_string()) {
            named.push((total_time(state, active, *uid, now), name.clone()));
        }
    }
    named.sort_by_key(|a| std::cmp::Reverse(a.0));
    let names: Vec<String> = named.into_iter().map(|(_, n)| n).collect();
    match names.len() {
        0 => "Para Penjaga Santai".to_string(),
        1 => names[0].clone(),
        2 => format!("{} & {}", names[0], names[1]),
        3 => format!("{}, {} & {}", names[0], names[1], names[2]),
        n => format!(
            "{}, {}, {} & {} lainnya",
            names[0],
            names[1],
            names[2],
            n - 3
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_never_resets() {
        assert_eq!(State::default().session_start, 1795020485);
        let parsed: State = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.session_start, 1795020485);
    }

    #[test]
    fn due_milestones_match_python() {
        let s = State {
            milestones_fired: vec![3600, 21600],
            ..Default::default()
        };
        assert_eq!(due_milestones(&s, 50000), vec![43200]);
        assert_eq!(due_milestones(&s, 100), Vec::<i64>::new());
    }

    #[test]
    fn earned_and_next() {
        let earned: Vec<&str> = ACHIEVEMENTS
            .iter()
            .filter(|a| 90000 >= a.seconds)
            .map(|a| a.key)
            .collect();
        assert_eq!(
            earned,
            vec!["pendatang", "penikmat", "rajin", "penjaga_malam", "legenda"]
        );
        assert_eq!(next_achievement(600).unwrap().key, "penikmat");
        assert!(next_achievement(100000).is_none());
    }

    #[test]
    fn names_format_matches_python() {
        let mut s = State {
            session_members: vec![1, 2, 3, 4, 5],
            ..Default::default()
        };
        s.names.insert("1".into(), "Satu".into());
        s.names.insert("2".into(), "Dua".into());
        s.names.insert("3".into(), "Tiga".into());
        s.names.insert("4".into(), "Empat".into());
        s.names.insert("5".into(), "Lima".into());
        let active = HashMap::new();
        let members = HashMap::new();
        assert_eq!(
            session_names(&s, &active, 1000, 999, &members),
            "Satu, Dua, Tiga & 2 lainnya"
        );
    }
}
