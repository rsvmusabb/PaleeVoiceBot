use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub token: String,
    pub guild_id: u64,
    pub voice_channel_id: u64,
    pub milestone_channel_id: u64,
    pub state_path: PathBuf,
    pub assets_dir: PathBuf,
    pub cert_dir: PathBuf,
    pub leaderboard_dir: PathBuf,
}

fn parse_env_text(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim().to_string();
            let value = line[eq + 1..].trim().to_string();
            if !key.is_empty() {
                out.insert(key, value);
            }
        }
    }
    out
}

fn parse_u64(map: &HashMap<String, String>, key: &str) -> u64 {
    map.get(key)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
}

impl Config {
    pub fn from_env_file(path: &std::path::Path) -> Config {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let map = parse_env_text(&text);
        let base = path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let state_path = std::env::var("STATE_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| base.join("state.json"));
        let assets_dir = std::env::var("ASSETS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| base.join("assets"));
        Config {
            token: map.get("DISCORD_TOKEN").cloned().unwrap_or_default(),
            guild_id: parse_u64(&map, "GUILD_ID"),
            voice_channel_id: parse_u64(&map, "VOICE_CHANNEL_ID"),
            milestone_channel_id: parse_u64(&map, "MILESTONE_CHANNEL_ID"),
            state_path,
            assets_dir: assets_dir.clone(),
            cert_dir: std::env::var("CERT_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| base.join("certificates")),
            leaderboard_dir: std::env::var("LEADERBOARD_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| base.join("leaderboards")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_env_text_like_python_loader() {
        let map = parse_env_text(
            "# komentar\n\nDISCORD_TOKEN = abc123\nGUILD_ID= 12345 \nKOSONG=\nTANPA_SAMA\n",
        );
        assert_eq!(map.get("DISCORD_TOKEN").map(|s| s.as_str()), Some("abc123"));
        assert_eq!(map.get("GUILD_ID").map(|s| s.as_str()), Some("12345"));
        assert_eq!(map.get("KOSONG").map(|s| s.as_str()), Some(""));
        assert!(!map.contains_key("TANPA_SAMA"));
    }
}
