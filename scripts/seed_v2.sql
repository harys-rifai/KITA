-- =================================================================
-- KITA seed v2: fill empty tables for demo family (Keluarga Pak Budi)
-- Uses existing user_id=41 (h4rysrifai@gmail.com) & user_id=42 (admin)
-- =================================================================

-- Profiles for users that don't have one yet
INSERT INTO master.user_profiles (user_id, profile_name, age_group, pin_security)
SELECT 41, 'Budi (Ayah)', 'adult', '1234'
WHERE NOT EXISTS (SELECT 1 FROM master.user_profiles WHERE user_id=41 AND profile_name='Budi (Ayah)');
INSERT INTO master.user_profiles (user_id, profile_name, age_group)
SELECT 41, 'Dika (Anak SD)', 'child'
WHERE NOT EXISTS (SELECT 1 FROM master.user_profiles WHERE user_id=41 AND profile_name='Dika (Anak SD)');
INSERT INTO master.user_profiles (user_id, profile_name, age_group, pin_security)
SELECT 41, 'Nenek Siti', 'senior', '9999'
WHERE NOT EXISTS (SELECT 1 FROM master.user_profiles WHERE user_id=41 AND profile_name='Nenek Siti');
INSERT INTO master.user_profiles (user_id, profile_name, age_group)
SELECT 42, 'Admin Demo', 'adult'
WHERE NOT EXISTS (SELECT 1 FROM master.user_profiles WHERE user_id=42);

-- Devices for user 41/42 if missing
INSERT INTO master.user_devices (user_id, device_unique_id, device_name, os_platform, os_version, app_version)
SELECT 41, 'android-imei-88339922', 'Samsung Galaxy A53', 'Android', '14.0', '1.0.2-rust'
WHERE NOT EXISTS (SELECT 1 FROM master.user_devices WHERE user_id=41 AND device_unique_id='android-imei-88339922');
INSERT INTO master.user_devices (user_id, device_unique_id, device_name, os_platform, os_version, app_version)
SELECT 42, 'web-admin-001', 'Admin Web Dashboard', 'WebAssembly', '1.0.0', '1.0.0'
WHERE NOT EXISTS (SELECT 1 FROM master.user_devices WHERE user_id=42);

-- Medications (Nenek Siti)
INSERT INTO user_data.medications (profile_id, medication_name, dosage_instructions, remaining_stock, low_stock_alert_at, schedule_times, repeat_days, is_active)
SELECT p.id, 'Amlodipine 5mg', '1 tablet setelah sarapan, untuk darah tinggi', 8, 3, '08:00', 'ALL', TRUE
FROM master.user_profiles p WHERE p.profile_name='Nenek Siti' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.medications m WHERE m.medication_name='Amlodipine 5mg');
INSERT INTO user_data.medications (profile_id, medication_name, dosage_instructions, remaining_stock, low_stock_alert_at, schedule_times, repeat_days, is_active)
SELECT p.id, 'Metformin 500mg', '1 tablet saat makan malam', 14, 5, '19:00', 'ALL', TRUE
FROM master.user_profiles p WHERE p.profile_name='Nenek Siti' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.medications m WHERE m.medication_name='Metformin 500mg');
INSERT INTO user_data.medications (profile_id, medication_name, dosage_instructions, remaining_stock, low_stock_alert_at, schedule_times, repeat_days, is_active)
SELECT p.id, 'Paracetamol 500mg', '1 tablet jika demam/nyeri', 4, 3, '08:00,20:00', 'ALL', TRUE
FROM master.user_profiles p WHERE p.profile_name='Nenek Siti' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.medications m WHERE m.medication_name='Paracetamol 500mg');

-- Medication logs (mixed taken/missed)
INSERT INTO user_data.medication_logs (medication_id, profile_id, scheduled_time, taken_time, status)
SELECT m.id, m.profile_id, date_trunc('day', NOW()) + INTERVAL '8 hours', date_trunc('day', NOW()) + INTERVAL '8 hours 5 minutes', 'taken'
FROM user_data.medications m WHERE m.medication_name='Amlodipine 5mg'
  AND NOT EXISTS (SELECT 1 FROM user_data.medication_logs l WHERE l.medication_id=m.id AND l.scheduled_time::date = CURRENT_DATE);
