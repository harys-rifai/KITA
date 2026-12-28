-- Berikut adalah Skrip SQL Lengkap dan Terpadu untuk database PostgreSQL (db_assistant @ Port 5006, User: postgres, Pass: Password09!).
-- Skrip ini menggabungkan seluruh tabel yang telah dirancang, dipisahkan secara rapi ke dalam dua skema: master (akun, perangkat, keamanan, tagihan) dan user_data (transaksi, jadwal, lokasi, sinkronisasi, telemetri).
-- =================================================================
-- 1. INISIALISASI SKEMA
-- =================================================================
CREATE SCHEMA IF NOT EXISTS master;
CREATE SCHEMA IF NOT EXISTS user_data;

-- =================================================================
-- 2. SKEMA MASTER (Identitas, Keamanan, Perangkat & Tagihan)
-- =================================================================

-- Tabel Pengguna Utama (Akun Pembayar / Kepala Keluarga)
CREATE TABLE master.users (
    id SERIAL PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    phone VARCHAR(50),
    password_hash TEXT NOT NULL,
    
    -- Status Langganan (Rp 15.000/bulan) & Kepatuhan Hukum
    subscription_status VARCHAR(50) DEFAULT 'trial', -- 'trial', 'active', 'expired'
    subscription_end_date TIMESTAMP,
    parent_verified BOOLEAN DEFAULT FALSE,           -- Verifikasi COPPA/GDPR via pembayaran
    
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Profil (Multi-Persona: Anak, Dewasa, Lansia)
CREATE TABLE master.user_profiles (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE CASCADE,
    profile_name VARCHAR(100) NOT NULL,              -- Misal: "Budi (Anak)", "Kakek", "Saya"
    age_group VARCHAR(50) NOT NULL,                  -- 'child', 'adult', 'senior'
    pin_security VARCHAR(4),                         -- PIN pengaman keluar mode
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Riwayat Pembayaran / Tagihan
CREATE TABLE master.billing_history (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE CASCADE,
    amount DECIMAL(15, 2) DEFAULT 15000.00,
    payment_method VARCHAR(50),                      -- 'gopay', 'dana', 'qris'
    payment_status VARCHAR(50) NOT NULL,             -- 'success', 'pending', 'failed'
    transaction_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Perangkat Terdaftar (Device Management)
CREATE TABLE master.user_devices (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE CASCADE,
    
    device_unique_id VARCHAR(255) NOT NULL,          -- UUID hardware / Android ID
    device_name VARCHAR(100),                        -- Misal: "Samsung Galaxy A52"
    os_platform VARCHAR(50),                         -- 'Android', 'WebAssembly', 'iOS'
    os_version VARCHAR(50),
    app_version VARCHAR(50),                         -- Versi aplikasi Rust/Tauri
    
    is_trusted BOOLEAN DEFAULT TRUE,                 -- Bisa diblokir jarak jauh jika HP hilang
    last_seen_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    
    UNIQUE(user_id, device_unique_id)
);

-- Tabel Riwayat Login & Akses (Audit Trail)
CREATE TABLE master.login_history (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE SET NULL,
    device_id INTEGER REFERENCES master.user_devices(id) ON DELETE SET NULL,
    
    ip_address VARCHAR(50),                          -- IP Publik pengguna
    connection_type VARCHAR(50),                     -- 'WiFi', '4G/Cellular', 'Offline-Mode'
    
    -- Lokasi perkiraan saat login
    login_latitude DOUBLE PRECISION,
    login_longitude DOUBLE PRECISION,
    location_city VARCHAR(100),
    
    status VARCHAR(50) NOT NULL,                     -- 'success', 'failed_password', 'blocked'
    user_agent TEXT,
    login_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);


-- =================================================================
-- 3. SKEMA USER_DATA (Operasional, Privasi, Aktivitas & Sync)
-- =================================================================

-- Tabel Transaksi Keuangan (Hasil Scan Struk/Tagihan)
CREATE TABLE user_data.transactions (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE CASCADE,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE SET NULL,
    
    transaction_type VARCHAR(50) NOT NULL,           -- 'bill', 'receipt', 'expense', 'income'
    category VARCHAR(100),
    amount DECIMAL(15, 2) NOT NULL,
    transaction_date TIMESTAMP NOT NULL,
    merchant_name VARCHAR(255),
    description TEXT,
    
    image_url TEXT,                                  -- Link ke Object Storage (MinIO/S3)
    raw_ocr_text TEXT,
    
    version INT DEFAULT 1,                           -- Resolusi konflik sync
    last_modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Indeks untuk mempercepat laporan keuangan bulanan
CREATE INDEX idx_trans_user_date ON user_data.transactions(user_id, transaction_date);

-- Tabel Pengingat Obat / Tugas (Lansia & Dewasa)
CREATE TABLE user_data.reminders (
    id SERIAL PRIMARY KEY,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    
    title VARCHAR(255) NOT NULL,                     -- Data obat (dapat dienkripsi di level app)
    reminder_time TIME NOT NULL,
    repeat_days VARCHAR(50),                         -- 'MON,TUE,WED'
    is_active BOOLEAN DEFAULT TRUE,
    
    version INT DEFAULT 1,
    last_modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Jadwal Sekolah & Aktivitas Harian Anak (Scan/Manual)
CREATE TABLE user_data.child_schedules (
    id SERIAL PRIMARY KEY,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    
    day_of_week VARCHAR(20) NOT NULL,                -- 'MONDAY', 'TUESDAY', dll.
    start_time TIME NOT NULL,
    end_time TIME NOT NULL,
    activity_name VARCHAR(255) NOT NULL,
    activity_type VARCHAR(50) NOT NULL,              -- 'school', 'task', 'routine'
    notes TEXT,
    is_completed BOOLEAN DEFAULT FALSE,
    source_image_url TEXT,                           -- Foto kertas jadwal
    
    version INT DEFAULT 1,
    last_modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Lokasi GPS Waktu Nyata (Anak & Lansia)
CREATE TABLE user_data.user_locations (
    id SERIAL PRIMARY KEY,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    battery_level INT,                               -- Sisa baterai HP target
    accuracy FLOAT,
    
    captured_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Indeks lokasi terbaru
CREATE INDEX idx_loc_profile_time ON user_data.user_locations(profile_id, captured_at DESC);

-- Tabel Zona Aman (Geofencing)
CREATE TABLE user_data.safe_zones (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE CASCADE,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    
    zone_name VARCHAR(100) NOT NULL,                 -- "SD Negeri 01", "Rumah"
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    radius_meters INT DEFAULT 100,
    
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Tabel Status Sinkronisasi Perangkat (Sync Watermark / Checkpoint)
CREATE TABLE user_data.sync_status (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE CASCADE,
    device_id INTEGER REFERENCES master.user_devices(id) ON DELETE CASCADE,
    
    last_successful_sync TIMESTAMP NOT NULL,         -- Stempel waktu terakhir sync
    records_synced_count INT DEFAULT 0,
    last_connection_type VARCHAR(50),
    last_error_message TEXT,
    
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    
    UNIQUE(user_id, device_id)
);

-- Tabel Telemetri & Log Aktivitas Aplikasi (Analisis UX)
CREATE TABLE user_data.app_telemetry (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES master.users(id) ON DELETE SET NULL,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE SET NULL,
    device_id INTEGER REFERENCES master.user_devices(id) ON DELETE SET NULL,
    
    event_name VARCHAR(100) NOT NULL,                -- 'scan_receipt', 'ai_tutor_voice', 'sos_button'
    event_category VARCHAR(50),                      -- 'finance', 'education', 'safety'
    duration_seconds INT,
    
    battery_level_at_event INT,
    network_status VARCHAR(50),                      -- 'online', 'offline'
    
    event_time TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);


-- =================================================================
-- TAMBAHAN SKEMA USER_DATA: OBAT & TO-DO LIST
-- =================================================================

-- 1. TABEL MANAJEMEN OBAT (Khusus Lansia / Kesehatan)
CREATE TABLE user_data.medications (
    id SERIAL PRIMARY KEY,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    
    medication_name VARCHAR(255) NOT NULL,        -- Misal: "Amlodipine 5mg"
    dosage_instructions TEXT,                     -- Misal: "1 tablet, diminum setelah makan"
    
    -- Manajemen Stok Obat
    remaining_stock INT DEFAULT 0,                -- Sisa butir obat
    low_stock_alert_at INT DEFAULT 5,             -- Peringatan jika sisa <= 5 butir
    
    -- Jadwal Minum
    schedule_times VARCHAR(255) NOT NULL,         -- Format jam: "08:00,13:00,20:00"
    repeat_days VARCHAR(100) DEFAULT 'ALL',       -- 'ALL' atau 'MON,WED,FRI'
    
    start_date DATE DEFAULT CURRENT_DATE,
    end_date DATE,                                -- Kosong jika diminum seterusnya
    
    is_active BOOLEAN DEFAULT TRUE,
    version INT DEFAULT 1,
    last_modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Log Riwayat Minum Obat (Untuk Pantauan Jarak Jauh oleh Anak Dewasa)
CREATE TABLE user_data.medication_logs (
    id SERIAL PRIMARY KEY,
    medication_id INTEGER REFERENCES user_data.medications(id) ON DELETE CASCADE,
    profile_id INTEGER REFERENCES master.user_profiles(id),
    
    scheduled_time TIMESTAMP NOT NULL,            -- Kapan seharusnya diminum
    taken_time TIMESTAMP,                         -- Kapan tombol "Sudah Minum" ditekan
    
    status VARCHAR(50) NOT NULL,                  -- 'taken' (diminum), 'skipped' (dilewat), 'missed' (lupa)
    notes TEXT,                                   -- Misal: "Lupa karena ketiduran"
    
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);


-- 2. TABEL TO-DO LIST / TUGAS HARIAN (Dewasa & Umum)
CREATE TABLE user_data.todo_tasks (
    id SERIAL PRIMARY KEY,
    profile_id INTEGER REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    
    task_title VARCHAR(255) NOT NULL,             -- Misal: "Bayar tagihan listrik PLN"
    task_description TEXT,                        -- Detail tambahan
    
    category VARCHAR(100) DEFAULT 'Umum',         -- 'Pekerjaan', 'Rumah Tangga', 'Belanja'
    priority VARCHAR(20) DEFAULT 'MEDIUM',        -- 'HIGH', 'MEDIUM', 'LOW'
    
    due_date TIMESTAMP,                           -- Tenggat waktu penyelesaian
    is_completed BOOLEAN DEFAULT FALSE,           -- Status ceklis
    completed_at TIMESTAMP,
    
    -- Pengingat Alarm
    reminder_at TIMESTAMP,                        -- Kapan alarm HP berbunyi
    
    version INT DEFAULT 1,
    last_modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);


-- ============ REPORTING VIEWS ============
CREATE OR REPLACE VIEW user_data.view_monthly_finance_report AS
SELECT user_id, TO_CHAR(transaction_date, 'YYYY-MM') AS report_month,
 SUM(CASE WHEN transaction_type = 'income' THEN amount ELSE 0 END) AS total_income,
 SUM(CASE WHEN transaction_type IN ('expense','bill') THEN amount ELSE 0 END) AS total_expense,
 SUM(CASE WHEN transaction_type = 'income' THEN amount ELSE -amount END) AS net_balance
FROM user_data.transactions GROUP BY user_id, TO_CHAR(transaction_date,'YYYY-MM');

CREATE OR REPLACE VIEW user_data.view_senior_medication_compliance AS
SELECT p.profile_name, COUNT(ml.id) AS total_scheduled,
 SUM(CASE WHEN ml.status='taken' THEN 1 ELSE 0 END) AS total_taken,
 ROUND((SUM(CASE WHEN ml.status='taken' THEN 1.0 ELSE 0.0 END)/COUNT(ml.id))*100,2) AS compliance_percentage
FROM user_data.medication_logs ml JOIN master.user_profiles p ON ml.profile_id=p.id
GROUP BY p.profile_name;

CREATE OR REPLACE VIEW user_data.view_child_activity_score AS
SELECT p.profile_name, COUNT(cs.id) AS total_tasks,
 SUM(CASE WHEN cs.is_completed=TRUE THEN 1 ELSE 0 END) AS completed_tasks,
 (SUM(CASE WHEN cs.is_completed=TRUE THEN 1 ELSE 0 END)*50) AS total_points_earned
FROM user_data.child_schedules cs JOIN master.user_profiles p ON cs.profile_id=p.id
GROUP BY p.profile_name;

CREATE OR REPLACE VIEW master.view_admin_mrr_report AS
SELECT TO_CHAR(transaction_time,'YYYY-MM') AS billing_month, COUNT(id) AS total_subscribers,
 SUM(amount) AS total_revenue_idr, payment_method
FROM master.billing_history WHERE payment_status='success'
GROUP BY TO_CHAR(transaction_time,'YYYY-MM'), payment_method;

CREATE TABLE IF NOT EXISTS master.apps_versions (
    id SERIAL PRIMARY KEY, version VARCHAR(50) NOT NULL, release_date TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    features TEXT, status VARCHAR(20) DEFAULT 'released'
);
CREATE TABLE IF NOT EXISTS master.backend_versions (
    id SERIAL PRIMARY KEY, version VARCHAR(50) NOT NULL, release_date TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    features TEXT, status VARCHAR(20) DEFAULT 'released'
);
INSERT INTO master.apps_versions (version, features, status) VALUES ('1.0.0','Initial KITA release','released') ON CONFLICT DO NOTHING;
INSERT INTO master.backend_versions (version, features, status) VALUES ('1.0.0','Axum + PostgreSQL + reports + admin UI','released') ON CONFLICT DO NOTHING;
