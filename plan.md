# Plan – AI Family Assistant App

## 1. Database
- [x] Install PostgreSQL 5006 + Redis 6379
- [x] Create schemas master, user_data
- [x] Run database.md DDL
- [x] Add UX columns: voice_memo_url, capture_latitude, capture_longitude
- [x] Run seed_data_sample.md (+ scripts/seed_v2.sql)
- [x] Add indexes + migration versioning
- [ ] SQLite mirror schema + is_synced/sync columns

## 2. Data
- [x] Define models: users, profiles, devices, transactions, reminders, child_schedules, medications, medication_logs, todo_tasks, locations, safe_zones, sync_status, telemetry
- [ ] Implement offline-first SQLite (SQLCipher)
- [x] Sync worker + conflict resolution (version, last_modified_at, LWW) — server side: /api/sync/push + /api/sync/pull + client_id idempotency (scripts/migration_v2.sql)
- [ ] Retry policy + exponential backoff + idempotency key (client-side)
- [~] OCR/AI parser pipeline — heuristic parser live at POST /api/ocr/parse; Tesseract/cloud LLM pending
- [ ] Object storage (MinIO/S3) for images/voice memos
- [ ] Smart GPS polling + battery optimization

## 3. UI
- [x] Splash/onboarding + profile picker — /app: splash → login/register → profile picker (child/adult/senior)
- [x] Adult dashboard: finance, todo, family map — /app KITA Pro (keuangan, tagihan berulang, pantauan keluarga, lokasi)
- [x] Child quest board + gamification — /app KITA Junior (quest, poin, Pohon Kebaikan)
- [x] Senior large-button voice UI + SOS — /app KITA Eyang (tombol raksasa, font besar, SOS FAB)
- [x] Sync status indicator — cloud dot di appbar (hijau/kuning/merah) + offline queue localStorage
- [x] Undo 5s for senior medication — tombol Batalkan 5 detik sebelum enqueue flush
- [x] Family dashboard remote monitoring — admin web + /app mode Dewasa

## 4. Structure
- [ ] Rust core (profile/state, AI orchestrator, DB, voice)
- [ ] Bridge: Wasm-bindgen, Tauri v2/JNI
- [x] Backend: Axum + PostgreSQL (Redis queue pending)
- [x] Modules: auth, finance, schedule, medication, gps, sync, telemetry — REST endpoints live

## 5. Function
- [x] Register/login — POST /api/register + /api/login (JWT/Redis blacklist pending)
- [x] Profile switch with PIN — /api/profile/pin + picker gate di /app
- [~] Scan receipt -> OCR -> category -> save — /api/ocr/parse + /api/upload + simpan via sync
- [x] Auto-bill detection + reminders — /api/bills/detect (pola merchant+amount berulang)
- [x] Medication stock alerts — /api/alerts
- [x] Child schedule scan/manual + quest + points — /app quest board (manual; scan via source_image_url)
- [x] Geofencing alerts + location history — /api/alerts (haversine vs safe_zones)
- [x] SOS button + WhatsApp alert — /api/sos → notify_issue + wa.me link (telepon otomatis menyusul)
- [x] Anti-scam message analysis — /api/scam/check (keyword scoring)
- [x] Export tax/reimburse PDF/Excel — /api/export/finance (CSV; PDF menyusul)

## 6. Rule
- [ ] COPPA/GDPR via Rp 15.000 micro-payment
- [x] Subscription trial/active/expired — field ada; trial→active via billing
- [x] Device trust + remote block — is_trusted ada (UI block menyusul)
- [ ] Encryption at rest (SQLCipher)
- [ ] Data retention/prune images 30 days
- [x] Freemium limits (20 scans/month free) — /api/usage + meter di /app

## 7. Alert
- [x] Medication missed >30 min -> parent alert — /api/alerts
- [x] Low stock medication alert — /api/alerts
- [x] Child enter/leave safe zone alerts — /api/alerts (keluar zona; masuk zona menyusul)
- [ ] SOS emergency broadcast
- [x] Sync failure retry notifications — /api/alerts (last_error_message)
- [ ] Daily child summary 18:00

