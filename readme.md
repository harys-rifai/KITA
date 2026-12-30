# 🏡 KITA — Asisten Keluarga

**KITA** membantu keluarga mengelola keuangan, tugas, jadwal, obat, dan kebutuhan
anggota keluarga dalam satu aplikasi. Antarmuka menyesuaikan profil **Dewasa**,
**Anak**, atau **Lansia**.

> 🧭 Orang tua mengatur kebutuhan anggota dan memantau progresnya. Anak dan
> lansia mendapat fitur mandiri yang lebih terbatas sesuai profil.

## ✨ Fitur utama

- 👨‍👩‍👧‍👦 **Template keluarga saat registrasi** — membuat profil contoh Ayah,
  Ibu, dua anak laki-laki, Kakek, dan Nenek. Template dapat dinonaktifkan.
- 👤 **Akun langsung aktif** setelah registrasi; paket langganan tetap berstatus
  `trial`. Profil keluarga berbagi akun keluarga dan bukan akun login terpisah.
- 🧩 **Antarmuka adaptif** — mode Dewasa, Anak, dan Lansia dengan navigasi,
  bahasa Indonesia/Inggris, serta layout responsif.
- 💸 **Keuangan keluarga** — catat pemasukan, pengeluaran dan tagihan; lihat
  anggaran, ringkasan keluarga, ekspor CSV, serta alat scan struk dan cek pesan
  mencurigakan.
- 📝 **Task dan belajar** — orang tua dapat membuat tugas untuk profil anggota;
  anak dapat menyelesaikan quest dan memperoleh poin.
- 📅 **Jadwal keluarga** — atur kegiatan untuk setiap profil dan pantau statusnya.
- 💊 **Obat** — orang tua mengelola obat; anggota dapat melihat jadwal dan
  mencatat dosis. Stok menipis dan obat terlewat dapat ditampilkan sebagai alert.
- ⏰ **Reminder** — kelola waktu, pengulangan, dan status aktif per profil.
- 💰 **Dompet terbatas** — anak dan lansia dapat melihat atau mencatat transaksi
  pada profilnya sendiri. Catatan transaksi bukan transfer atau pembayaran.
- 🔄 **Sinkronisasi** — antrean perubahan offline pada client dan sinkronisasi
  berkala.
- 🆘 **SOS keluarga** — tersedia untuk profil Dewasa, Anak, maupun Lansia selama
  aturan SOS profil tersebut tidak dinonaktifkan.

## 👨‍👩‍👧 Template keluarga

| Ikon | Contoh profil | Kelompok | Kontrol keluarga |
|---|---|---|---|
| 💼 | **Ayah** | Dewasa | Task, Schedule, Med, Reminder, Rules |
| 💼 | **Ibu** | Dewasa | Task, Schedule, Med, Reminder, Rules |
| 🧒 | **Anak laki-laki 1** | Anak SD | Task, Schedule, Med, Reminder, Rules |
| 🧒 | **Anak laki-laki 2** | Anak SD | Task, Schedule, Med, Reminder, Rules |
| 👵 | **Kakek** | Lansia | Task, Schedule, Med, Reminder, Rules |
| 👵 | **Nenek** | Lansia | Task, Schedule, Med, Reminder, Rules |

Nama dan peran contoh dapat disesuaikan. Orang tua mengelola setiap kategori
untuk profil terkait; ketersediaan fitur mandiri tetap mengikuti kelompok dan
aturan profil.

### 👪 Batas akses per kelompok

- **Dewasa / orang tua:** mengelola keluarga, keuangan, serta task, jadwal, obat,
  reminder, dan Rules untuk profil anggota.
- **Anak:** melihat quest dan poin, menandai tugas selesai, serta menggunakan
  dompet profilnya. Anak tidak mengubah task atau resep obat milik keluarga.
- **Lansia:** melihat jadwal obat, mencatat dosis, mengelola catatan pribadi
  terbatas, dan meminta isi ulang. Permintaan isi ulang ditindaklanjuti atau
  ditolak oleh orang tua.

## 📊 Monitoring keluarga

Di halaman keluarga, orang tua dapat membuka panel monitoring untuk tiap profil:

| Kategori | Yang dipantau |
|---|---|
| 📝 Task | Status tugas selesai atau belum selesai |
| 📅 Schedule | Status kegiatan selesai atau belum selesai |
| 💊 Med | Catatan dosis hari ini, termasuk diminum atau terlewat |
| ⏰ Reminder | Pengaturan waktu, pengulangan, dan aktif/nonaktif |
| ⚙️ Rules | Fitur profil yang diizinkan atau dibatasi, termasuk SOS |

**Catatan akurasi:** reminder saat ini hanya menyimpan konfigurasi. Aplikasi
belum mencatat apakah notifikasi benar-benar dikirim atau diselesaikan. “Belum
ada catatan hari ini” pada obat berarti belum ada log untuk hari ini, bukan
bukti bahwa obat terlewat.

## 🆘 Cara kerja SOS

1. Tekan tombol **SOS merah** di kanan bawah pada profil yang aktif.
2. Konfirmasi yang ditampilkan menyesuaikan kelompok profil.
3. Jika izin lokasi diberikan, posisi ditambahkan pada permintaan SOS.
4. KITA menyiapkan pesan dan tautan berbagi WhatsApp untuk keluarga.

SOS **tidak mengirim broadcast otomatis**. Pengguna tetap perlu membagikan pesan
melalui WhatsApp. Orang tua dapat membatasi tombol SOS melalui Rules profil.

## 🖥️ Antarmuka

| URL lokal | Isi |
|---|---|
| `http://localhost:8080/` | Dashboard admin dan API |
| `http://localhost:8080/app` | Aplikasi adaptif untuk keluarga |
| `http://localhost:8070/` | Web client pengguna |

## ⚙️ Menjalankan untuk pengembangan

**Kebutuhan:** Rust/Cargo, PostgreSQL, dan klien `psql`. Pada Windows, gunakan
Git Bash untuk menjalankan skrip.

```bash
sh run.sh
```

Skrip pengembangan menyiapkan schema dan menjalankan backend lokal. Sesuaikan
koneksi database untuk lingkungan Anda sebelum menjalankan; jangan memakai
kredensial development untuk produksi atau menyimpan rahasia di source control.

## 🧱 Teknologi

- **Backend:** Rust, Axum, Tokio, SQLx
- **Database:** PostgreSQL (`master` dan `user_data`)
- **Frontend:** HTML, CSS, dan JavaScript pada dashboard, `/app`, dan web client
- **Data keluarga:** akun `users`, profil `user_profiles`, serta data aktivitas
  terkait `profile_id`

## 🔐 Keamanan dan batasan

KITA menggunakan hashing password dan mendukung PIN profil, tetapi pemeriksaan
akses server per akun/profil, pengelolaan rahasia, serta hardening autentikasi
masih perlu diselesaikan sebelum deployment produksi. SOS dan catatan transaksi
juga bukan pengganti layanan tanggap darurat atau pemroses pembayaran.

## 🗺️ Rencana pengembangan

Lihat [plan_pengembangan.md](./plan_pengembangan.md) untuk audit implementasi,
pekerjaan keamanan, aksesibilitas, dan roadmap berikutnya.
