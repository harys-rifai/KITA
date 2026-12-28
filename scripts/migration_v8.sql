-- migration_v8: biodata user (umur, jenis kelamin, pekerjaan, agama, dll)
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS birth_date date;
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS gender varchar(20);
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS occupation varchar(100);
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS religion varchar(50);
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS address text;
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS emergency_contact varchar(50);
