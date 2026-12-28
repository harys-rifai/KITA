-- seed_v4: data uji kaya untuk keluarga user 41 (h4rysrifai@gmail.com)
-- Profil: 42=Dika(child), 43=Nenek Siti(senior), 52=Anak Budi(child), 53=Eyah(senior), 55=Member Bio(adult)
-- Member users: 51=anak_budi_41, 52=eyah, 54=memberbio

BEGIN;

-- ============ 1. BIODATA users ============
UPDATE master.users SET birth_date='1988-03-12', gender='Laki-laki', occupation='Karyawan Swasta', religion='Islam', address='Jl. Kenanga No. 5, Jakarta Selatan', emergency_contact='081234567890' WHERE id=41;
UPDATE master.users SET birth_date='2012-07-04', gender='Laki-laki', occupation='Pelajar SD', religion='Islam', address='Jl. Kenanga No. 5' WHERE id=51;
UPDATE master.users SET birth_date='1965-01-20', gender='Perempuan', occupation='Pensiunan', religion='Kristen', address='Jl. Kenanga No. 5' WHERE id=52;
UPDATE master.users SET birth_date='1995-11-30', gender='Perempuan', occupation='Ibu Rumah Tangga', religion='Kristen', address='Jl. Kenanga No. 5' WHERE id=54;

-- ============ 2. TRANSAKSI 3 BULAN (Akun + per profil) ============
-- Gaji bulanan akun
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date, description) VALUES
 (41,NULL,'income','Gaji','PT Maju Jaya',15000000,'2026-10-01 09:00','Gaji pokok Oktober'),
 (41,NULL,'income','Gaji','PT Maju Jaya',15000000,'2026-11-01 09:00','Gaji pokok November'),
 (41,NULL,'income','Gaji','PT Maju Jaya',15000000,'2026-12-01 09:00','Gaji pokok Desember'),
 (41,NULL,'income','Freelance','ProyekWebsite.id',2500000,'2026-11-15 14:00','Project website klien'),
 (41,NULL,'income','Investasi','Dividen Saham',750000,'2026-12-10 10:00','Dividen Q4');

-- Tagihan rutin akun
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date) VALUES
 (41,NULL,'bill','Listrik','PLN',450000,'2026-10-05 10:00'),
 (41,NULL,'bill','Listrik','PLN',480000,'2026-11-05 10:00'),
 (41,NULL,'bill','Listrik','PLN',510000,'2026-12-05 10:00'),
 (41,NULL,'bill','Internet','Biznet',350000,'2026-10-03 08:00'),
 (41,NULL,'bill','Internet','Biznet',350000,'2026-11-03 08:00'),
 (41,NULL,'bill','Internet','Biznet',350000,'2026-12-03 08:00'),
 (41,NULL,'bill','BPJS','BPJS Kesehatan',100000,'2026-10-10 09:00'),
 (41,NULL,'bill','BPJS','BPJS Kesehatan',100000,'2026-11-10 09:00'),
 (41,NULL,'bill','BPJS','BPJS Kesehatan',100000,'2026-12-10 09:00'),
 (41,NULL,'bill','Sekolah','SPP SD Budi',1500000,'2026-10-01 08:00'),
 (41,NULL,'bill','Sekolah','SPP SD Budi',1500000,'2026-11-01 08:00'),
 (41,NULL,'bill','Sekolah','SPP SD Budi',1500000,'2026-12-01 08:00');

-- Belanja groceries & makan (generate 10 hari acak per bulan)
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date)
SELECT 41,NULL,'expense',
  (ARRAY['Belanja','Makanan','Transport','Belanja','Makanan'])[1+floor(random()*5)],
  (ARRAY['Indomaret','Alfamart','Pasar Tradisional','Superindo','Warung Bu Sari','Kafe Senja'])[1+floor(random()*6)],
  round((80000+random()*400000)/1000)*1000,
  (('2026-10-01'::date + floor(random()*89)::int) + interval '10 hours' + floor(random()*8) * interval '1 hour')
