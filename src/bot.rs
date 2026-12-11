use crate::certificate::make_certificate;
use crate::config::Config;
use crate::fmt::{fmt_dur, indonesian_date, milestone_label};
use crate::leaderboard::make_leaderboard;
use crate::render::Assets;
use crate::state::{
    accumulate, due_milestones, leaderboard_totals, next_achievement, remember_name,
    resolve_leaderboard_entries, session_names, total_time, track_session_member, State,
    ACHIEVEMENTS, CROWN, MILESTONES,
};
use serenity::all::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{Mutex, RwLock};
use tokio_tungstenite::tungstenite::Message;

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub struct BotData {
    pub config: Config,
    pub state: RwLock<State>,
    pub active_joins: RwLock<HashMap<u64, i64>>,
    pub ach_roles: RwLock<HashMap<String, RoleId>>,
    pub assets: Arc<Assets>,
    pub join_lock: Mutex<()>,
    pub last_join_attempt: Mutex<Option<Instant>>,
    pub loops_started: AtomicBool,
    pub snapshot_done: AtomicBool,
}

impl BotData {
    pub fn new(config: Config, assets: Arc<Assets>) -> Arc<BotData> {
        let state = State::load(&config.state_path);
        Arc::new(BotData {
            config,
            state: RwLock::new(state),
            active_joins: RwLock::new(HashMap::new()),
            ach_roles: RwLock::new(HashMap::new()),
            assets,
            join_lock: Mutex::new(()),
            last_join_attempt: Mutex::new(None),
            loops_started: AtomicBool::new(false),
            snapshot_done: AtomicBool::new(false),
        })
    }

    pub fn guild_id(&self) -> GuildId {
        GuildId::new(self.config.guild_id)
    }

    pub fn voice_channel_id(&self) -> ChannelId {
        ChannelId::new(self.config.voice_channel_id)
    }

    pub fn milestone_channel_id(&self) -> ChannelId {
        ChannelId::new(self.config.milestone_channel_id)
    }

    pub async fn ensure_connected(&self, ctx: &Context, force: bool) {
        let cfg = &self.config;
        if cfg.guild_id == 0 || cfg.voice_channel_id == 0 {
            return;
        }
        if !force {
            let mut last = self.last_join_attempt.lock().await;
            if let Some(t) = *last {
                if t.elapsed() < Duration::from_secs(3) {
                    return;
                }
            }
            *last = Some(Instant::now());
        }
        let _guard = self.join_lock.lock().await;
        let Some(manager) = songbird::get(ctx).await else {
            return;
        };
        let guild_id = self.guild_id();
        let channel_id = self.voice_channel_id();
        if let Some(call) = manager.get(guild_id) {
            let call = call.lock().await;
            if call.current_channel() == Some(channel_id.into()) {
                return;
            }
        }
        {
            let mut last = self.last_join_attempt.lock().await;
            *last = Some(Instant::now());
        }
        let _ = manager.remove(guild_id).await;
        match manager.join(guild_id, channel_id).await {
            Ok(call) => {
                let mut call = call.lock().await;
                if let Err(e) = call.deafen(true).await {
                    tracing::warn!("gagal deaf di voice: {e}");
                }
                if let Err(e) = call.mute(true).await {
                    tracing::warn!("gagal mute di voice: {e}");
                }
                tracing::info!("masuk voice: {channel_id} di server {guild_id}");
            }
            Err(e) => tracing::error!("gagal masuk voice: {e}"),
        }
    }

    pub async fn get_member(&self, ctx: &Context, user_id: UserId) -> Option<Member> {
        if let Some(guild) = ctx.cache.guild(self.guild_id()) {
            if let Some(m) = guild.members.get(&user_id).cloned() {
                return Some(m);
            }
        }
        self.guild_id().member(&ctx.http, user_id).await.ok()
    }

