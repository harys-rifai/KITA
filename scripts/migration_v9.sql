-- migration_v9: family_events — manajemen kegiatan keluarga
-- (makan bersama, jalan-jalan, acara, kesehatan, pendidikan, belanja, ibadah)
CREATE TABLE IF NOT EXISTS user_data.family_events (
    id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL,                 -- akun induk (master.users.id)
    profile_id INTEGER,                       -- profil penyelenggara (nullable)
    title VARCHAR(200) NOT NULL,
    event_type VARCHAR(30) NOT NULL DEFAULT 'acara',
    event_date DATE NOT NULL,
    start_time TIME,
    end_time TIME,
    location VARCHAR(200),
    cost NUMERIC(14,2) DEFAULT 0,
    participant_profile_ids JSONB,            -- [42,43,...] profile_id peserta
    notes TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'rencana',  -- rencana|selesai|batal
    created_at TIMESTAMPTZ DEFAULT now(),
    updated_at TIMESTAMPTZ DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_family_events_user_date ON user_data.family_events (user_id, event_date);
CREATE INDEX IF NOT EXISTS idx_family_events_profile ON user_data.family_events (profile_id);
