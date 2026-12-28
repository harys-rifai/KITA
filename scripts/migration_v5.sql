-- migration_v5: settings/rules per profil (parent-managed permissions)
ALTER TABLE master.user_profiles ADD COLUMN IF NOT EXISTS settings jsonb DEFAULT '{}'::jsonb;
