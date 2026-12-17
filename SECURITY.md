# Kebijakan Keamanan

Terima kasih sudah membantu menjaga PaleeVoiceBot tetap aman. Bot ini
berjalan 24/7 dengan token Discord dan menyimpan data sesi member di
`state.json`, jadi laporan keamanan yang bertanggung jawab sangat kami
hargai.

## Versi yang Didukung

| Versi | Didukung |
| --- | --- |
| 1.0.x (terbaru) | Ya |
| < 1.0 | Tidak |

## Melaporkan Celah Keamanan

Jangan membuka issue publik untuk celah keamanan, karena detailnya bisa
disalahgunakan sebelum perbaikan tersedia.

Laporkan secara privat lewat fitur pelaporan kerentanan GitHub: buka tab
**Security** pada repo ini, lalu pilih **Report a vulnerability**. Jika
tombol itu belum tersedia, hubungi maintainer lewat profil GitHub-nya dan
minta kanal privat, tanpa mengirim detail eksploitasi di tempat publik.

Sertakan dalam laporan:

- Langkah reproduksi yang bisa diulang.
- Perintah, handler, atau fitur yang terdampak, misalnya parsing perintah
  slash, penulisan `state.json`, atau render gambar leaderboard dan
  sertifikat.
- Dampak yang mungkin terjadi dan versi bot yang diuji.

Jangan sertakan token Discord asli, isi `.env`, atau `state.json` produksi
dalam laporan. Gunakan token bot uji dan data buatan sendiri.

## Jika Token Bocor

Token bot yang pernah ter-commit, terunggah, atau terlihat pihak lain harus
dianggap bocor:

1. Buka Discord Developer Portal, pilih aplikasi bot, lalu reset token di
   tab **Bot**.
2. Perbarui `DISCORD_TOKEN` di `.env` pada server dan restart service.
3. Periksa riwayat commit dan log untuk memastikan token lama tidak lagi
   dipakai di mana pun. Menghapus commit saja tidak cukup; rotasi token
   adalah langkah yang wajib.

## Ruang Lingkup

- Penanganan perintah slash dan event Discord.
- Pembacaan konfigurasi dari `.env` dan penulisan atomik `state.json`
  beserta salinannya.
- Render gambar leaderboard dan sertifikat dari data sesi.

Di luar ruang lingkup: serangan yang membutuhkan akses fisik atau akses
SSH ke server, serta laporan dari pemindai otomatis tanpa bukti dampak
nyata.

## Catatan Data

`state.json` berisi total waktu nongkrong, achievement, dan nama terakhir
tiap member. File ini, salinannya (`state.json.bak`, `state.json.tmp`), dan
`.env` tidak boleh di-commit; ketiganya sudah diblokir oleh `.gitignore`.
Jangan membagikan isi file tersebut ke pihak lain.

## Waktu Tanggap

Kami berusaha menanggapi laporan dalam 7 hari. Perbaikan dirilis setelah
diverifikasi, dan pelapor akan diberi tahu sebelum pengumuman publik
dilakukan.
