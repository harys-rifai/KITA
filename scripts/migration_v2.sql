-- =================================================================
-- KITA migration v2: UX columns, idempotency, reporting views
-- =================================================================

-- 1. UX columns (user_experiance.md): voice memo + capture location
ALTER TABLE user_data.transactions
    ADD COLUMN IF NOT EXISTS voice_memo_url TEXT,
    ADD COLUMN IF NOT EXISTS capture_latitude DOUBLE PRECISION,
    ADD COLUMN IF NOT EXISTS capture_longitude DOUBLE PRECISION,
    ADD COLUMN IF NOT EXISTS client_id VARCHAR(64);          -- idempotency key from offline client

CREATE UNIQUE INDEX IF NOT EXISTS idx_tx_client_id
    ON user_data.transactions(client_id) WHERE client_id IS NOT NULL;

-- version/last_modified_at for conflict resolution (regis.md)
ALTER TABLE user_data.transactions
    ADD COLUMN IF NOT EXISTS version INTEGER NOT NULL DEFAULT 1,
    ADD COLUMN IF NOT EXISTS last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP;

-- 2. Admin reporting views (plan2.md)
CREATE OR REPLACE VIEW master.view_admin_system_health AS
SELECT
    d.os_platform,
    COUNT(DISTINCT s.user_id) AS active_syncing_users,
    COALESCE(AVG(s.records_synced_count), 0) AS avg_records_per_sync,
    s.last_connection_type
FROM user_data.sync_status s
JOIN master.user_devices d ON s.device_id = d.id
GROUP BY d.os_platform, s.last_connection_type;

CREATE OR REPLACE VIEW master.view_admin_feature_popularity AS
SELECT
    event_name,
    event_category,
    COUNT(id) AS total_times_used,
    COALESCE(AVG(duration_seconds), 0) AS avg_usage_duration_sec
FROM user_data.app_telemetry
GROUP BY event_name, event_category
ORDER BY total_times_used DESC;
