-- migration_v6: financial plans per user/profile/category/month
CREATE TABLE IF NOT EXISTS user_data.finance_plans (
  id serial PRIMARY KEY,
  user_id integer NOT NULL REFERENCES master.users(id) ON DELETE CASCADE,
  profile_id integer REFERENCES master.user_profiles(id) ON DELETE CASCADE,
  category varchar(100) NOT NULL,
  planned_amount numeric NOT NULL,
  period_month date,
  is_active boolean DEFAULT true,
  notes text,
  created_at timestamp without time zone DEFAULT now(),
  updated_at timestamp without time zone DEFAULT now()
);
CREATE INDEX IF NOT EXISTS finance_plans_user_idx ON user_data.finance_plans (user_id);
CREATE INDEX IF NOT EXISTS finance_plans_profile_idx ON user_data.finance_plans (profile_id);
