Berikut adalah alur sistem (System Flow) lengkap dari awal aplikasi dibuka, membedakan penanganan untuk Pengguna Baru (Register/Onboarding) dan Pengguna Lama (Login/Sync), hingga proses pencatatan transaksi harian.
1. ALUR PENGGUNA BARU (NEW USER FLOW)
Tujuan: Mengenalkan aplikasi, membuat akun, dan mengatur profil usia/minat.
Buka Aplikasi (Pertama Kali):
Aplikasi mendeteksi tidak ada token/sesi tersimpan di SQLite lokal.
Menampilkan layar selamat datang (Splash Screen) dan pilihan Daftar (Register) atau Masuk (Login).
Registrasi Akun:
Pengguna memasukkan Email, Nomor WhatsApp, dan Password.
Klien mengirim data ke Server Backend (Rust).
Server menyimpan data ke PostgreSQL (db_assistant) dengan password yang sudah di-hash (Bcrypt/Argon2).
Server mengembalikan user_id dan access_token.
Onboarding & Pemilihan Profil (UX Krusial):
Aplikasi menampilkan pertanyaan: "Siapa yang akan menggunakan aplikasi ini?"
👦 Anak SD (Tampilan warna-warni, asisten belajar, kunci fitur keuangan).
💼 Dewasa (Tampilan dasbor lengkap, pencatat keuangan, kamera struk).
👵 Lansia (Tampilan tombol raksasa, asisten suara, pengingat obat).
Pilihan ini disimpan di SQLite lokal dan dikirim ke server.
Inisialisasi Database Lokal:
Klien membuat file database SQLite terenkripsi khusus untuk user_id tersebut.
Pengguna langsung masuk ke Dashboard sesuai mode yang dipilih.
2. ALUR PENGGUNA LAMA (EXISTING USER FLOW)
Tujuan: Masuk kembali dengan cepat dan menyelaraskan data lama ke perangkat baru.
Buka Aplikasi (Sudah Login):
Klien membaca token di SQLite. Jika valid, langsung masuk Dashboard (0 detik waktu tunggu).
Login di Perangkat Baru (Ganti HP):
Pengguna memasukkan Email & Password.
Server memvalidasi, mengembalikan token, dan memicu proses Initial Sync (Tarik Data).
Server mengambil semua riwayat transaksi milik user_id dari PostgreSQL.
Data dikirim ke klien dan disimpan ke SQLite lokal dengan status is_synced = 1.
Aplikasi siap digunakan offline dengan data historis lengkap.
3. ALUR KERJA HARIAN: CAPTURE STRUK & AUTO-SYNC
Alur saat pengguna dewasa mencatat pengeluaran/pemasukan.
[Kamera HP] 
     │
     ▼ (Foto Struk)
[OCR Lokal / AI] ──► Ekstrak: Nominal, Tanggal, Toko
     │
     ▼
[Layar Konfirmasi] ──► Pengguna Pilih Kategori: [Pengeluaran / Tagihan / Pemasukan]
     │
     ▼
[Simpan ke SQLite] ──► Status: is_synced = 0 (Data langsung tampil di layar)
     │
     ├─► Cek Internet: [OFFLINE] ──► Selesai (Tunggu sinyal)
     │
     └─► Cek Internet: [ONLINE]
              │
              ▼
     [Kirim ke Server API] ──► Masuk Redis Queue ──► Insert ke PostgreSQL
              │
              ▼ (Respon Sukses)
     [Update SQLite] ───► Ubah status: is_synced = 1
4. ALUR PERGANTIAN MODE (MULTI-PROFILE / KELUARGA)
Jika satu ponsel digunakan bergantian (misal: Ibu meminjamkan HP ke Anak untuk belajar).
Ibu menekan tombol "Ganti Profil" di pojok layar.
Memasukkan PIN/Sandi keamanan (agar anak tidak bisa masuk ke mode dewasa/keuangan).
Memilih profil "Anak SD".
Aplikasi menyembunyikan menu keuangan, memuat tema kartun, dan mengaktifkan Tutor AI Suara.