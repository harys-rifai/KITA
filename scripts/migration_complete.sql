-- migration_complete: missing tables/views referenced by backend code
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS parent_user_id uuid REFERENCES master.users(id) ON DELETE CASCADE;

-- tables
CREATE TABLE IF NOT EXISTS master.apps_versions (
    id SERIAL PRIMARY KEY,
    version VARCHAR(50) NOT NULL,
    release_date DATE,
    features TEXT,
    status VARCHAR(20) DEFAULT 'active'
);
CREATE TABLE IF NOT EXISTS master.backend_versions (
    id SERIAL PRIMARY KEY,
    version VARCHAR(50) NOT NULL,
    release_date DATE,
    features TEXT,
    status VARCHAR(20) DEFAULT 'active'
);
CREATE TABLE IF NOT EXISTS master.notify_issue (
    id SERIAL PRIMARY KEY,
    title VARCHAR(200) NOT NULL,
    message TEXT,
    level VARCHAR(20) DEFAULT 'info',
    is_read BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ DEFAULT now()
);
CREATE TABLE IF NOT EXISTS master.app_config (
    id SERIAL PRIMARY KEY,
    config_key VARCHAR(100) UNIQUE NOT NULL,
    config_value TEXT
);

-- views
CREATE OR REPLACE VIEW user_data.view_monthly_finance_report AS
SELECT user_id,
       date_trunc('month', transaction_time)::date AS report_month,
       COALESCE(SUM(CASE WHEN payment_status='success' AND amount>0 THEN amount ELSE 0 END),0) AS total_income,
       COALESCE(SUM(CASE WHEN payment_status='success' AND amount<0 THEN -amount ELSE 0 END),0) AS total_expense,
       COALESCE(SUM(CASE WHEN payment_status='success' THEN amount ELSE 0 END),0) AS net_balance
FROM master.billing_history
GROUP BY user_id, date_trunc('month', transaction_time);

CREATE OR REPLACE VIEW user_data.view_senior_medication_compliance AS
SELECT p.profile_name,
       COUNT(*) AS total_scheduled,
       COUNT(*) FILTER (WHERE ml.status='taken') AS total_taken,
       ROUND(100.0 * COUNT(*) FILTER (WHERE ml.status='taken') / NULLIF(COUNT(*),0), 2) AS compliance_percentage
FROM user_data.medications m
JOIN master.user_profiles p ON m.profile_id = p.id
LEFT JOIN user_data.medication_logs ml ON ml.medication_id = m.id
WHERE p.age_group = 'senior'
GROUP BY p.profile_name;

CREATE OR REPLACE VIEW user_data.view_child_activity_score AS
SELECT p.profile_name,
       COUNT(cs.id) AS total_tasks,
       COUNT(*) FILTER (WHERE cs.is_completed) AS completed_tasks,
       COUNT(*) FILTER (WHERE cs.is_completed) AS total_points_earned
FROM master.user_profiles p
LEFT JOIN user_data.child_schedules cs ON cs.profile_id = p.id
WHERE p.age_group = 'child'
GROUP BY p.profile_name;

CREATE OR REPLACE VIEW master.view_admin_mrr_report AS
SELECT date_trunc('month', transaction_time)::date AS billing_month,
       COUNT(DISTINCT user_id) AS total_subscribers,
       COALESCE(SUM(amount),0) AS total_revenue_idr,
       payment_method
FROM master.billing_history
WHERE payment_status='success'
GROUP BY date_trunc('month', transaction_time), payment_method;