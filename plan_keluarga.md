# Plan — KITA sebagai Family Management System

## Tujuan
Satu akun orang tua mengelola seluruh kehidupan keluarga: identitas anggota, keuangan, kesehatan, pendidikan, kegiatan, dan lokasi — dengan mode sesuai umur tiap anggota.

## Model data (sudah jalan)

```
master.users                 → akun login (email/username + password + biodata)
 └─ master.users             → anggota keluarga, rekursif via parent_user_id
     │                        (multi-generasi: kakek/nenek → ortua → anak → cucu;
     │                         member_role = senior|adult|child, depth = generasi)
     └─ master.user_profiles → persona mode (adult/child/senior, PIN, settings.rules, linked_user_id)
```

`GET /api/family/members` mengembalikan seluruh keturunan + `depth` + profil tiap node.
`GET /api/finance/family` & `/api/family/overview` me-rollup lintas generasi
(semua `user_id` dalam pohon + semua `profile_id`-nya).

Data operasional selalu pakai `profile_id` (keluarga) atau `user_id` (akun induk untuk rollup).

## Domain yang dikelola

| Domain | Tabel | Fitur |
|---|---|---|
| Identitas & akses | users, user_profiles | biodata (ttl/jk/pekerjaan/agama/alamat/darurat), username/email, PIN per profil, link profile↔user |
| Keuangan | transactions, finance_plans | income/expense/bill/receipt per profil, anggaran per kategori, rollup `/api/finance/family` |
| Kesehatan | medications, medication_logs, reminders | jadwal minum, log taken/missed, pengingat, rencana biaya meds |
| Pendidikan & tugas | child_schedules, todo_tasks | jadwal sekolah/les, quest anak, tugas + prioritas + deadline |
| Kegiatan keluarga | family_events *(baru v9)* | makan, jalan-jalan, acara, ibadah, belanja — tanggal, biaya, peserta, status |
| Lokasi & keamanan | user_locations, safe_zones | GPS anak/lansia, geofence, SOS, cek scam |
| Ringkasan | /api/family/overview *(baru)* | agregat: anggota, saldo bulan ini, obat hari ini, tugas pending, event mendatang |

## Aturan per level (settings.rules)
Parent mengatur fitur yang terlihat per profil (nav tabs + SOS). Saat ini enforcement di UI; produksi sebaiknya dipindah ke backend per profile_id.

## Port
- `:8080` admin dashboard + `/app` (mobile-style) + API
- `:8070` web client (desktop layout) — semua fitur mode Dewasa/Anak/Lansia

## Checklist status
- [x] Hierarki user ↔ profile + link saat buat/edit profil
- [x] Biodata user lengkap
- [x] Keuangan per profil + rollup keluarga + rencana anggaran
- [x] Kegiatan keluarga (family_events) + overview endpoint
- [x] Manajemen anggota (task/jadwal/obat/reminder/aturan) dari mode Dewasa
- [ ] Notifikasi push lintas perangkat anggota (FCM)
- [ ] Dokumen keluarga (akte, kartu BPJS, dll)
- [ ] Goals/target tabungan per profil
- [ ] Enforcement rules di server-side
- [ ] Role non-parent (mis. anggota dewasa bisa catat pengeluaran sendiri)
