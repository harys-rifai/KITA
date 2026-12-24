Berikut adalah System Plan dan Skema Database lengkap untuk sistem pencatatan keuangan berbasis AI/OCR dengan kemampuan offline-first (SQLite lokal) dan sinkronisasi otomatis ke server (PostgreSQL + Redis).
1. ARSITEKTUR SISTEM (SYSTEM ARCHITECTURE)
Klien (Android / WebAssembly via Rust/Tauri):
Kamera & OCR: Mengambil foto struk/tagihan (bill/receipt), mengekstrak teks, dan meminta pengguna memilih kategori tabel tujuan (Pemasukan, Pengeluaran, Tagihan, Piutang).
SQLite Lokal: Menyimpan data transaksi dan status sinkronisasi (is_synced = 0).
Sync Worker: Mendeteksi koneksi internet. Jika online, data yang belum tersinkronisasi dikirim ke server secara background.
Server Backend (Rust API - Actix-Web / Axum):
Redis (Local): Digunakan sebagai Message Queue / Job Queue (misal: antrean pemrosesan gambar/OCR tingkat lanjut atau antrean sinkronisasi massal) serta caching sesi pengguna.
PostgreSQL (db_assistant @ Port 5006): Basis data utama penyimpanan permanen.
2. KONFIGURASI KONEKSI DATABASE SERVER
DATABASE_URL=postgres://postgres:Password09!@localhost:5006/db_assistant
REDIS_URL=redis://127.0.0.1:6379
3. SKEMA DATABASE (POSTGRESQL & SQLITE)
Struktur tabel ini diterapkan identik di PostgreSQL (Server) dan SQLite (Klien), dengan tambahan kolom sinkronisasi di SQLite.
A. TABEL TRANSAKSI UTAMA (TRANSACTIONS)
Menyimpan data hasil capture kamera berdasarkan pilihan pengguna.
CREATE TABLE transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    
    -- Pilihan kategori saat upload: 'bill' (tagihan), 'receipt' (kuitansi), 'expense' (pengeluaran), 'income' (pemasukan)
    transaction_type VARCHAR(50) NOT NULL, 
    
    category VARCHAR(100),                 -- Contoh: Makanan, Listrik, Gaji, Sewa
    amount DECIMAL(15, 2) NOT NULL,        -- Nominal uang
    transaction_date TIMESTAMP NOT NULL,
    
    merchant_name VARCHAR(255),            -- Nama toko / pihak terkait hasil OCR
    description TEXT,                      -- Catatan tambahan
    
    image_url TEXT,                        -- Path/URL foto struk
    raw_ocr_text TEXT,                     -- Hasil mentah bacaan kamera/OCR
    
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Indeks untuk mempercepat pencarian laporan bulanan
CREATE INDEX idx_user_date ON transactions(user_id, transaction_date);
B. TAMBAHAN KOLOM KHUSUS SQLITE (KLIEN)
Di aplikasi klien, tabel transactions memiliki kolom tambahan untuk mengelola status offline:
-- Hanya ada di SQLite Klien
ALTER TABLE transactions ADD COLUMN is_synced INTEGER DEFAULT 0; -- 0 = Belum, 1 = Sudah
ALTER TABLE transactions ADD COLUMN local_id INTEGER PRIMARY KEY AUTOINCREMENT;
4. ALUR KERJA OFFLINE-FIRST & AUTO-SYNC
Mode Offline (Pengguna di Jalan / Tanpa Sinyal):
Pengguna memotret struk belanja.
Aplikasi mengekstrak teks, pengguna memilih tipe: Pengeluaran (Expense).
Data tersimpan di SQLite lokal dengan status is_synced = 0.
UI langsung menampilkan data (pengalaman pengguna instan tanpa loading).
Deteksi Internet & Sinkronisasi Otomatis:
Background worker di Rust mendeteksi koneksi internet aktif.
Mengambil semua baris di SQLite dengan WHERE is_synced = 0.
Mengirim data via batch payload (JSON) ke API Server.
Proses di Server:
Server menerima data, memasukkannya ke Redis Queue (jika beban tinggi) atau langsung insert ke PostgreSQL (db_assistant).
Server mengembalikan daftar ID yang berhasil disimpan.
Klien memperbarui SQLite lokal: UPDATE transactions SET is_synced = 1 WHERE local_id IN (...).