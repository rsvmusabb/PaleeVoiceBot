# PaleeVoiceBot

Bot Discord penjaga voice channel Santai 24/7 di server Hantam Tugas, ditulis full Rust. Bot ini nongkrong terus di voice, menghitung waktu nongkrong tiap member, dan merayakan rekor sesi dengan sertifikat bergambar.

* Timer sesi yang tidak pernah reset, dijangkar ke awal sesi asli 18 November 2026.
* Leaderboard bergambar top 10 paling lama nongkrong.
* Command /timer, /leaderboard, /mytime, dan /achievements.
* Milestone otomatis tiap 1 jam, 6 jam, 12 jam, 24 jam, 48 jam, 72 jam, 1 minggu, 2 minggu, dan 30 hari, lengkap dengan sertifikat rekor dan papan leaderboard terbaru.
* Role achievement otomatis: Pendatang Santai, Penikmat Santai, Rajin Nongkrong, Penjaga Malam, Legenda Santai, plus mahkota Raja Santai buat peringkat 1 yang bisa pindah tangan.
* Auto balik ke voice Santai kalau ke disconnect atau dipindah, dalam hitungan detik.

## Tampilan

![Leaderboard Santai](docs/leaderboard.png)

![Sertifikat rekor](docs/certificate.png)

Dua gambar di atas hasil render asli bot dari data sesi yang sedang jalan.

## Cara kerja singkat

Bot menyimpan semua data di state.json: awal sesi, milestone yang sudah diumumkan, total waktu tiap member, achievement, pemegang mahkota, peserta sesi, jam masuk yang sedang jalan, dan nama terakhir tiap member. File ini ditulis atomik (tulis ke file tmp, lalu pindah) dan selalu disalin ke state.json.bak. Kalau state.json rusak, bot pulih dari backup, bukan mulai dari nol.

Yang paling penting: session_start tidak pernah berubah. Timer dihitung dari 18 November 2026 23:48 WIB dan jalan terus tanpa batas.

## Konfigurasi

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

## Build

Butuh Rust 1.85 atau lebih baru. Versi yang dipakai di sini: 1.99.1.

```
cargo build --release
```

Binary jadi di target/release/palee_voice_bot.

## Menjalankan

```
./target/release/palee_voice_bot
```

Bot membaca .env dari folder yang sama dengan binary, atau dari folder kerja saat ini. Variabel ENV_PATH bisa dipakai untuk menunjuk file .env lain. State disimpan di state.json di folder yang sama dengan .env.

Untuk log yang lebih detail:

```
RUST_LOG=debug ./target/release/palee_voice_bot
```

## Deploy di VPS (systemd)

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

## Perintah slash

* /timer: sudah berapa lama sesi Santai jalan.
* /leaderboard: top 10 paling lama nongkrong, sebagai gambar.
* /mytime: total waktu nongkrong kamu.
* /achievements: trofi kamu dan progres ke achievement berikutnya.

## Stack

Serenity buat gateway dan API Discord, Songbird buat voice, Tokio buat async runtime, Serde buat state JSON, dan crate image plus ab_glyph buat render gambar leaderboard dan sertifikat.

## Lisensi

MIT. Lihat file LICENSE.
