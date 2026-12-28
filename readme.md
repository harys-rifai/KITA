Untuk menggabungkan ketiga segmen pengguna (Anak SD, Dewasa, Lansia) ke dalam satu aplikasi dengan User Experience (UX) yang optimal, kita tidak bisa langsung membangun semuanya sekaligus. Kita harus menggunakan pendekatan Modular Monolith di mana satu inti aplikasi (Core Engine) melayani tampilan antarmuka yang berubah total sesuai profil usia.
1. ARSITEKTUR SISTEM (SYSTEM ARCHITECTURE)
Arsitektur ini memisahkan logika berat di Rust dan tampilan adaptif di sisi depan:
Lapisan Inti (Rust Core / rustlib):
Profile & State Manager: Mengatur mode aktif (Anak/Dewasa/Lansia) dan memuat batasan fitur.
AI Orchestrator: Menghubungkan input pengguna ke model bahasa lokal (seperti Sahabat-AI). Di sini, system prompt diubah otomatis:
Anak: "Jawab layaknya guru TK yang sabar, gunakan analogi sederhana."
Lansia: "Jawab singkat, huruf besar, fokus pada kesehatan/jadwal."
Local Database (SQLite via Rust): Menyimpan data pengeluaran, jadwal obat, dan riwayat belajar secara lokal (privasi terjaga).
Audio/Voice Engine: Menerjemahkan input suara (Speech-to-Text) dan membacakan jawaban (Text-to-Speech) khusus untuk anak dan lansia.
Lapisan Jembatan (Bridge Layer):
Wasm-bindgen: Menghubungkan Rust Core ke aplikasi Web (WebAssembly).
Tauri v2 / JNI: Menghubungkan Rust Core ke aplikasi Android.
Lapisan Antarmuka (UI/UX Adaptif):
Dibangun menggunakan Dioxus (UI berbasis Rust) atau Web UI (HTML/CSS/JS via Tauri).
UI Anak: Penuh warna, maskot animasi, tombol mikrofon raksasa, minim teks.
UI Dewasa: Dasbor bersih, grafik keuangan, daftar tugas (to-do list), input ketik.
UI Lansia: Kontras tinggi, ukuran teks sangat besar, 1-2 tombol utama saja ("Bicara" & "Darurat").
2. RENCANA PEMBUATAN BERTAHAP (PHASED DEVELOPMENT PLAN)
Karena kurva belajar Rust cukup menantang, kita membagi pengembangan menjadi 4 fase agar cepat mendapat umpan balik pengguna (feedback loop):
FASE 1: FONDASI & MVP WEBASSEMBLY (BULAN 1–2)
Fokus: Membangun Rust Core dan merilis versi Web (Wasm) agar bisa langsung diuji coba lewat browser ponsel/laptop tanpa instalasi.
Fitur:
Layar pemilihan profil awal (Anak/Dewasa/Lansia).
Integrasi AI dasar (Tanya-jawab teks & suara sederhana).
UX Goal: Memastikan perpindahan profil mengubah tampilan secara instan.
FASE 2: MODE LANSIA & ANAK — PRIORITAS SUARA (BULAN 3–4)
Fokus: Menyempurnakan aksesibilitas (UX terpenting untuk dua segmen ini).
Fitur:
Lansia: Pengingat minum obat (alarm lokal) & asisten suara satu sentuhan.
Anak: Tutor AI ramah yang bisa membacakan rangkuman pelajaran lewat suara.
UX Goal: Uji coba ke anak SD dan lansia. Apakah mereka bisa memakai aplikasi tanpa bantuan orang dewasa?
FASE 3: MODE DEWASA & INTEGRASI ANDROID (BULAN 5–6)
Fokus: Membungkus aplikasi menjadi APK Android menggunakan Tauri v2.
Fitur:
Pencatat keuangan pribadi dan to-do list (penyimpanan SQLite lokal).
Notifikasi sistem Android untuk jadwal obat dan tugas.
UX Goal: Sinkronisasi data lancar dan aplikasi berjalan sangat hemat baterai.
FASE 4: OPTIMASI & MONETISASI SAAS (BULAN 7+)
Fokus: Skalabilitas dan model bisnis langganan bulanan.
Fitur:
Mode "Keluarga" (Orang tua bisa memantau progres belajar anak dan jadwal obat kakek/nenek dari satu akun dewasa).
Paket langganan bulanan terjangkau untuk akses kuota AI tanpa batas.
## Implementasi Saat Ini (2026-12-29)