    pub async fn resolve_names(
        &self,
        ctx: &Context,
        uids: &[u64],
    ) -> (HashMap<u64, String>, HashMap<u64, bool>) {
        let mut names: HashMap<u64, String> = HashMap::new();
        let mut bots: HashMap<u64, bool> = HashMap::new();
        let state = self.state.read().await;
        for uid in uids {
            let user_id = UserId::new(*uid);
            let member = self.get_member(ctx, user_id).await;
            if let Some(m) = member {
                bots.insert(*uid, m.user.bot);
                if !state.names.contains_key(&uid.to_string()) {
                    names.insert(*uid, m.display_name().to_string());
                }
            }
        }
        (names, bots)
    }

    pub async fn leaderboard_entries(&self, ctx: &Context) -> Vec<(String, i64)> {
        let now = now_epoch();
        let (state, active) = {
            let state = self.state.read().await;
            let active = self.active_joins.read().await;
            (state.clone(), active.clone())
        };
        let totals = leaderboard_totals(&state, &active, now);
        let uids: Vec<u64> = totals.iter().map(|(u, _)| *u).collect();
        let (names, bots) = self.resolve_names(ctx, &uids).await;
        resolve_leaderboard_entries(&totals, &names, &state.names, &bots, 10)
    }

    pub async fn render_leaderboard_file(
        &self,
        entries: &[(String, i64)],
        elapsed: i64,
    ) -> Option<std::path::PathBuf> {
        let path = self.config.leaderboard_dir.join("leaderboard.png");
        let assets = self.assets.clone();
        let entries = entries.to_vec();
        let out = path.clone();
        let done =
            tokio::task::spawn_blocking(move || make_leaderboard(&entries, elapsed, &out, &assets))
                .await;
        match done {
            Ok(Ok(())) => Some(path),
            Ok(Err(e)) => {
                tracing::error!("gagal render papan leaderboard: {e}");
                None
            }
            Err(e) => {
                tracing::error!("render leaderboard batal: {e}");
                None
            }
        }
    }

    pub async fn check_milestones(&self, ctx: &Context) {
        if self.config.milestone_channel_id == 0 {
            return;
        }
        let now = now_epoch();
        let (elapsed, due) = {
            let state = self.state.read().await;
            (state.session_elapsed(now), due_milestones(&state, now))
        };
        for ms in due {
            let mut files: Vec<CreateAttachment> = Vec::new();
            let cert_path = self.config.cert_dir.join(format!("cert-{ms}.png"));
            {
                let assets = self.assets.clone();
                let label = format!("SANTAI {} NONSTOP", milestone_label(ms));
                let names = {
                    let (state, active) = {
                        let state = self.state.read().await;
                        let active = self.active_joins.read().await;
                        (state.clone(), active.clone())
                    };
                    let uids: Vec<u64> = state.session_members.clone();
                    let mut members: HashMap<u64, (String, bool)> = HashMap::new();
                    for uid in &uids {
                        if let Some(m) = self.get_member(ctx, UserId::new(*uid)).await {
                            members.insert(*uid, (m.display_name().to_string(), m.user.bot));
                        }
                    }
                    let bot_id = ctx.cache.current_user().id.get();
                    session_names(&state, &active, now, bot_id, &members)
                };
                let date_str = indonesian_date(now);
                let rec_no = MILESTONES
                    .iter()
                    .position(|m| *m == ms)
                    .map(|i| i as i64 + 1)
                    .unwrap_or(0);
                let out = cert_path.clone();
                let rendered = tokio::task::spawn_blocking(move || {
                    make_certificate(&label, &names, &date_str, rec_no, &out, &assets)
                })
                .await;
                match rendered {
                    Ok(Ok(())) => {
                        tracing::info!("sertifikat milestone {ms} dibuat");
                        if let Ok(bytes) = std::fs::read(&cert_path) {
                            files.push(CreateAttachment::bytes(bytes, format!("cert-{ms}.png")));
                        }
                    }
                    Ok(Err(e)) => tracing::error!("gagal bikin sertifikat milestone {ms}: {e}"),
                    Err(e) => tracing::error!("render sertifikat batal: {e}"),
                }
            }
            {
                let entries = self.leaderboard_entries(ctx).await;
                if !entries.is_empty() {
                    if let Some(board_path) = self.render_leaderboard_file(&entries, elapsed).await
                    {
                        if let Ok(bytes) = std::fs::read(&board_path) {
                            files.push(CreateAttachment::bytes(bytes, "leaderboard.png"));
                        }
                    }
                }
            }
            let text = format!(
                "🎉 **Milestone Santai: {} nonstop!**\nSesi udah jalan {} tanpa putus, Palee jagain terus 💕",
                fmt_dur(ms),
                fmt_dur(elapsed)
            );
            let mut msg = CreateMessage::new().content(text);
            for f in files {
                msg = msg.add_file(f);
            }
            match self
                .milestone_channel_id()
                .send_message(&ctx.http, msg)
                .await
            {
                Ok(_) => {
                    tracing::info!("milestone {ms} detik diumumkan");
                    let mut state = self.state.write().await;
                    if !state.milestones_fired.contains(&ms) {
                        state.milestones_fired.push(ms);
                        state.milestones_fired.sort();
                    }
                    state.save(&self.config.state_path);
                }
                Err(e) => {
                    tracing::error!("gagal kirim milestone {ms}, dicoba lagi nanti: {e}");
                }
            }
        }
    }

