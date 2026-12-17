<p align="center">
  <img src="assets/logo.png?v=2" alt="Logo PaleeVoiceBot" width="180">
</p>

<h1 align="center">PaleeVoiceBot</h1>

<p align="center">
  <a href="https://github.com/rsvmusabb/PaleeVoiceBot/actions/workflows/ci.yml"><img src="https://github.com/rsvmusabb/PaleeVoiceBot/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/rust-2021-orange" alt="Rust 2021">
  <img src="https://img.shields.io/github/v/release/rsvmusabb/PaleeVoiceBot" alt="Release">
  <img src="https://img.shields.io/badge/PRs-welcome-brightgreen" alt="PRs welcome">
  <img src="https://img.shields.io/github/last-commit/rsvmusabb/PaleeVoiceBot" alt="Last commit">
  <img src="https://img.shields.io/github/repo-size/rsvmusabb/PaleeVoiceBot" alt="Repo size">
  <img src="https://img.shields.io/github/license/rsvmusabb/PaleeVoiceBot" alt="Lisensi MIT">
</p>

<p align="center"><i>Voice keeper 24/7 · Timer sesi tanpa reset · Leaderboard bergambar · Sertifikat rekor · Role achievement · Mahkota Raja Santai</i></p>

<p align="center"><img src="https://skillicons.dev/icons?i=rust,github,md" alt="Tech"></p>

<p align="center"><b>Penjaga voice channel Santai 24/7 di server Hantam Tugas, ditulis full Rust.</b><br>Bot ini nongkrong terus di voice, menghitung waktu nongkrong tiap member, dan merayakan rekor sesi dengan sertifikat bergambar.</p>

## ✨ Yang bisa dilakukan bot ini

* ⏱️ Timer sesi yang tidak pernah reset, dijangkar ke awal sesi asli 18 November 2026.
* 📊 Leaderboard bergambar top 10 paling lama nongkrong.
* 💬 Command /timer, /leaderboard, /mytime, dan /achievements.
* 🏆 Milestone otomatis tiap 1 jam, 6 jam, 12 jam, 24 jam, 48 jam, 72 jam, 1 minggu, 2 minggu, dan 30 hari, lengkap dengan sertifikat rekor dan papan leaderboard terbaru.
* 🎖️ Role achievement otomatis: Pendatang Santai, Penikmat Santai, Rajin Nongkrong, Penjaga Malam, Legenda Santai.
* 👑 Mahkota Raja Santai buat peringkat 1 yang bisa pindah tangan.
* 🔁 Auto balik ke voice Santai kalau ke disconnect atau dipindah, dalam hitungan detik.

## 🖼️ Tampilan

![Leaderboard Santai](docs/leaderboard.png)

![Sertifikat rekor](docs/certificate.png)

Dua gambar di atas hasil render asli bot dari data sesi yang sedang jalan.

## 🔄 Cara kerja singkat

1. 🎧 Bot masuk voice Santai dan diam di sana terus.
2. ⏱️ Tiap member yang masuk dicatat jam masuknya.
3. 💾 Waktu nongkrong dihitung terus dan disimpan atomik ke state.json, lengkap dengan salinan state.json.bak.
4. 🏆 Milestone dan achievement dirayakan otomatis ke milestone channel.

Bot menyimpan semua data di state.json: awal sesi, milestone yang sudah diumumkan, total waktu tiap member, achievement, pemegang mahkota, peserta sesi, jam masuk yang sedang jalan, dan nama terakhir tiap member. File ini ditulis atomik (tulis ke file tmp, lalu pindah) dan selalu disalin ke state.json.bak. Kalau state.json rusak, bot pulih dari backup, bukan mulai dari nol.

Yang paling penting: session_start tidak pernah berubah. Timer dihitung dari 18 November 2026 23:48 WIB dan jalan terus tanpa batas.

## ⌨️ Perintah slash

| Perintah | Buat apa |
| --- | --- |
| /timer | Sudah berapa lama sesi Santai jalan |
| /leaderboard | Top 10 paling lama nongkrong, sebagai gambar |
| /mytime | Total waktu nongkrong kamu |
| /achievements | Trofi kamu dan progres ke achievement berikutnya |

## ⚙️ Konfigurasi

Salin .env.example jadi .env, lalu isi nilainya:

```
DISCORD_TOKEN=
GUILD_ID=
VOICE_CHANNEL_ID=
MILESTONE_CHANNEL_ID=
```

Penjelasan singkat:

* DISCORD_TOKEN: token bot dari Discord Developer Portal. Jangan pernah dibagikan atau di commit.
* GUILD_ID: ID server Hantam Tugas.
* VOICE_CHANNEL_ID: ID voice channel Santai.
* MILESTONE_CHANNEL_ID: ID text channel tempat pengumuman milestone dan achievement dikirim.

Cara ambil ID: aktifkan Developer Mode di Discord, klik kanan server atau channel, lalu Copy ID.

## 🔨 Build

Butuh Rust 1.85 atau lebih baru. Versi yang dipakai di sini: 1.99.1.

```
cargo build --release
```

Binary jadi di target/release/palee_voice_bot.

## ▶️ Menjalankan

```
./target/release/palee_voice_bot
```

Bot membaca .env dari folder yang sama dengan binary, atau dari folder kerja saat ini. Variabel ENV_PATH bisa dipakai untuk menunjuk file .env lain. State disimpan di state.json di folder yang sama dengan .env.

Untuk log yang lebih detail:

```
RUST_LOG=debug ./target/release/palee_voice_bot
```

## 🚀 Deploy di VPS (systemd)

File unit sudah disiapkan di deploy/paleevoicebot.service. Sesuaikan User, WorkingDirectory, dan path binary dengan VPS kamu, lalu:

```
sudo cp deploy/paleevoicebot.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now paleevoicebot
```

Cek status dan log:

```
sudo systemctl status paleevoicebot
sudo journalctl -u paleevoicebot -f
```

Catatan penting sebelum ganti bot lama: matikan dulu service bot Python yang lama, lalu salin state.json dan .env yang lama ke folder kerja binary Rust. Timer dan leaderboard lanjut tanpa reset karena state.json yang sama dipakai lagi.

Role bot di server harus di atas role achievement supaya bot bisa memasang dan mencopot role (Server Settings, Roles, lalu drag role Palee ke paling atas).

## 🧱 Stack

Serenity buat gateway dan API Discord, Songbird buat voice, Tokio buat async runtime, Serde buat state JSON, dan crate image plus ab_glyph buat render gambar leaderboard dan sertifikat.

## 🔒 Keamanan

Token Discord dan `state.json` tidak boleh di-commit atau dibagikan; keduanya sudah diblokir oleh `.gitignore`, dan `.env.example` adalah satu-satunya file env yang aman masuk repo. Kalau token pernah terlihat pihak lain, segera reset token di Discord Developer Portal lalu restart bot dengan token baru.

Menemukan celah keamanan? Laporkan secara privat, jangan lewat issue publik. Jalur dan ruang lingkupnya ada di [SECURITY.md](SECURITY.md).

## 📄 Lisensi

MIT. Lihat file LICENSE.

<p align="center">Dibuat untuk server Hantam Tugas.</p>
