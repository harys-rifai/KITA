# PLAN — KITA Web Client (User Frontend, Port 8070)

> Versi **web** dari aplikasi user KITA. Terpisah dari admin dashboard (`/` port 8080)
> dan mobile-style app (`/app`). Menargetkan keluarga yang memakai KITA lewat browser
> desktop/laptop — layout lebar, sidebar navigasi, semua fitur tersedia.

---

## 1. Tujuan

- Satu frontend web untuk **semua user** (dewasa, anak, lansia) dengan fitur lengkap.
- Jalan di port **8070**, API yang sama dengan backend 8080 (satu proses, tanpa CORS).
- Pengalaman web-native: sidebar, tabel lebar, multi-kolom, modal — bukan layout HP.

## 2. Arsitektur

```
┌─────────────────────┐         ┌──────────────────────────┐
│ Browser :8070       │         │ Browser :8080            │
│ KITA Web (user)     │         │ Admin dashboard + /app   │
└─────────┬───────────┘         └───────────┬──────────────┘
          │  /api/* (same-origin)           │  /api/*
          ▼                                 ▼
   ┌─────────────────────────────────────────────────┐
   │ backend (satu proses, dua listener)             │
   │  :8080 → admin UI + API + /app                   │
   │  :8070 → web/index.html + API (router sama)      │
   └───────────────────────┬─────────────────────────┘
                           ▼
              PostgreSQL db_assitant (master + user_data)
```

- `backend/src/main.rs`: router API diekstrak ke `api_router()`, di-merge ke dua
  listener — `0.0.0.0:8080` (admin) dan `0.0.0.0:8070` (web user).
- `web/index.html`: single-file app (HTML+CSS+JS inline), di-`include_str!`.
- Tidak perlu CORS karena web app memanggil `/api/*` di origin yang sama (8070).

## 3. Fitur (semua yang ada di /app + versi web)

### Auth & Profil
- [x] Login / Register (email + password + no. WA)
- [x] Profile picker per `user_id`, filter `age_group`
- [x] PIN modal untuk profil `pin_security`
- [x] Session persist di `localStorage` (refresh tidak logout)
- [x] Ganti profil / logout

### Mode Dewasa (KITA Pro) — sidebar: Dashboard, Keuangan, Keluarga, Laporan, Alat
- [x] Dashboard ringkas: aksi cepat, transaksi terakhir, pengingat, dan obat aktif
- [x] Keuangan: daftar semua transaksi + **tambah/edit/hapus** (web bisa CRUD langsung,
      tidak hanya append), filter tipe, pagination
- [x] Laporan terpusat: ringkasan bulanan, kategori, anggaran, tagihan berulang,
      ringkasan keluarga, monitoring profil, aktivitas anak, lokasi terbaru, ekspor CSV
- [x] Keluarga: kelola profil dan permintaan isi ulang, pohon keluarga, acara, dan form
      tugas/jadwal/obat/pengingat yang terhubung dengan profil
- [x] Scan struk: upload foto + paste teks OCR (`/api/ocr/parse`, `/api/upload`)
- [x] Cek penipuan (`/api/scam/check`)
- [x] Kuota freemium scan (`/api/usage`)
- [x] Reminder & obat list (read) untuk konteks keluarga

### Mode Anak (KITA Junior) — sidebar: Quest, Poin, Bantuan
- [x] Quest board: child_schedules + todo_tasks, toggle selesai (+50 poin)
- [x] Pohon Kebaikan + progress poin
- [x] Profil & poin, jadwal mingguan
- [x] Halaman bantuan

### Mode Lansia (KITA Eyang) — sidebar: Beranda, Keluarga
- [x] Tombol "SUDAH MINUM OBAT" besar + **undo 5 detik**
- [x] Daftar obat aktif + sisa stok
- [x] Daftar pengingat harian
- [x] SOS button → `/api/sos` + wa.me link

### Cross-cutting
- [x] i18n ID/EN (toggle di topbar, key `kita_lang` dishare dengan admin & /app)
- [x] Offline-first queue (`localStorage` → `/api/sync/push`, idempotent `client_id`)
- [x] Indikator sinkronisasi (online/offline/pending)
- [x] Auto-sync tiap 60 detik + saat `online` event
- [x] Toast notifikasi, modal konsisten
- [x] Responsive: sidebar → hamburger di layar kecil

## 4. Endpoint yang dipakai

`/api/login`, `/api/register`, `/api/crud/*` (user_profiles, transactions,
medications, medication_logs, child_schedules, todo_tasks, reminders,
user_locations, safe_zones), `/api/profile/pin`, `/api/sos`, `/api/scam/check`,
`/api/bills/detect`, `/api/export/finance`, `/api/summary/child`, `/api/usage`,
`/api/ocr/parse`, `/api/upload`, `/api/sync/push`, `/api/sync/pull`.

## 5. Batasan / non-goals (sama dengan /app)

- Belum ada auth JWT — session demo via localStorage (sama seperti sekarang).
- OCR masih heuristik teks; foto di-upload tapi belum di-OCR server-side.
- SOS mengirim ke `notify_issue` + generate link wa.me (belum auto-send).
- GPS lokasi manual lewat form (belum ada pelacakan background — itu ranah mobile).

## 6. Checklist implementasi

- [x] `plan_web.md` (file ini)
- [x] Refactor `main.rs`: `api_router()` + listener kedua di 8070
- [x] `web/index.html`: layout shell (sidebar + topbar + views)
- [x] Auth & profile picker + PIN
- [x] Mode dewasa: dashboard, transaksi CRUD, keluarga, laporan terpusat, scan, scam, tools
- [x] Mode anak: quest, poin, profil, bantuan
- [x] Mode lansia: meds + undo, reminders, SOS
- [x] i18n ID/EN + offline queue + sync indicator
- [x] Build, restart, verifikasi `curl :8070` + smoke test endpoint
