# Plan — Financial Management (per User / Profil / Keluarga)

## Konsep

- `master.users` = akun login (email/username). Uang mengalir di level akun.
- `master.user_profiles` = anggota keluarga (adult/child/senior) tanpa login.
- `user_data.transactions.profile_id` (sudah ada) mengaitkan transaksi ke profil:
  `NULL` = keuangan umum akun/orang tua; terisi = keuangan profil tsb (uang saku anak, dll).
- `user_data.finance_plans` (baru) = rencana anggaran per profil + kategori + bulan.

## Database — migration_v6.sql

```sql
CREATE TABLE user_data.finance_plans (
  id serial PRIMARY KEY,
  user_id integer NOT NULL REFERENCES master.users(id) ON DELETE CASCADE,
  profile_id integer REFERENCES master.user_profiles(id) ON DELETE CASCADE, -- NULL = akun umum
  category varchar(100) NOT NULL,
  planned_amount numeric NOT NULL,
  period_month date,               -- YYYY-MM-01; NULL = berulang tiap bulan
  is_active boolean DEFAULT true,
  notes text,
  created_at timestamp DEFAULT now(),
  updated_at timestamp DEFAULT now()
);
```

## Backend (`main.rs`)

| Endpoint | Fungsi |
|---|---|
| `GET /api/finance/summary?user_id=&profile_id=` | income/expense/balance bulan ini + breakdown per kategori + realisasi vs plan |
| `GET /api/finance/family?user_id=` | rollup per profil: income, expense, balance, jml transaksi → akumulasi ke orang tua |
| CRUD `/api/crud/finance_plans` | kelola rencana (tambah ke `table_name` whitelist) |

Aturan akumulasi: semua `transactions.user_id=X` dihitung; filter `profile_id` opsional.
Plan dievaluasi per `period_month` (default bulan berjalan).

## Frontend web (:8070)

- **Tab Keuangan (adult)**: ringkasan bulan (pemasukan/pengeluaran/saldo), filter per profil,
  kartu "Rencana vs Realisasi" per kategori dengan progress bar, tombol "+ Buat Plan",
  tabel transaksi + edit/hapus (dengan pilihan profil pada form).
- **Form transaksi**: dropdown "Untuk profil" — Umum / tiap anggota.
- **Tab Keluarga**: kartu rollup keuangan tiap profil (income/expense/balance).
- **Mode Anak**: tab "Dompet" — saldo & mutasi uang saku sendiri (profile_id = diri sendiri).
- Mode Lansia: tidak ada finance (atur via rules bila perlu).

## Batasan / catatan

- Tidak ada ledger double-entry; balance = SUM(income) − SUM(expense/non-income).
- Plan tidak menahan saldo otomatis — murni target vs realisasi.
- Enforcement rules tetap di client (sudah didokumentasikan sebelumnya).