Backend Rust (Axum + PostgreSQL) melayani **tiga antarmuka** dalam satu proses:

| Port | Isi |
|---|---|
| `:8080` | Admin dashboard (`/`) + mobile-style app (`/app`) + semua API |
| `:8070` | Web client user (`web/index.html`) — layout desktop, semua fitur |

### Fitur yang sudah jalan

- **Autentikasi**: login/register dengan email **atau username**, bcrypt; lupa password (verifikasi HP), ganti password, reset oleh admin; session persist saat refresh
- **Multi-bahasa**: ID/EN di ketiga UI (`localStorage: kita_lang`)
- **Profil keluarga betingkat**: `users` (akun login) → `user_profiles` (anggota: adult/child/senior + PIN opsional + `settings.rules`). Orang tua mengelola semua dari halaman picker / tab Keluarga
- **Mode anak**: quest board (tugas + jadwal), poin, Pohon Kebaikan, **Dompet uang saku** (mutasi `transactions.profile_id`)
- **Mode lansia**: tombol obat raksasa + undo 5 detik, reminder, SOS FAB
- **Mode dewasa**: dashboard keuangan, transaksi (dengan atribusi per profil), scan struk OCR, cek penipuan, kuota freemium, ekspor CSV
- **Manajemen keluarga oleh orang tua**: buat tugas/jadwal/obat/reminder untuk profil mana pun; atur rules per mode (tab & SOS)
- **Financial planning** (`plan_finance.md`): `finance_plans` = anggaran per profil+kategori+bulan; `GET /api/finance/summary` (realisasi vs plan), `GET /api/finance/family` (akumulasi ke akun induk); UI rencana-vs-realisasi + rollup keluarga di web client
- **Family management** (`plan_keluarga.md`): hierarki `users`→member `users`→`user_profiles` **multi-generasi** (kakek/nenek→ortua→anak→cucu via `parent_user_id` rekursif + `depth`); biodata lengkap, link profile↔user via `/api/family/link`; **Pohon Keluarga** + pemilih parent saat tambah anggota; **Kegiatan Keluarga** `family_events` (makan/perjalanan/kesehatan/pendidikan/ibadah/belanja — tanggal, biaya, peserta, status); `GET /api/family/overview` = ringkasan agregat (anggota, saldo bulan ini, obat hari ini, tugas pending, event mendatang)
- **Offline-first client**: antrian `localStorage` → `POST /api/sync/push` (idempotent via `client_id`), auto-sync 60 dtk
- **Admin CRUD**: 20 tabel (`/api/crud/*`) dengan typed form (date/time/datetime picker, number, datalist, boolean), auto-refresh + interval 30 dtk
- **Alerts engine**: obat terlambat, stok menipis, geofence anak, sync gagal → `/api/alerts` + notification bell

### Database 

PostgreSQL `db_assitant`, schema `master` (users, profiles, config, versions) + `user_data` (transaksi, obat, jadwal, lokasi, plans, family_events). Migrasi: `scripts/migration_v2..v9.sql`, seed: `seed_v2.sql`, `seed_v4.sql` (data uji keluarga user 41).

### Menjalankan

Backend membutuhkan Rust dan Cargo (`rustup`); di Windows, jalankan dari Git Bash dan buka ulang terminal setelah menginstal Rust.

```bash
sh run.sh   # DATABASE_URL default postgres://postgres:***@localhost:5006/db_assitant
```

## Version Log
- App v1.0.0 / Backend v1.0.0 (2026-12-24): initial KITA admin UI, reports, version tracking tables.
- Web client + i18n + family management + finance plans (2026-12-29): port 8070, profile rules, finance_plans, /api/finance/* endpoints.
- Family management system (2026-12-29): `family_events` + `/api/family/overview`, link profile↔user, biodata users, seed_v4 data uji.
