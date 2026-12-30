# KITA — Audit Fitur & Rencana Pengembangan

Audit dokumen rencana, skema/seed, route backend, dan tiga antarmuka saat ini
(admin `:8080`, aplikasi adaptif `/app`, dan web user `:8070`). Status fitur
di bawah mengikuti implementasi yang ditemukan; belum berarti setiap alur sudah
lulus uji end-to-end.

## Ringkasan audit

| Area | Kondisi saat ini | Kesenjangan utama |
|---|---|---|
| Akun & profil | Login/register bcrypt, profil dewasa/anak/lansia, profil keluarga | Registrasi awal sebelumnya hanya membuat satu profil; registrasi tidak atomik |
| Keluarga | Relasi akun anggota, profil, pohon keluarga, overview dan kegiatan | Template enam anggota belum tersedia; anggota template tidak otomatis punya kredensial login sendiri |
| Keuangan | Transaksi, anggaran, ringkasan keluarga, deteksi tagihan, ekspor CSV | Ekspor PDF/Excel dan integrasi pembayaran belum tersedia |
| Anak & lansia | Jadwal/quest/poin; obat, undo, reminder, SOS | Ringkasan harian otomatis dan notifikasi lintas perangkat belum tersedia |
| Keamanan | Hash password, PIN profil, status perangkat/langganan | JWT/session sungguhan, otorisasi server per akun/profil, dan enkripsi lokal masih menjadi pekerjaan |
| Sync & media | API push/pull, antrean browser, OCR heuristik, upload | SQLite terenkripsi/offline-first penuh, retry backoff, OCR foto dan object storage belum selesai |
| Antarmuka | Tiga UI terpisah; web dan `/app` sudah memiliki layout responsif serta ikon | Alur daftar belum menjelaskan paket keluarga/status trial; pola visual belum seragam di semua halaman |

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

### Tahap 1 — Onboarding keluarga (dikerjakan sekarang)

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

## Keputusan produk

- Template keluarga aktif secara default saat mendaftar, tetapi pengguna dapat
  menonaktifkannya.
- Profil utama dapat dipilih sebagai Ayah atau Ibu; label nama awal dapat
  disesuaikan. Profil anak dan kakek/nenek menggunakan label contoh yang dapat
  diubah kemudian.
- Anggota template berbagi satu akun keluarga. Login anggota individual adalah
  fitur terpisah yang harus dibuat secara eksplisit oleh pengelola keluarga.
