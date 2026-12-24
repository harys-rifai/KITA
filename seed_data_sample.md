Berikut adalah Skrip Data Sampel (Seed Data) lengkap yang siap dijalankan di PostgreSQL (db_assistant).
Data ini mensimulasikan satu keluarga Indonesia (Keluarga Pak Budi) yang terdiri dari:
Ayah (Budi - Dewasa): Kepala keluarga, pengelola keuangan, dan pembayar langganan Rp 15.000.
Anak (Dika - SD): Memiliki jadwal sekolah dan dipantau lokasinya.
Nenek (Siti - Lansia): Memiliki jadwal minum obat darah tinggi.
-- =================================================================
-- 1. DATA MASTER (Akun, Profil, Perangkat & Pembayaran)
-- =================================================================

-- Insert Pengguna Utama (Ayah)
INSERT INTO master.users (id, email, phone, password_hash, subscription_status, subscription_end_date, parent_verified)
VALUES (
    'u1111111-1111-4111-a111-111111111111',
    'budi.ayah@gmail.com',
    '081234567890',
    '$2a$12$e8...hash_password_disini...', -- Simulasi hash bcrypt
    'active',
    NOW() + INTERVAL '30 days',
    TRUE
);

-- Insert 3 Profil (Multi-Persona)
INSERT INTO master.user_profiles (id, user_id, profile_name, age_group, pin_security)
VALUES 
    ('p0000001-adult', 'u1111111-1111-4111-a111-111111111111', 'Budi (Ayah)', 'adult', '1234'),
    ('p0000002-child', 'u1111111-1111-4111-a111-111111111111', 'Dika (Anak SD)', 'child', NULL),
    ('p0000003-senior', 'u1111111-1111-4111-a111-111111111111', 'Nenek Siti', 'senior', '9999');

-- Insert Riwayat Pembayaran Langganan
INSERT INTO master.billing_history (user_id, amount, payment_method, payment_status)
VALUES ('u1111111-1111-4111-a111-111111111111', 15000.00, 'gopay', 'success');

-- Insert Perangkat HP Ayah
INSERT INTO master.user_devices (id, user_id, device_unique_id, device_name, os_platform, os_version, app_version)
VALUES (
    'd9999999-dev1',
    'u1111111-1111-4111-a111-111111111111',
    'android-imei-88339922',
    'Samsung Galaxy A53',
    'Android',
    '14.0',
    '1.0.2-rust'
);

-- Insert Riwayat Login
INSERT INTO master.login_history (user_id, device_id, ip_address, connection_type, location_city, status)
VALUES ('u1111111-1111-4111-a111-111111111111', 'd9999999-dev1', '114.125.20.5', 'WiFi', 'Jakarta Selatan', 'success');


-- =================================================================
-- 2. DATA USER_DATA (Transaksi, Obat, Tugas, Jadwal, GPS)
-- =================================================================

-- A. Transaksi Keuangan (Hasil Scan Struk)
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, amount, transaction_date, merchant_name, description, image_url, raw_ocr_text)
VALUES 
    ('u1111111-1111-4111-a111-111111111111', 'p0000001-adult', 'expense', 'Makanan', 145000.00, NOW() - INTERVAL '2 hours', 'Super Indo Kemang', 'Belanja sayur & buah mingguan', 'https://storage.internal/bills/bill_01.jpg', 'SUPER INDO KEMANG TOTAL 145.000 TUNAI'),
    ('u1111111-1111-4111-a111-111111111111', 'p0000001-adult', 'bill', 'Listrik', 350000.00, NOW() - INTERVAL '1 day', 'PLN Mobile', 'Token listrik prabayar', 'https://storage.internal/bills/pln_01.jpg', 'STRUK PLN 350.000 TOKEN 8821992'),
    ('u1111111-1111-4111-a111-111111111111', 'p0000001-adult', 'income', 'Gaji', 8500000.00, NOW() - INTERVAL '5 days', 'PT. Teknologi Maju', 'Gaji bulanan Desember', NULL, NULL);