    pub async fn keeper_tick(&self, ctx: &Context) {
        self.ensure_connected(ctx, false).await;
        self.check_milestones(ctx).await;
    }

    pub async fn ensure_roles(&self, ctx: &Context) {
        let guild_id = self.guild_id();
        let roles = match guild_id.roles(&ctx.http).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!("gagal ambil daftar role: {e}");
                return;
            }
        };
        let existing: HashMap<String, Role> = roles
            .values()
            .map(|r| (r.name.clone(), r.clone()))
            .collect();
        let mut created_any = false;
        let defs: Vec<&crate::state::Achievement> =
            ACHIEVEMENTS.iter().chain(std::iter::once(&CROWN)).collect();
        for ach in &defs {
            if let Some(role) = existing.get(ach.name) {
                self.ach_roles
                    .write()
                    .await
                    .insert(ach.key.to_string(), role.id);
                continue;
            }
            let builder = EditRole::new()
                .name(ach.name)
                .colour(Colour::new(ach.color))
                .mentionable(false);
            match guild_id.create_role(&ctx.http, builder).await {
                Ok(role) => {
                    tracing::info!("role achievement dibuat: {}", ach.name);
                    self.ach_roles
                        .write()
                        .await
                        .insert(ach.key.to_string(), role.id);
                    created_any = true;
                }
                Err(e) => tracing::error!("gagal bikin role {}: {e}", ach.name),
            }
        }
        if !created_any {
            return;
        }
        let bot_id = ctx.cache.current_user().id;
        let top = match guild_id.member(&ctx.http, bot_id).await {
            Ok(m) => m
                .roles
                .iter()
                .filter_map(|rid| roles.get(rid))
                .map(|r| r.position)
                .max()
                .unwrap_or(0),
            Err(_) => 0,
        };
        let mut pos = top.saturating_sub(1);
        let mut prestige: Vec<&crate::state::Achievement> = vec![&CROWN];
        prestige.extend(ACHIEVEMENTS.iter().rev());
        for ach in prestige {
            let role_id = match self.ach_roles.read().await.get(ach.key).copied() {
                Some(r) => r,
                None => continue,
            };
            if pos < 1 {
                break;
            }
            if let Err(e) = guild_id.edit_role_position(&ctx.http, role_id, pos).await {
                tracing::warn!("tidak bisa mengatur urutan role {}: {e}", ach.name);
            }
            pos = pos.saturating_sub(1);
        }
        tracing::info!("urutan role achievement diatur di bawah role Palee");
    }

    pub async fn award_achievement(
        &self,
        ctx: &Context,
        user_id: u64,
        ach: &'static crate::state::Achievement,
    ) {
        let role_id = match self.ach_roles.read().await.get(ach.key).copied() {
            Some(r) => r,
            None => return,
        };
        {
            let state = self.state.read().await;
            if state
                .achievements
                .get(&user_id.to_string())
                .map(|v| v.contains(&ach.key.to_string()))
                .unwrap_or(false)
            {
                return;
            }
        }
        let member = match self.get_member(ctx, UserId::new(user_id)).await {
            Some(m) if !m.user.bot => m,
            _ => return,
        };
        if !member.roles.contains(&role_id) {
            if let Err(e) = member.add_role(&ctx.http, role_id).await {
                tracing::error!("gagal pasang role {} ke {user_id}: {e}", ach.name);
                return;
            }
        }
        {
            let mut state = self.state.write().await;
            state
                .achievements
                .entry(user_id.to_string())
                .or_default()
                .push(ach.key.to_string());
            state.save(&self.config.state_path);
        }
        tracing::info!(
            "achievement {} diberikan ke {}",
            ach.name,
            member.display_name()
        );
        if self.config.milestone_channel_id != 0 {
            let text = format!(
                "🎉 {} dapet achievement **{}**!\n{}. Role-nya udah nempel di profil kamu 💕",
                member.mention(),
                ach.name,
                ach.desc
            );
            if let Err(e) = self
                .milestone_channel_id()
                .send_message(&ctx.http, CreateMessage::new().content(text))
                .await
            {
                tracing::error!("gagal umumkan achievement: {e}");
            }
        }
    }

    pub async fn update_crown(&self, ctx: &Context, now: i64) {
        let (state, active) = {
            let state = self.state.read().await;
            let active = self.active_joins.read().await;
            (state.clone(), active.clone())
        };
        let totals = leaderboard_totals(&state, &active, now);
        if totals.is_empty() || totals[0].1 <= 0 {
            return;
        }
        let top_id = totals[0].0;
        if state.crown_holder == Some(top_id) {
            return;
        }
        let role_id = match self.ach_roles.read().await.get(CROWN.key).copied() {
            Some(r) => r,
            None => return,
        };
        if let Some(holder) = state.crown_holder {
            if let Some(old) = self.get_member(ctx, UserId::new(holder)).await {
                if let Err(e) = old.remove_role(&ctx.http, role_id).await {
                    tracing::error!("gagal cabut mahkota dari {holder}: {e}");
                }
            }
        }
        let new_member = match self.get_member(ctx, UserId::new(top_id)).await {
            Some(m) if !m.user.bot => m,
            _ => return,
        };
        if let Err(e) = new_member.add_role(&ctx.http, role_id).await {
            tracing::error!("gagal pasang mahkota ke {top_id}: {e}");
            return;
        }
        {
            let mut state = self.state.write().await;
            state.crown_holder = Some(top_id);
            state.save(&self.config.state_path);
        }
        tracing::info!(
            "mahkota Raja Santai pindah ke {}",
            new_member.display_name()
        );
        if self.config.milestone_channel_id != 0 {
            let text = format!(
                "👑 **{} jadi {}!**\nPaling lama nongkrong di Santai, mahkota bisa direbut siapa aja 💕",
                new_member.mention(),
                CROWN.name
            );
            if let Err(e) = self
                .milestone_channel_id()
                .send_message(&ctx.http, CreateMessage::new().content(text))
                .await
            {
                tracing::error!("gagal umumkan mahkota: {e}");
            }
        }
    }

    pub async fn achievement_tick(&self, ctx: &Context) {
        self.ensure_roles(ctx).await;
        let now = now_epoch();
        let user_ids: HashSet<u64> = {
            let state = self.state.read().await;
            let active = self.active_joins.read().await;
            let mut ids: HashSet<u64> = state
                .voice_time
                .keys()
                .filter_map(|k| k.parse::<u64>().ok())
                .collect();
            ids.extend(active.keys().copied());
            ids
        };
        for uid in user_ids {
            let total = {
                let state = self.state.read().await;
                let active = self.active_joins.read().await;
                total_time(&state, &active, uid, now)
            };
            for ach in ACHIEVEMENTS.iter() {
                if total >= ach.seconds {
                    self.award_achievement(ctx, uid, ach).await;
                }
            }
        }
        self.update_crown(ctx, now).await;
    }

    pub async fn snapshot(&self, ctx: &Context, guild: &Guild) {
        let now = now_epoch();
        let bot_id = ctx.cache.current_user().id;
        let target = self.voice_channel_id();
        let in_voice: HashSet<u64> = guild
            .voice_states
            .values()
            .filter(|vs| vs.channel_id == Some(target) && vs.user_id != bot_id)
            .map(|vs| vs.user_id.get())
            .collect();
        {
            let mut state = self.state.write().await;
            let saved: Vec<(String, i64)> = state
                .active_joins
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            for (uid_str, start) in saved {
                if let Ok(uid) = uid_str.parse::<u64>() {
                    if !in_voice.contains(&uid) {
                        let spent = (now - start).max(0);
                        if spent > 0 {
                            let entry = state.voice_time.entry(uid_str.clone()).or_insert(0);
                            *entry += spent;
                        }
                        state.active_joins.remove(&uid_str);
                        tracing::info!("nongkrong selesai saat bot mati: {uid_str} (+{spent}s)");
                    }
                }
            }
            state.save(&self.config.state_path);
        }
        let mut active = self.active_joins.write().await;
        for uid in &in_voice {
            let member = guild
                .voice_states
                .values()
                .find(|vs| vs.user_id.get() == *uid)
                .and_then(|vs| vs.member.clone());
            let display = match member {
                Some(m) => Some(m.display_name().to_string()),
                None => self
                    .get_member(ctx, UserId::new(*uid))
                    .await
                    .map(|m| m.display_name().to_string()),
            };
            {
                let mut state = self.state.write().await;
                track_session_member(&mut state, *uid);
                if let Some(name) = display {
                    remember_name(&mut state, *uid, &name);
                }
                if let Some(saved_start) = state.active_joins.get(&uid.to_string()).copied() {
                    active.insert(*uid, saved_start);
                } else if !active.contains_key(uid) {
                    active.insert(*uid, now);
                    state.active_joins.insert(uid.to_string(), now);
                }
                state.save(&self.config.state_path);
            }
        }
        tracing::info!("snapshot Santai: {} orang lagi nongkrong", active.len());
    }
}