INSERT INTO user_data.medication_logs (medication_id, profile_id, scheduled_time, taken_time, status)
SELECT m.id, m.profile_id, date_trunc('day', NOW()) - INTERVAL '1 day' + INTERVAL '8 hours', NULL, 'missed'
FROM user_data.medications m WHERE m.medication_name='Amlodipine 5mg'
  AND NOT EXISTS (SELECT 1 FROM user_data.medication_logs l WHERE l.medication_id=m.id AND l.scheduled_time::date = CURRENT_DATE - 1);
INSERT INTO user_data.medication_logs (medication_id, profile_id, scheduled_time, taken_time, status)
SELECT m.id, m.profile_id, date_trunc('day', NOW()) - INTERVAL '1 day' + INTERVAL '19 hours', date_trunc('day', NOW()) - INTERVAL '1 day' + INTERVAL '19 hours 10 minutes', 'taken'
FROM user_data.medications m WHERE m.medication_name='Metformin 500mg'
  AND NOT EXISTS (SELECT 1 FROM user_data.medication_logs l WHERE l.medication_id=m.id AND l.scheduled_time::date = CURRENT_DATE - 1);

-- Child schedules (Dika)
INSERT INTO user_data.child_schedules (profile_id, day_of_week, start_time, end_time, activity_name, activity_type, notes, is_completed)
SELECT p.id, 'MONDAY', '07:00', '08:30', 'Upacara Bendera', 'school', 'Wajib pakai topi & dasi merah putih', TRUE
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.child_schedules s WHERE s.activity_name='Upacara Bendera' AND s.profile_id=p.id);
INSERT INTO user_data.child_schedules (profile_id, day_of_week, start_time, end_time, activity_name, activity_type, notes, is_completed)
SELECT p.id, 'MONDAY', '08:30', '10:00', 'Matematika', 'school', 'Bawa buku PR halaman 15', TRUE
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.child_schedules s WHERE s.activity_name='Matematika' AND s.profile_id=p.id);
INSERT INTO user_data.child_schedules (profile_id, day_of_week, start_time, end_time, activity_name, activity_type, notes, is_completed)
SELECT p.id, 'MONDAY', '14:00', '15:30', 'Les Renang', 'routine', 'Bawa baju ganti & handuk', FALSE
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.child_schedules s WHERE s.activity_name='Les Renang' AND s.profile_id=p.id);
INSERT INTO user_data.child_schedules (profile_id, day_of_week, start_time, end_time, activity_name, activity_type, notes, is_completed)
SELECT p.id, 'TUESDAY', '15:30', '17:00', 'PR Bahasa Indonesia', 'school', 'Esai 1 halaman', FALSE
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.child_schedules s WHERE s.activity_name='PR Bahasa Indonesia' AND s.profile_id=p.id);

-- Todo tasks
INSERT INTO user_data.todo_tasks (profile_id, task_title, category, priority, due_date, reminder_at, is_completed)
SELECT p.id, 'Perpanjang STNK Motor', 'Pribadi', 'HIGH', NOW() + INTERVAL '3 days', NOW() + INTERVAL '2 days', FALSE
FROM master.user_profiles p WHERE p.profile_name='Budi (Ayah)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.todo_tasks t WHERE t.task_title='Perpanjang STNK Motor');
INSERT INTO user_data.todo_tasks (profile_id, task_title, category, priority, due_date, reminder_at, is_completed)
SELECT p.id, 'Beli stok obat Nenek Siti', 'Keluarga', 'MEDIUM', NOW() + INTERVAL '1 day', NOW() + INTERVAL '12 hours', FALSE
FROM master.user_profiles p WHERE p.profile_name='Budi (Ayah)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.todo_tasks t WHERE t.task_title='Beli stok obat Nenek Siti');
INSERT INTO user_data.todo_tasks (profile_id, task_title, category, priority, due_date, is_completed)
SELECT p.id, 'Baca 20 menit cerita', 'Belajar', 'LOW', NOW() + INTERVAL '1 day', FALSE
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.todo_tasks t WHERE t.task_title='Baca 20 menit cerita');

-- Safe zones
INSERT INTO user_data.safe_zones (user_id, profile_id, zone_name, latitude, longitude, radius_meters)
SELECT 41, p.id, 'SD Negeri 01 Jakarta', -6.200000, 106.816666, 150
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.safe_zones z WHERE z.zone_name='SD Negeri 01 Jakarta');
INSERT INTO user_data.safe_zones (user_id, profile_id, zone_name, latitude, longitude, radius_meters)
SELECT 41, p.id, 'Rumah', -6.208763, 106.845599, 200
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.safe_zones z WHERE z.zone_name='Rumah');

