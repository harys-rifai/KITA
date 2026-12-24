1. PENANGANAN KONFLIK DATA & SINKRONISASI (CONFLICT RESOLUTION)
Saat aplikasi berjalan offline, bagaimana jika pengguna mengedit data yang sama di dua perangkat berbeda, atau mengedit data lama sebelum tersinkron?
Solusi: Tambahkan kolom version (integer) dan last_modified_at (timestamp) di tabel transactions.
Strategi: Gunakan aturan Last-Write-Wins (data dengan timestamp terbaru yang menang) atau simpan riwayat perubahan (audit log) agar tidak ada data pengeluaran/pemasukan yang hilang.
2. MESIN OCR & AI PARSER (EKSTRAKSI STRUK)
Kamera hanya menghasilkan gambar. Anda membutuhkan alat untuk mengubah gambar struk menjadi teks terstruktur (Nominal, Tanggal, Nama Toko).
Lokal (On-Device): Gunakan pustaka OCR ringan (seperti Tesseract atau model ML kecil) agar bisa membaca struk meski offline.
Server (Cloud AI): Saat online, kirim gambar ke server. Gunakan model AI (seperti GPT-4o / LLM lokal) untuk merapikan hasil bacaan OCR yang sering kali berantakan (misal: membedakan mana "Total Bayar" dan mana "Pajak/Diskon").
3. PENYIMPANAN FILE GAMBAR (OBJECT STORAGE)
Menyimpan file foto struk langsung di dalam database PostgreSQL akan membuat database bengkak dan lambat.
Solusi: Gunakan penyimpanan objek seperti MinIO (jika server lokal/mandiri) atau AWS S3 / Cloudflare R2.
Alur:
Klien kompres foto struk di lokal (misal jadi ukuran <500KB).
Klien unggah foto ke Object Storage.
URL gambar yang tersimpan itulah yang dimasukkan ke kolom image_url di PostgreSQL.
4. KEAMANAN & AUTENTIKASI (SECURITY & AUTH)
Data keuangan sangat sensitif.
JWT / Session Token: Sistem login menggunakan token yang disimpan di Redis (untuk blacklist/logout cepat).
Enkripsi SQLite Lokal: Karena ponsel bisa hilang, database SQLite di perangkat pengguna sebaiknya dienkripsi menggunakan SQLCipher agar data keuangan mereka tidak bisa dicuri orang yang memegang ponsel.
5. MANAJEMEN ANTREAN GAGAL (RETRY POLICY & EXPONENTIAL BACKOFF)
Bagaimana jika saat sinkronisasi, internet tiba-tiba putus di tengah jalan?
Solusi: Jangan langsung kirim ulang terus-menerus (bisa membuat baterai habis). Gunakan algoritma Exponential Backoff (coba lagi dalam 5 detik, lalu 15 detik, lalu 1 menit, lalu 5 menit).
Idempotency Key: Berikan ID unik pada setiap transaksi sejak dibuat di SQLite. Jika server menerima ID yang sama dua kali karena koneksi putus-nyambung, server tahu itu data duplikat dan tidak akan mencatat pengeluaran dua kali.