FROM generate_series(1,25);
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date)
SELECT 41,NULL,'expense',
  (ARRAY['Belanja','Makanan','Transport','Belanja','Makanan'])[1+floor(random()*5)],
  (ARRAY['Indomaret','Alfamart','Pasar Tradisional','Superindo','Warung Bu Sari','Kafe Senja'])[1+floor(random()*6)],
  round((80000+random()*400000)/1000)*1000,
  (('2026-11-01'::date + floor(random()*89)::int) + interval '10 hours' + floor(random()*8) * interval '1 hour')
FROM generate_series(1,25);
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date)
SELECT 41,NULL,'expense',
  (ARRAY['Belanja','Makanan','Transport','Belanja','Makanan'])[1+floor(random()*5)],
  (ARRAY['Indomaret','Alfamart','Pasar Tradisional','Superindo','Warung Bu Sari','Kafe Senja'])[1+floor(random()*6)],
  round((80000+random()*400000)/1000)*1000,
  (('2026-12-01'::date + floor(random()*27)::int) + interval '10 hours' + floor(random()*8) * interval '1 hour')
FROM generate_series(1,12);

-- Uang saku anak (profile 42 & 52): income mingguan + belanja kecil
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date)
SELECT 41,pid,'income','Uang Saku','Orang Tua',50000,
  ('2026-10-05'::date + (i*7))::timestamp
FROM generate_series(0,11) i, (VALUES (42),(52)) v(pid);
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date)
SELECT 41,pid,'expense','Jajan','Kantin Sekolah',round((5000+random()*30000)/100)*100,
  ('2026-10-06'::date + floor(random()*80)::int)::timestamp + interval '11 hours'
FROM generate_series(1,15),(VALUES (42),(52)) v(pid);

-- Pensiun & belanja lansia (profile 43 & 53)
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date) VALUES
 (41,43,'income','Pensiun','PT Taspen',3500000,'2026-10-25 09:00'),
 (41,43,'income','Pensiun','PT Taspen',3500000,'2026-11-25 09:00'),
 (41,43,'income','Pensiun','PT Taspen',3500000,'2026-12-25 09:00'),
 (41,53,'income','Pensiun','PT Taspen',3200000,'2026-10-25 09:00'),
 (41,53,'income','Pensiun','PT Taspen',3200000,'2026-11-25 09:00'),
 (41,53,'income','Pensiun','PT Taspen',3200000,'2026-12-25 09:00'),
 (41,43,'expense','Kesehatan','Apotek K24',85000,'2026-10-12 15:00'),
 (41,43,'expense','Kesehatan','Apotek K24',120000,'2026-11-08 15:00'),
 (41,53,'expense','Kesehatan','Apotek K24',95000,'2026-11-20 15:00'),
 (41,53,'expense','Makanan','Warung Pak Harto',45000,'2026-12-05 12:00'),
 (41,43,'expense','Makanan','Warung Bu Sari',60000,'2026-12-10 12:00');

-- Member Bio (profile 55): freelance + belanja
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date) VALUES
 (41,55,'income','Freelance','Klien PT Sejahtera',1800000,'2026-10-20 13:00'),
 (41,55,'income','Freelance','Klien PT Sejahtera',1800000,'2026-11-20 13:00'),
 (41,55,'income','Freelance','Desain Logo UKM',500000,'2026-12-05 10:00'),
 (41,55,'expense','Belanja','Decathlon',350000,'2026-10-18 16:00'),
 (41,55,'expense','Makanan','Kafe Senja',85000,'2026-11-22 19:00'),
 (41,55,'expense','Transport','Grab',42000,'2026-12-08 08:00');