-- Reminders
INSERT INTO user_data.reminders (profile_id, title, reminder_time, repeat_days, is_active)
SELECT p.id, 'Minum Amlodipine', '08:00', 'ALL', TRUE
FROM master.user_profiles p WHERE p.profile_name='Nenek Siti' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.reminders r WHERE r.title='Minum Amlodipine');
INSERT INTO user_data.reminders (profile_id, title, reminder_time, repeat_days, is_active)
SELECT p.id, 'Minum Metformin', '19:00', 'ALL', TRUE
FROM master.user_profiles p WHERE p.profile_name='Nenek Siti' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.reminders r WHERE r.title='Minum Metformin');
INSERT INTO user_data.reminders (profile_id, title, reminder_time, repeat_days, is_active)
SELECT p.id, 'Belajar Matematika', '16:00', 'MON,TUE,WED,THU,FRI', TRUE
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.reminders r WHERE r.title='Belajar Matematika');

-- Locations (child inside school zone + history)
INSERT INTO user_data.user_locations (profile_id, latitude, longitude, battery_level, accuracy, captured_at)
SELECT p.id, -6.200100 + (random()*0.0004), 106.816700 + (random()*0.0004), 70 + floor(random()*30)::int, 5.0, NOW() - (g || ' minutes')::interval
FROM master.user_profiles p, generate_series(0, 20) g
WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.user_locations l WHERE l.profile_id=p.id);
INSERT INTO user_data.user_locations (profile_id, latitude, longitude, battery_level, accuracy, captured_at)
SELECT p.id, -6.199800, 106.817200, 88, 4.8, NOW() - INTERVAL '2 hours'
FROM master.user_profiles p WHERE p.profile_name='Dika (Anak SD)' AND p.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.user_locations l WHERE l.profile_id=p.id AND l.captured_at < NOW() - INTERVAL '1 hour');

-- Sync status
INSERT INTO user_data.sync_status (user_id, device_id, last_successful_sync, records_synced_count, last_connection_type)
SELECT 41, d.id, NOW() - INTERVAL '10 minutes', 12, 'WiFi'
FROM master.user_devices d WHERE d.user_id=41
  AND NOT EXISTS (SELECT 1 FROM user_data.sync_status s WHERE s.device_id=d.id);
INSERT INTO user_data.sync_status (user_id, device_id, last_successful_sync, records_synced_count, last_connection_type, last_error_message)
SELECT 42, d.id, NOW() - INTERVAL '2 days', 340, '4G/Cellular', 'timeout pada batch ke-3'
FROM master.user_devices d WHERE d.user_id=42
  AND NOT EXISTS (SELECT 1 FROM user_data.sync_status s WHERE s.device_id=d.id);

-- Login history
INSERT INTO master.login_history (user_id, device_id, ip_address, connection_type, location_city, status, login_time)
SELECT 41, d.id, '114.125.20.5', 'WiFi', 'Jakarta Selatan', 'success', NOW() - INTERVAL '30 minutes'
FROM master.user_devices d WHERE d.user_id=41 LIMIT 1;
INSERT INTO master.login_history (user_id, device_id, ip_address, connection_type, location_city, status, login_time)
SELECT 41, d.id, '10.20.30.40', '4G/Cellular', 'Jakarta Selatan', 'success', NOW() - INTERVAL '1 day'
FROM master.user_devices d WHERE d.user_id=41 LIMIT 1;
INSERT INTO master.login_history (user_id, device_id, ip_address, connection_type, location_city, status, login_time)
SELECT 42, NULL, '127.0.0.1', 'WiFi', 'Localhost', 'success', NOW() - INTERVAL '3 hours';

-- Billing extra
INSERT INTO master.billing_history (user_id, amount, payment_method, payment_status, transaction_time)
SELECT 41, 15000.00, 'qris', 'success', NOW() - INTERVAL '7 days'
WHERE NOT EXISTS (SELECT 1 FROM master.billing_history WHERE user_id=41 AND transaction_time::date = CURRENT_DATE - 7);
INSERT INTO master.billing_history (user_id, amount, payment_method, payment_status, transaction_time)
SELECT 41, 15000.00, 'gopay', 'success', NOW() - INTERVAL '37 days'
WHERE NOT EXISTS (SELECT 1 FROM master.billing_history WHERE user_id=41 AND transaction_time::date = CURRENT_DATE - 37);
