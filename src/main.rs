use palee_voice_bot::bot::{BotData, Handler};
use palee_voice_bot::config::Config;
use palee_voice_bot::render::Assets;
use serenity::all::*;
use songbird::SerenityInit;
use std::path::PathBuf;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let env_path = std::env::var("ENV_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| exe_dir.join(".env"));
    let env_path = if env_path.exists() {
        env_path
    } else {
        PathBuf::from(".env")
    };
    let config = Config::from_env_file(&env_path);
    if config.token.is_empty() {
        tracing::error!("DISCORD_TOKEN kosong: isi .env dulu (lihat .env.example)");
        std::process::exit(1);
    }
    if config.guild_id == 0 || config.voice_channel_id == 0 {
        tracing::error!("GUILD_ID atau VOICE_CHANNEL_ID belum diset di .env");
        std::process::exit(1);
    }
    for dir in [&config.cert_dir, &config.leaderboard_dir] {
        if let Err(e) = std::fs::create_dir_all(dir) {
            tracing::warn!("gagal bikin direktori {}: {e}", dir.display());
        }
    }
    let assets = match Assets::load(&config.assets_dir) {
        Ok(a) => Arc::new(a),
        Err(e) => {
            tracing::error!("gagal load assets: {e}");
            std::process::exit(1);
        }
    };
    let data = BotData::new(config, assets);
    let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_VOICE_STATES;
    let mut client = Client::builder(&data.config.token, intents)
        .event_handler(Handler { data: data.clone() })
        .register_songbird()
        .await
        .expect("gagal bikin client Discord");
    if let Err(e) = client.start().await {
        tracing::error!("client berhenti: {e:?}");
        std::process::exit(1);
    }
}