## 8. Registrasi keluarga & audit UI (2026-12-30)
- [x] Akun baru langsung dapat dipakai dengan subscription `trial` (bukan paid-active)
- [x] Opsi template enam profil: Ayah, Ibu, dua anak laki-laki, Kakek, Nenek
- [x] Transaksional: akun, riwayat register, dan profil dibuat utuh atau dibatalkan
- [x] Preview ikon responsif dan pilihan profil utama Ayah/Ibu pada web user dan `/app`
- [ ] Validasi end-to-end dengan PostgreSQL dan browser
- Rincian audit dan prioritas lanjutan: [plan_pengembangan.md](./plan_pengembangan.md)

## 9. Dompet dan batas fitur anak/lansia
- [x] Anak dan lansia dapat melihat serta mencatat transaksi hanya untuk profil aktif
- [x] Catatan pemasukan, belanja, dan pembayaran tanpa integrasi transfer/pembayaran nyata
- [x] Lansia dapat menandai obat diminum dan meminta isi ulang; orang tua melihat serta menindaklanjuti permintaan
- [x] Permintaan isi ulang tersimpan di server dan masuk antrean sinkronisasi offline
- [x] Belajar/poin anak tetap berasal dari tugas dan jadwal yang dikelola orang tua
- [ ] Perkuat otorisasi backend berbasis sesi sebelum pemakaian produksi; endpoint saat ini mengikuti pola autentikasi demo yang sudah ada

## Phases
- [ ] Phase 1: MVP Wasm (months 1-2)
- [ ] Phase 2: Senior/Child voice (months 3-4)
- [ ] Phase 3: Adult + Android (months 5-6)
- [ ] Phase 4: Family + monetization (month 7+)
ß
Berikut adalah 3 kandidat nama terbaik beserta filosofi dan slogan pemasarannya:
1. KANDIDAT UTAMA (PALING DIREKOMENDASIKAN): KITA
Mengapa "KITA"?
Sangat pendek, hanya 4 huruf. Anak SD kelas 1 pun bisa mengejanya.
Mengandung makna kebersamaan ("Ini bukan aplikasi Ayah saja, tapi aplikasi KITA sekeluarga").
Mudah diingat dan sangat Indonesia.
Slogan: "KITA: Satu Aplikasi, Jaga Semua."
Penyebutan Mode di UI:
👦 KITA Junior (Mode Anak)
💼 KITA Pro (Mode Dewasa/Keuangan)
👵 KITA Eyang (Mode Lansia)
2. KANDIDAT ALTERNATIF 1: RUMAH
Mengapa "RUMAH"?
Memberikan rasa aman, hangat, dan tempat pulang.
Sangat cocok dengan fitur GPS keluarga, pengingat obat, dan pencatat keuangan rumah tangga.
Slogan: "RUMAH: Pintar, Dekat, Terjaga."
3. KANDIDAT ALTERNATIF 2: SAYANG
Mengapa "SAYANG"?
Sangat emosional. Membayar Rp 15.000/bulan tidak lagi terasa seperti "membeli software", melainkan "bentuk rasa sayang Ayah kepada anak dan orang tuanya".
Slogan: "SAYANG: Jaga yang Berharga."
REKOMENDASI AKHIR
Gunakan nama KITA.
Nama ini sangat netral, modern, namun tetap hangat. Saat Ayah pulang kerja, dia cukup berkata: "Nak, coba buka aplikasi KITA, Ayah mau lihat nilai PR kamu hari ini."
# KITA — merged plan2
## Partitioning
- [ ] Partition user_locations, app_telemetry, login_history monthly; transactions yearly
- [ ] pg_partman automation

## Reporting Views
- [x] view_monthly_finance_report, view_senior_medication_compliance, view_child_activity_score
- [x] view_admin_mrr_report, view_admin_system_health, view_admin_feature_popularity (scripts/migration_v2.sql)
