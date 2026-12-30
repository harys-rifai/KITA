CREATE TABLE IF NOT EXISTS user_data.family_requests (
    id SERIAL PRIMARY KEY,
    client_id VARCHAR(100) UNIQUE,
    user_id INTEGER NOT NULL REFERENCES master.users(id) ON DELETE CASCADE,
    profile_id INTEGER NOT NULL REFERENCES master.user_profiles(id) ON DELETE CASCADE,
    medication_id INTEGER REFERENCES user_data.medications(id) ON DELETE SET NULL,
    request_type VARCHAR(40) NOT NULL CHECK (request_type = 'medication_refill'),
    title VARCHAR(255) NOT NULL,
    details TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'handled', 'rejected')),
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_family_requests_user_status
    ON user_data.family_requests (user_id, status, created_at DESC);
