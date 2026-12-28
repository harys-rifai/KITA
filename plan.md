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
- [ ] Splash/onboarding + profile picker (child/adult/senior)
- [ ] Adult dashboard: finance, todo, family map
- [ ] Child quest board + gamification
- [ ] Senior large-button voice UI + SOS
- [x] Sync status indicator — alert engine + notify panel (admin web)
- [ ] Undo 5s for senior medication
- [x] Family dashboard remote monitoring — admin web covers all modules

## 4. Structure
- [ ] Rust core (profile/state, AI orchestrator, DB, voice)
- [ ] Bridge: Wasm-bindgen, Tauri v2/JNI
- [x] Backend: Axum + PostgreSQL (Redis queue pending)
- [x] Modules: auth, finance, schedule, medication, gps, sync, telemetry — REST endpoints live

## 5. Function
- [x] Register/login — POST /api/register + /api/login (JWT/Redis blacklist pending)
- [ ] Profile switch with PIN
- [~] Scan receipt -> OCR -> category -> save — /api/ocr/parse extracts merchant/amount/category
- [ ] Auto-bill detection + reminders
- [x] Medication stock alerts — /api/alerts
- [ ] Child schedule scan/manual + quest + points
- [x] Geofencing alerts + location history — /api/alerts (haversine vs safe_zones)
- [ ] SOS button + WhatsApp alert
- [ ] Anti-scam message analysis
- [ ] Export tax/reimburse PDF/Excel

## 6. Rule
- [ ] COPPA/GDPR via Rp 15.000 micro-payment
- [ ] Subscription trial/active/expired
- [ ] Device trust + remote block
- [ ] Encryption at rest (SQLCipher)
- [ ] Data retention/prune images 30 days
- [ ] Freemium limits (20 scans/month free)

## 7. Alert
- [x] Medication missed >30 min -> parent alert — /api/alerts
- [x] Low stock medication alert — /api/alerts
- [x] Child enter/leave safe zone alerts — /api/alerts (keluar zona; masuk zona menyusul)
- [ ] SOS emergency broadcast
- [x] Sync failure retry notifications — /api/alerts (last_error_message)
- [ ] Daily child summary 18:00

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