-- Struk OCR sample (raw_ocr_text)
INSERT INTO user_data.transactions (user_id, profile_id, transaction_type, category, merchant_name, amount, transaction_date, raw_ocr_text, image_url) VALUES
 (41,NULL,'receipt','Belanja','Indomaret',45000,'2026-12-15 18:30','SUPER INDIKASI
INDOMARET MARGONDA
TOTAL BELANJA : 45.000
PPN 11% : 4.091
TOTAL : 49.091','/uploads/struk-001.jpg'),
 (41,42,'receipt','Jajan','Kantin SD',25000,'2026-12-16 10:15','KANTIN SD BUDI
Nasi + Ayam : 20.000
Es Teh : 5.000
TOTAL : 25.000',NULL);

-- ============ 3. OBAT & JADWAL MINUM ============
INSERT INTO user_data.medications (profile_id, medication_name, dosage_instructions, schedule_times, repeat_days, remaining_stock, is_active, start_date) VALUES
 (43,'Amlodipine 5mg','1 tablet setelah sarapan','08:00','EVERYDAY',8,true,'2026-01-01'),
 (43,'Metformin 500mg','1 tablet saat makan malam','19:00','EVERYDAY',14,true,'2026-01-01'),
 (43,'Paracetamol 500mg','1 tablet jika demam/nyeri','08:00,20:00','PRN',4,true,'2026-01-01'),
 (53,'Vitamin C 1000mg','1 tablet setelah sarapan','08:00','EVERYDAY',20,true,'2026-01-01'),
 (53,'Loratadine 10mg','1 tablet jika alergi','08:00','PRN',15,true,'2026-01-01'),
 (55,'Vitamin D3','1 kapsul pagi hari','08:00','EVERYDAY',30,true,'2026-06-01');

-- Log minum 3 hari terakhir (campuran taken/missed/scheduled)
INSERT INTO user_data.medication_logs (medication_id, profile_id, scheduled_time, taken_time, status, notes)
SELECT m.id, m.profile_id,
  (CURRENT_DATE - d.day + m_time.tm)::timestamp,
  CASE WHEN rr.r<0.8 THEN (CURRENT_DATE - d.day + m_time.tm + interval '5 minutes')::timestamp ELSE NULL END,
  CASE WHEN d.day = 0 AND m_time.tm > CURRENT_TIME::time THEN 'scheduled'
       WHEN rr.r<0.8 THEN 'taken' ELSE 'missed' END,
  NULL
FROM user_data.medications m
JOIN (VALUES ('08:00'::time),('19:00'::time),('20:00'::time)) m_time(tm) ON m.schedule_times LIKE '%'||to_char(m_time.tm,'HH24:MI')||'%'
CROSS JOIN generate_series(0,2) d(day)
CROSS JOIN LATERAL (SELECT random() AS r) rr
WHERE m.profile_id IN (43,53,55)
  AND NOT EXISTS (SELECT 1 FROM user_data.medication_logs l WHERE l.medication_id=m.id AND l.scheduled_time::date = CURRENT_DATE - d.day);

-- ============ 4. JADWAL SEKOLAH ANAK ============
INSERT INTO user_data.child_schedules (profile_id, day_of_week, start_time, end_time, activity_name, activity_type, is_completed) VALUES
 (42,'Senin','07:00','12:00','Sekolah SD Negeri 01','sekolah',false),
 (42,'Selasa','07:00','12:00','Sekolah SD Negeri 01','sekolah',false),
 (42,'Rabu','07:00','12:00','Sekolah SD Negeri 01','sekolah',false),
 (42,'Kamis','07:00','12:00','Sekolah SD Negeri 01','sekolah',false),
 (42,'Jumat','07:00','11:00','Sekolah SD Negeri 01','sekolah',false),
 (42,'Sabtu','09:00','11:00','Les Matematika','les',false),
 (42,'Minggu','16:00','18:00','Olahraga Sepak Bola','olahraga',false),
 (52,'Senin','07:00','12:30','Sekolah SD Budi','sekolah',false),
 (52,'Selasa','07:00','12:30','Sekolah SD Budi','sekolah',false),
 (52,'Rabu','07:00','12:30','Sekolah SD Budi','sekolah',false),
 (52,'Kamis','07:00','12:30','Sekolah SD Budi','sekolah',false),
 (52,'Jumat','07:00','11:30','Sekolah SD Budi','sekolah',false),
 (52,'Sabtu','10:00','12:00','Renang','olahraga',false);

-- ============ 5. TODO TASKS ANAK ============
INSERT INTO user_data.todo_tasks (profile_id, task_title, task_description, category, priority, due_date, is_completed) VALUES
 (42,'Baca 20 menit cerita','Buku cerita sebelum tidur','Belajar','LOW',CURRENT_DATE+interval '1 day',false),
 (42,'PR Matematika hal 45-50','Selesaikan PR matematika','Sekolah','HIGH',CURRENT_DATE+interval '2 days',false),
 (42,'Rapikan tas sekolah','Buku & alat tulis rapi','Kebiasaan','MEDIUM',CURRENT_DATE,false),
 (42,'Hafal huruf Hijaiyah','Hafalan hari ini','Belajar','MEDIUM',CURRENT_DATE+interval '3 days',false),
 (52,'Tugas IPS bab 3','Ringkasan datarung','Sekolah','HIGH',CURRENT_DATE+interval '1 day',false),
 (52,'Bantu ibu belanja','Bawa list belanja','Kebiasaan','LOW',CURRENT_DATE,false),
 (52,'Latihan membaca 15 menit','Buku dongeng','Belajar','MEDIUM',CURRENT_DATE+interval '2 days',false);

-- ============ 6. REMINDERS ============
INSERT INTO user_data.reminders (profile_id, title, reminder_time, repeat_days, is_active) VALUES
 (43,'Minum Amlodipine','08:00','EVERYDAY',true),
 (43,'Minum Metformin','19:00','EVERYDAY',true),
 (43,'Cek gula darah','07:00','EVERYDAY',true),
 (53,'Vitamin C pagi','08:00','EVERYDAY',true),
 (52,'Minum obat sebelum tidur','21:00','EVERYDAY',true),
 (55,'Bayar tagihan bulanan','09:00','MONTHLY',true),
 (42,'Bangun & mandi','06:30','MON,TUE,WED,THU,FRI,SAT,SUN',true),
 (42,'Tidur malam','20:30','MON,TUE,WED,THU,FRI,SAT,SUN',true),
 (42,'PR selesai sebelum main','15:00','MON,TUE,WED,THU,FRI',true);

-- ============ 7. LOKASI ANAK (di dalam & luar safe zone) ============
-- Rumah: -6.208763,106.845599 r=200 | Sekolah: -6.2,106.816666 r=150
INSERT INTO user_data.user_locations (profile_id, latitude, longitude, battery_level, accuracy, captured_at)
SELECT 42,
  -6.208763 + (random()-0.5)*0.002,   -- ±100m sekitar rumah
  106.845599 + (random()-0.5)*0.002,
  round(20+random()*80), round(5+random()*20),
  now() - (floor(random()*48)||' hours')::interval
FROM generate_series(1,15);
-- Beberapa titik di sekolah (jauh dari rumah → di luar zone rumah)
INSERT INTO user_data.user_locations (profile_id, latitude, longitude, battery_level, accuracy, captured_at)
SELECT 42,
  -6.2 + (random()-0.5)*0.001,
  106.816666 + (random()-0.5)*0.001,
  round(30+random()*70), round(5+random()*15),
  now() - (floor(random()*48)||' hours')::interval
FROM generate_series(1,8);
-- Anak Budi lokasi
INSERT INTO user_data.user_locations (profile_id, latitude, longitude, battery_level, accuracy, captured_at)
SELECT 52, -6.209 + (random()-0.5)*0.003, 106.846 + (random()-0.5)*0.003,
  round(40+random()*60), round(8+random()*15),
  now() - (floor(random()*48)||' hours')::interval
FROM generate_series(1,10);
-- Safe zone untuk anak Budi & lansia
INSERT INTO user_data.safe_zones (user_id, profile_id, zone_name, latitude, longitude, radius_meters) VALUES
 (41,52,'Rumah Budi',-6.209,106.846,250),
 (41,43,'Rumah Nenek',-6.2088,106.8456,200),
 (41,53,'Rumah Eyah',-6.2088,106.8456,200);

-- ============ 8. FINANCE PLANS ============
INSERT INTO user_data.finance_plans (user_id, profile_id, category, planned_amount, period_month, is_active, notes) VALUES
 (41,NULL,'Makanan',3000000,'2026-12-01',true,'Belanja bulanan keluarga'),
 (41,NULL,'Transport',800000,'2026-12-01',true,'Bensin & ojek'),
 (41,NULL,'Tagihan',2500000,'2026-12-01',true,'Listrik+internet+BPJS+SPP'),
 (41,NULL,'Belanja',1500000,'2026-12-01',true,'Kebutuhan rumah tangga'),
 (41,42,'Uang Saku',500000,'2026-12-01',true,'Allowance mingguan Dika'),
 (41,52,'Uang Saku',500000,'2026-12-01',true,'Allowance mingguan Budi'),
 (41,43,'Kesehatan',500000,'2026-12-01',true,'Obat & kontrol'),
 (41,53,'Kesehatan',400000,'2026-12-01',true,'Obat & kontrol'),
 (41,NULL,'Tabungan',2000000,'2026-12-01',true,'Dana darurat');

-- ============ 9. LOGIN HISTORY & DEVICES ============
INSERT INTO master.login_history (user_id, device_id, ip_address, connection_type, location_city, status, login_time)
SELECT 41, NULL, '192.168.1.'||(10+floor(random()*200))::int,
  (ARRAY['web','android','ios'])[1+floor(random()*3)], 'Jakarta',
  CASE WHEN random()<0.9 THEN 'success' ELSE 'failed' END,
  now() - (floor(random()*168)||' hours')::interval
FROM generate_series(1,30);
INSERT INTO master.user_devices (user_id, device_unique_id, device_name, os_platform, os_version, app_version, is_trusted, last_seen_at) VALUES
 (41,'dev-mac-001','MacBook Air Harys','macOS','15.0','1.0.0',true,now()),
 (41,'dev-ios-001','iPhone Harys','iOS','18.0','1.0.0',true,now()-interval '2 hours'),
 (51,'dev-tab-001','Tablet Anak','Android','14.0','1.0.0',true,now()-interval '5 hours');

-- ============ 10. SYNC STATUS & TELEMETRY ============
INSERT INTO user_data.sync_status (user_id, device_id, last_successful_sync, records_synced_count, last_connection_type, last_error_message) VALUES
 (41,NULL,now()-interval '1 hour',45,'wifi',NULL),
 (41,NULL,now()-interval '2 hours',12,'wifi',NULL),
 (51,NULL,now()-interval '5 hours',5,'wifi',NULL);
INSERT INTO user_data.app_telemetry (user_id, profile_id, device_id, event_name, event_category, duration_seconds, battery_level_at_event, event_time)
SELECT 41, pid, NULL, feat, 'feature_use', (random()*120)::numeric(10,1), (20+random()*80)::numeric(5,1),
  now() - (floor(random()*72)||' hours')::interval
FROM generate_series(1,40), (VALUES (42),(43),(52),(53),(55), (NULL)) v(pid),
 (VALUES ('dashboard'),('transactions'),('medication'),('schedule'),('location'),('finance')) f(feat)
WHERE random()<0.4;

-- ============ 11. BILLING ============
INSERT INTO master.billing_history (user_id, amount, payment_method, payment_status, transaction_time) VALUES
 (41,49000,'QRIS','paid','2026-10-01 10:00'),
 (41,49000,'QRIS','paid','2026-11-01 10:00'),
 (41,49000,'Bank Transfer','paid','2026-12-01 10:00'),
 (54,49000,'QRIS','pending','2026-12-15 10:00');

COMMIT;