-- B. To-Do List (Tugas Ayah)
INSERT INTO user_data.todo_tasks (profile_id, task_title, category, priority, due_date, reminder_at, is_completed)
VALUES 
    ('p0000001-adult', 'Perpanjang STNK Motor', 'Pribadi', 'HIGH', NOW() + INTERVAL '3 days', NOW() + INTERVAL '2 days', FALSE),
    ('p0000001-adult', 'Beli stok obat Nenek Siti', 'Keluarga', 'MEDIUM', NOW() + INTERVAL '1 day', NOW() + INTERVAL '12 hours', FALSE);

-- C. Jadwal Obat (Nenek Siti)
INSERT INTO user_data.medications (profile_id, medication_name, dosage_instructions, remaining_stock, low_stock_alert_at, schedule_times, repeat_days)
VALUES 
    ('p0000003-senior', 'Amlodipine 5mg', '1 tablet setelah sarapan, untuk darah tinggi', 8, 3, '08:00', 'ALL'),
    ('p0000003-senior', 'Metformin 500mg', '1 tablet saat makan malam', 14, 5, '19:00', 'ALL');

-- Log Riwayat Minum Obat Nenek Pagi Ini
INSERT INTO user_data.medication_logs (medication_id, profile_id, scheduled_time, taken_time, status)
VALUES 
    ((SELECT id FROM user_data.medications WHERE medication_name LIKE 'Amlodipine%'), 'p0000003-senior', CURRENT_DATE + INTERVAL '8 hours', CURRENT_DATE + INTERVAL '8 hours 5 minutes', 'taken');

-- D. Jadwal Sekolah & Aktivitas (Dika - Anak SD)
INSERT INTO user_data.child_schedules (profile_id, day_of_week, start_time, end_time, activity_name, activity_type, notes, is_completed)
VALUES 
    ('p0000002-child', 'MONDAY', '07:00', '08:30', 'Upacara Bendera', 'school', 'Wajib pakai topi & dasi merah putih', TRUE),
    ('p0000002-child', 'MONDAY', '08:30', '10:00', 'Matematika', 'school', 'Bawa buku PR halaman 15', TRUE),
    ('p0000002-child', 'MONDAY', '14:00', '15:30', 'Les Renang', 'routine', 'Bawa baju ganti & handuk', FALSE);

-- E. Lokasi GPS & Zona Aman (Dika)
INSERT INTO user_data.safe_zones (user_id, profile_id, zone_name, latitude, longitude, radius_meters)
VALUES ('u1111111-1111-4111-a111-111111111111', 'p0000002-child', 'SD Negeri 01 Jakarta', -6.200000, 106.816666, 150);

-- Posisi GPS Dika Saat Ini (Berada di dalam area sekolah)
INSERT INTO user_data.user_locations (profile_id, latitude, longitude, battery_level, accuracy)
VALUES ('p0000002-child', -6.200100, 106.816700, 84, 5.2);

-- F. Status Sinkronisasi Terakhir HP Ayah
INSERT INTO user_data.sync_status (user_id, device_id, last_successful_sync, records_synced_count, last_connection_type)
VALUES ('u1111111-1111-4111-a111-111111111111', 'd9999999-dev1', NOW() - INTERVAL '10 minutes', 12, 'WiFi');

-- G. Telemetri Penggunaan Aplikasi
INSERT INTO user_data.app_telemetry (user_id, profile_id, device_id, event_name, event_category, duration_seconds, network_status)
VALUES 
    ('u1111111-1111-4111-a111-111111111111', 'p0000001-adult', 'd9999999-dev1', 'scan_receipt', 'finance', 45, 'online'),
    ('u1111111-1111-4111-a111-111111111111', 'p0000002-child', 'd9999999-dev1', 'ai_tutor_voice',