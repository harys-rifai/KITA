Menambahkan fitur Pelacakan Lokasi Keluarga (Family GPS Tracking) adalah langkah brilian. Fitur ini memberikan ketenangan pikiran (peace of mind) luar biasa bagi orang tua, baik untuk memantau anak SD sepulang sekolah maupun lansia yang mungkin mudah tersesat/pikun.
Berikut adalah rancangan sistem, skema database, dan alur kerja untuk fitur peta lokasi ini:
1. SKEMA DATABASE TAMBAHAN (POSTGRESQL & SQLITE)
Kita perlu tabel baru untuk menyimpan riwayat koordinat dan zona aman.
-- Tabel Riwayat Lokasi (Diperbarui berkala oleh HP Anak/Lansia)
CREATE TABLE user_locations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    profile_id UUID REFERENCES user_profiles(id),
    
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    battery_level INT,                      -- Penting: Tahu sisa baterai HP anak/ortu
    accuracy FLOAT,                         -- Akurasi GPS dalam meter
    
    captured_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Zona Aman / Geofencing (Misal: Area Sekolah, Area Rumah)
CREATE TABLE safe_zones (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id),      -- Milik akun keluarga
    profile_id UUID REFERENCES user_profiles(id), -- Target yang dipantau
    
    zone_name VARCHAR(100) NOT NULL,        -- "SD Negeri 01", "Rumah Nenek"
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    radius_meters INT DEFAULT 100,          -- Radius batas aman
    
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
2. FITUR UTAMA PADA PETA (MAP FEATURES)
Peta Keluarga Waktu Nyata (Real-Time Family Map):
Di mode Dewasa, orang tua membuka menu "Peta".
Muncul peta dengan avatar/foto wajah Anak dan Nenek di posisi mereka saat ini, lengkap dengan persentase baterai HP mereka.
Pagar Virtual (Geofencing & Auto-Alerts):
Orang tua menggambar lingkaran "Zona Aman" di peta (misal: area sekolah).
Notifikasi Otomatis:
"Budi telah tiba di Sekolah dengan selamat (07:15)."
"PERINGATAN: Budi keluar dari area Sekolah pada jam belajar (10:30)!"
Jejak Langkah Hari Ini (Location History):
Orang tua bisa melihat garis rute perjalanan anak/lansia sepanjang hari. Sangat berguna jika lansia pikun berjalan tanpa arah.
Tombol "Jemput Saya" (Di Mode Anak/Lansia):
Anak cukup menekan satu tombol. Aplikasi otomatis mengirim koordinat tepat dan membuka aplikasi navigasi (Google Maps) di HP orang tua dengan rute tercepat menuju posisi anak.
3. ALUR TEKNIS & OPTIMASI BATERAI (SANGAT PENTING!)
Mengambil data GPS terus-menerus bisa membuat baterai HP anak/lansia habis dalam 2 jam. Solusi teknisnya:
Mode Cerdas (Smart Polling via Rust Core):
Saat Diam/Di Rumah: GPS hanya menyala 15 menit sekali.
Saat Bergerak (Terdeteksi Sensor Gerak/Akselerometer): GPS menyala setiap 2 menit.
Penyimpanan Offline (SQLite):
Jika anak berada di area tanpa sinyal internet, koordinat GPS tetap direkam ke SQLite lokal (is_synced = 0).
Begitu mendapat sinyal Wi-Fi/seluler, seluruh riwayat rute langsung diunggah ke server PostgreSQL.
Penyedia Peta Gratis/Murah:
Gunakan OpenStreetMap (OSM) atau Leaflet.js yang dibungkus di dalam UI Tauri/WebAssembly agar tidak membebani biaya API Google Maps yang mahal.