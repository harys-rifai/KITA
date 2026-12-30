# KITA — Audit Fitur & Rencana Pengembangan

Audit dokumen rencana, skema/seed, route backend, dan tiga antarmuka saat ini
(admin `:8080`, aplikasi adaptif `/app`, dan web user `:8070`). Status fitur
di bawah mengikuti implementasi yang ditemukan; belum berarti setiap alur sudah
lulus uji end-to-end.

## Ringkasan audit

| Area | Kondisi saat ini | Kesenjangan utama |
|---|---|---|
| Akun & profil | Login/register bcrypt, profil dewasa/anak/lansia, registrasi atomik dengan pilihan template keluarga | Anggota keluarga pada template adalah profil; akun login terpisah belum dibuat otomatis |
| Keluarga | Relasi akun anggota, profil, template enam profil, pohon keluarga, overview dan kegiatan | Pengelolaan kredensial/login anggota tetap perlu dibuat terpisah |
| Keuangan | Transaksi, anggaran, ringkasan keluarga, deteksi tagihan, ekspor CSV | Ekspor PDF/Excel dan integrasi pembayaran belum tersedia |
| Anak & lansia | Jadwal/quest/poin; obat, undo, reminder; SOS tersedia untuk semua kelompok profil | Monitoring orang tua membaca progres dari data tersimpan; reminder belum memiliki log pengiriman/penyelesaian |
| Keamanan | Hash password, PIN profil, status perangkat/langganan | JWT/session sungguhan, otorisasi server per akun/profil, dan enkripsi lokal masih menjadi pekerjaan |
| Sync & media | API push/pull, antrean browser, OCR heuristik, upload | SQLite terenkripsi/offline-first penuh, retry backoff, OCR foto dan object storage belum selesai |
| Antarmuka | Tiga UI terpisah; web dan `/app` memiliki layout responsif, ikon, monitoring keluarga, dan SOS lintas profil | Pola visual belum seragam di semua halaman; aksesibilitas lintas perangkat perlu pengujian |

### Temuan operasional

- Registrasi kini membuat akun dan profil dalam satu transaksi database. Pilihan
  template membuat enam **profil** dalam satu akun; profil tersebut belum
  menjadi enam akun login terpisah.
- `active` untuk permintaan ini berarti akun langsung dapat dipakai. Status
  langganan tetap `trial`; tidak ada pembayaran atau hak premium yang diberikan
  otomatis.
- `run.sh` dan konfigurasi backend menyimpan kredensial database di source, dan
  skrip startup mengabaikan sebagian kegagalan migrasi/seed. Rotasi kredensial,
  pemindahan ke environment, serta pelaporan error migrasi perlu diprioritaskan
  sebelum penggunaan produksi.

## Rencana bertahap

### Tahap 1 — Onboarding keluarga (fitur terimplementasikan)

- [x] Audit alur daftar, data profil, dan perbedaan tiga antarmuka.
- [x] Akun baru langsung dapat digunakan dengan status langganan `trial`.
- [x] Tawarkan template Ayah/Ibu/2 anak laki-laki/Kakek/Nenek; dapat dimatikan
  untuk membuat satu profil saja.
- [x] Jadikan pembuatan akun, riwayat daftar, dan semua profil satu transaksi
  agar tidak meninggalkan akun/profil setengah jadi.
- [x] Tampilkan roster dengan ikon, pilihan peran utama Ayah/Ibu, dan layout
  yang menyesuaikan layar web maupun ponsel.
- [ ] Verifikasi alur daftar pada PostgreSQL dan browser dengan akun uji baru.

### Tahap 2 — Keamanan dan keandalan

- [ ] Pindahkan semua kredensial database ke environment; rotasi kredensial yang
  pernah tersimpan di source.
- [ ] Hentikan pengabaian error migrasi/seed dan verifikasi hasil startup.
- [ ] Ganti token demo dengan sesi/JWT yang tervalidasi dan batasi akses CRUD
  berdasarkan akun serta aturan profil di backend.
- [ ] Lengkapi validasi input, reset password aman, batas percobaan login, serta
  audit aksi sensitif.

### Tahap 3 — UI adaptif lintas aplikasi

- [ ] Samakan komponen navigasi, ikon, empty/loading/error states, dan bahasa
  antara admin, `/app`, dan web user tanpa menghilangkan mode aksesibilitas.
- [ ] Uji layout ponsel/tablet/desktop, keyboard, kontras, dan ukuran sentuh
  besar untuk mode lansia.
- [ ] Tambahkan preview/konfirmasi anggota keluarga dan pengelolaan nama profil
  setelah registrasi.

### Tahap 4 — Fitur inti berikutnya

- [ ] Offline-first SQLite terenkripsi, retry exponential backoff, dan konflik
  sinkronisasi yang dapat dipulihkan.
- [ ] OCR gambar yang sebenarnya dan object storage untuk struk/voice memo.
- [ ] Notifikasi lintas perangkat, ringkasan keluarga terjadwal, dan geofence
  masuk/keluar.
- [ ] Ekspor laporan PDF/Excel, dokumen keluarga, dan target tabungan.

### Fitur terbatas anak dan lansia (implementasi lanjutan)

- [x] Anak dan lansia hanya melihat/mencatat transaksi pada profil aktif; pembayaran adalah catatan, bukan transfer.
- [x] Tugas belajar dan poin tetap dikelola orang tua; anak hanya menandai penyelesaian.
- [x] Lansia dapat melihat jadwal obat, mencatat dosis, dan meminta isi ulang tanpa mengubah resep atau stok.
- [x] Orang tua dapat menandai permintaan isi ulang ditindaklanjuti atau ditolak.
- [ ] Terapkan otorisasi server berdasarkan sesi; pembatasan antarmuka dan pemeriksaan relasi keluarga belum menggantikan kontrol akses autentikasi yang kuat.

### Tahap 5 — Monitoring keluarga dan SOS lintas profil

- [x] Tampilkan tombol SOS pada profil Dewasa, Anak, dan Lansia; hormati aturan
  `settings.rules.sos` (default diizinkan).
- [x] Tampilkan monitoring per profil untuk Task, Schedule, Med, Reminder, dan
  Rules di web client dan aplikasi `/app`.
- [x] Gunakan status yang tersedia: `is_completed` untuk task/jadwal, log obat
  hari ini untuk Med, serta konfigurasi aktif/nonaktif untuk Reminder.
- [x] Jelaskan bahwa reminder belum menyimpan status pengiriman atau penyelesaian
  dan SOS hanya menyiapkan tautan berbagi WhatsApp, bukan broadcast otomatis.
- [x] Perbarui README dengan template enam profil, batas akses kelompok, alur
  monitoring, SOS, cara menjalankan, dan batasan keamanan.
- [ ] Uji monitoring dan SOS end-to-end menggunakan data keluarga pada browser
  desktop dan ponsel.
- [ ] Tambahkan log pengiriman/konfirmasi reminder agar status monitoring
  mencerminkan notifikasi yang benar-benar dijalankan.

## Keputusan produk

- Template keluarga aktif secara default saat mendaftar, tetapi pengguna dapat
  menonaktifkannya.
- Profil utama dapat dipilih sebagai Ayah atau Ibu; label nama awal dapat
  disesuaikan. Profil anak dan kakek/nenek menggunakan label contoh yang dapat
  diubah kemudian.
- Anggota template berbagi satu akun keluarga. Login anggota individual adalah
  fitur terpisah yang harus dibuat secara eksplisit oleh pengelola keluarga.