pub struct Handler {
    pub data: Arc<BotData>,
}

#[serenity::async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        tracing::info!("login sebagai {} ({})", ready.user.name, ready.user.id);
        let start_ms = {
            let state = self.data.state.read().await;
            state.session_start * 1000
        };
        ctx.set_activity(Some(ActivityData::watching("Santai 24/7")));
        let payload = serde_json::json!({
            "op": 3,
            "d": {
                "since": null,
                "activities": [{
                    "name": "Santai 24/7",
                    "type": 3,
                    "timestamps": { "start": start_ms }
                }],
                "status": "online",
                "afk": false
            }
        })
        .to_string();
        ctx.shard.websocket_message(Message::Text(payload));
        tracing::info!("status dipasang: Watching Santai 24/7 (dari awal sesi)");
        let start = crate::fmt::wib_datetime({
            let state = self.data.state.read().await;
            state.session_start
        });
        tracing::info!("sesi Santai dimulai {} WIB", start.format("%d %b %Y %H:%M"));
        if self.data.config.milestone_channel_id == 0 {
            tracing::info!("milestone channel belum diset (isi MILESTONE_CHANNEL_ID di .env)");
        }
        let cmds = vec![
            CreateCommand::new("timer").description("Lihat sudah berapa lama sesi Santai jalan"),
            CreateCommand::new("leaderboard")
                .description("Top 10 yang paling lama nongkrong di Santai"),
            CreateCommand::new("mytime").description("Lihat total waktu nongkrong kamu di Santai"),
            CreateCommand::new("achievements")
                .description("Lihat trofi achievement kamu di Santai"),
        ];
        match self.data.guild_id().set_commands(&ctx.http, cmds).await {
            Ok(synced) => {
                let names: Vec<String> = synced.iter().map(|c| c.name.clone()).collect();
                tracing::info!("slash command tersinkron: {names:?}");
            }
            Err(e) => tracing::error!("gagal sync slash command: {e}"),
        }
        if !self.data.loops_started.swap(true, Ordering::SeqCst) {
            let data = self.data.clone();
            let ctx_keeper = ctx.clone();
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(10));
                loop {
                    interval.tick().await;
                    data.keeper_tick(&ctx_keeper).await;
                }
            });
            let data = self.data.clone();
            let ctx_ach = ctx.clone();
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(120));
                loop {
                    interval.tick().await;
                    data.achievement_tick(&ctx_ach).await;
                }
            });
        }
    }

    async fn guild_create(&self, ctx: Context, guild: Guild, _is_new: Option<bool>) {
        if guild.id != self.data.guild_id() || guild.unavailable {
            return;
        }
        if self.data.snapshot_done.swap(true, Ordering::SeqCst) {
            return;
        }
        self.data.snapshot(&ctx, &guild).await;
        self.data.ensure_connected(&ctx, true).await;
    }

    async fn voice_state_update(&self, ctx: Context, old: Option<VoiceState>, new: VoiceState) {
        let bot_id = ctx.cache.current_user().id;
        let target = self.data.voice_channel_id();
        if new.user_id == bot_id {
            if new.channel_id.is_none() || new.channel_id != Some(target) {
                tracing::info!("bot keluar/pindah voice, balik lagi...");
                self.data.ensure_connected(&ctx, true).await;
            }
            return;
        }
        let now = now_epoch();
        let was = old.and_then(|o| o.channel_id);
        let is_now = new.channel_id;
        if was == Some(target) && is_now != Some(target) {
            {
                let mut state = self.data.state.write().await;
                let mut active = self.data.active_joins.write().await;
                accumulate(&mut state, &mut active, new.user_id.get(), now);
                state.save(&self.data.config.state_path);
            }
            let name = new
                .member
                .as_ref()
                .map(|m| m.display_name().to_string())
                .unwrap_or_else(|| new.user_id.to_string());
            tracing::info!("nongkrong selesai: {name} ({})", new.user_id);
        } else if is_now == Some(target) && was != Some(target) {
            let display = match new.member.as_ref() {
                Some(m) => Some(m.display_name().to_string()),
                None => self
                    .data
                    .get_member(&ctx, new.user_id)
                    .await
                    .map(|m| m.display_name().to_string()),
            };
            {
                let mut state = self.data.state.write().await;
                track_session_member(&mut state, new.user_id.get());
                if let Some(name) = &display {
                    remember_name(&mut state, new.user_id.get(), name);
                }
                state.active_joins.insert(new.user_id.to_string(), now);
                state.save(&self.data.config.state_path);
            }
            self.data
                .active_joins
                .write()
                .await
                .insert(new.user_id.get(), now);
            let name = display.unwrap_or_else(|| new.user_id.to_string());
            tracing::info!("nongkrong mulai: {name} ({})", new.user_id);
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let Interaction::Command(cmd) = interaction else {
            return;
        };
        match cmd.data.name.as_str() {
            "timer" => {
                let (elapsed, start) = {
                    let state = self.data.state.read().await;
                    (state.session_elapsed(now_epoch()), state.session_start)
                };
                let start_dt = crate::fmt::wib_datetime(start);
                let text = format!(
                    "🎀 **Santai udah jalan {}!**\nDimulai {} WIB. Palee jagain terus, anti reset 💕",
                    fmt_dur(elapsed),
                    start_dt.format("%d %b %Y %H:%M")
                );
                let resp = CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new().content(text),
                );
                if let Err(e) = cmd.create_response(&ctx.http, resp).await {
                    tracing::error!("gagal jawab /timer: {e}");
                }
            }
            "leaderboard" => {
                if let Err(e) = cmd.defer(&ctx.http).await {
                    tracing::error!("gagal defer /leaderboard: {e}");
                    return;
                }
                let entries = self.data.leaderboard_entries(&ctx).await;
                if entries.is_empty() {
                    let _ = cmd
                        .create_followup(
                            &ctx.http,
                            CreateInteractionResponseFollowup::new()
                                .content("Belum ada yang nongkrong di Santai, ayo mulai! 🎀"),
                        )
                        .await;
                    return;
                }
                let elapsed = {
                    let state = self.data.state.read().await;
                    state.session_elapsed(now_epoch())
                };
                match self.data.render_leaderboard_file(&entries, elapsed).await {
                    Some(path) => match std::fs::read(&path) {
                        Ok(bytes) => {
                            let follow = CreateInteractionResponseFollowup::new()
                                .content("🏆 **Leaderboard Nongkrong Santai**")
                                .add_file(CreateAttachment::bytes(bytes, "leaderboard.png"));
                            if let Err(e) = cmd.create_followup(&ctx.http, follow).await {
                                tracing::error!("gagal kirim /leaderboard: {e}");
                            }
                        }
                        Err(e) => tracing::error!("gagal baca papan leaderboard: {e}"),
                    },
                    None => {
                        let mut lines = vec!["🏆 **Leaderboard Nongkrong Santai**".to_string()];
                        let medals = ["🥇", "🥈", "🥉"];
                        for (i, (name, secs)) in entries.iter().enumerate() {
                            let badge = if i < 3 {
                                medals[i].to_string()
                            } else {
                                format!("{}.", i + 1)
                            };
                            lines.push(format!("{badge} {name}: {}", fmt_dur(*secs)));
                        }
                        let _ = cmd
                            .create_followup(
                                &ctx.http,
                                CreateInteractionResponseFollowup::new().content(lines.join("\n")),
                            )
                            .await;
                    }
                }
            }
            "mytime" => {
                let total = {
                    let state = self.data.state.read().await;
                    let active = self.data.active_joins.read().await;
                    total_time(&state, &active, cmd.user.id.get(), now_epoch())
                };
                let text = format!(
                    "💕 Kamu udah nongkrong **{}** di Santai, {}!",
                    fmt_dur(total),
                    cmd.user.mention()
                );
                let resp = CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new().content(text),
                );
                if let Err(e) = cmd.create_response(&ctx.http, resp).await {
                    tracing::error!("gagal jawab /mytime: {e}");
                }
            }
            "achievements" => {
                let uid = cmd.user.id.get();
                let (earned, total, crown_holder) = {
                    let state = self.data.state.read().await;
                    let active = self.data.active_joins.read().await;
                    (
                        state
                            .achievements
                            .get(&uid.to_string())
                            .cloned()
                            .unwrap_or_default(),
                        total_time(&state, &active, uid, now_epoch()),
                        state.crown_holder,
                    )
                };
                let mut lines = vec![format!(
                    "🏆 **Achievement {}**: total nongkrong {}",
                    cmd.user.mention(),
                    fmt_dur(total)
                )];
                if crown_holder == Some(uid) {
                    lines.push(format!("👑 **{}**: kamu #1 di Santai!", CROWN.name));
                }
                for ach in ACHIEVEMENTS.iter() {
                    if earned.contains(&ach.key.to_string()) {
                        lines.push(format!("✅ {}: {}", ach.name, ach.desc));
                    }
                }
                if let Some(nxt) = next_achievement(total) {
                    lines.push(format!(
                        "🔒 {}: {} (kurang {} lagi)",
                        nxt.name,
                        nxt.desc,
                        fmt_dur((nxt.seconds - total).max(0))
                    ));
                }
                if earned.is_empty() && next_achievement(total).is_none() {
                    lines.push("Belum ada achievement, nongkrong dulu di Santai! 🎀".to_string());
                }
                let resp = CreateInteractionResponse::Message(
                    CreateInteractionResponseMessage::new().content(lines.join("\n")),
                );
                if let Err(e) = cmd.create_response(&ctx.http, resp).await {
                    tracing::error!("gagal jawab /achievements: {e}");
                }
            }
            _ => {}
        }
    }
}
