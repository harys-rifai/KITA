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
## Version Log
- App v1.0.0 / Backend v1.0.0 (2026-12-24): initial KITA admin UI, reports, version tracking tables.
