-- migration_v4: username support + email nullable untuk login via username
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS username varchar(100);
ALTER TABLE master.users ALTER COLUMN email DROP NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS users_username_key ON master.users (username) WHERE username IS NOT NULL;
