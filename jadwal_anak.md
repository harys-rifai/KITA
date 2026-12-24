Menambahkan Jadwal Sekolah & Aktivitas Harian Anak dengan kemampuan Scan Gambar (OCR/AI) atau Tulis Manual adalah fitur yang sangat meringankan beban orang tua sekaligus melatih kedisiplinan anak.
Berikut adalah rancangan sistem, skema database, dan alur kerja untuk fitur ini:
1. SKEMA DATABASE TAMBAHAN (CHILD_SCHEDULES)
Tabel ini menyimpan jadwal pelajaran, PR, maupun aktivitas harian (les, mengaji, tidur siang).
CREATE TABLE child_schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    profile_id UUID REFERENCES user_profiles(id), -- Profil Anak
    
    day_of_week VARCHAR(20) NOT NULL,             -- 'MONDAY', 'TUESDAY', dll.
    start_time TIME NOT NULL,                     -- 07:00
    end_time TIME NOT NULL,                       -- 08:30
    
    activity_name VARCHAR(255) NOT NULL,          -- "Matematika", "Les Renang", "Tidur"
    activity_type VARCHAR(50) NOT NULL,           -- 'school' (pelajaran), 'task' (PR), 'routine' (harian)
    
    notes TEXT,                                   -- Misal: "Bawa buku cetak hal. 40"
    is_completed BOOLEAN DEFAULT FALSE,           -- Status ceklis harian
    
    source_image_url TEXT,                        -- Foto kertas jadwal (jika hasil scan)
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
2. ALUR INPUT: SCAN GAMBAR VS. TULIS MANUAL
A. MODE SCAN GAMBAR (SANGAT CEPAT UNTUK ORANG TUA)
Orang tua memotret kertas jadwal pelajaran dari sekolah atau tulisan tangan di buku agenda anak.
AI Parser (di Server/Lokal) membaca tabel/tulisan tersebut.
Contoh hasil bacaan AI: "Senin: 07.00 Upacara, 08.00 B. Indonesia, 10.00 Istirahat".
Aplikasi menampilkan layar konfirmasi dengan data yang sudah tersusun rapi. Orang tua tinggal klik "Simpan Semua".
B. MODE TULIS MANUAL
Orang tua atau anak bisa menambahkan aktivitas satu per satu lewat formulir sederhana: Pilih Hari -> Jam -> Nama Kegiatan -> Pilih Ikon Lucu (misal: ikon buku, ikon bola, ikon kasur).
3. PENGALAMAN PENGGUNA (UX) DI MODE ANAK SD
Anak-anak tidak suka melihat daftar teks yang membosankan. Tampilan di mode anak akan berbentuk "Papan Misi Hari Ini" (Today's Quest Board):
+-------------------------------------------------------------------+
|  📅 SENIN, 24 DESEMBER  |  ⭐ POIN: 450                           |
+-------------------------------------------------------------------+
|                                                                   |
|  [07:00 - 08:30]  📚 Bahasa Indonesia                             |
|                   Status: SELESAI ✅ (+50 Poin!)                  |
|                                                                   |
|  [09:00 - 10:00]  📐 Matematika (SEKARANG) ⏳                     |
|                   "Ayo siapkan buku PR halaman 12!"               |
|                                                                   |
|  [14:00 - 15:00]  🏊 Les Renang                                   |
|                   "Jangan lupa bawa baju ganti ya!"               |
|                                                                   |
|             [ 🎙️ TEKAN UNTUK TANYA ASISTEN AI ]                   |
+-------------------------------------------------------------------+
4. SISTEM PENGINGAT & MOTIVASI (GAMIFIED REMINDER)
Alarm Suara Maskot AI:
15 menit sebelum pergantian jadwal, HP anak akan berbunyi dengan suara ramah:
"Halo Budi! 15 menit lagi waktunya Les Renang. Yuk, masukkan baju renang ke dalam tas!"
Ceklis & Hadiah Poin:
Setiap anak menekan tombol "Selesai" pada aktivitasnya, muncul animasi kembang api di layar dan mereka mendapat +50 Poin Bintang.
Laporan Sore untuk Orang Tua:
Pukul 18:00, orang tua menerima ringkasan: "Budi hebat! Hari ini menyelesaikan 5 dari 6 aktivitas. Aktivitas yang terlewat: Merapikan tempat tidur."