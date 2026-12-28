-- migration_v7: hierarchical users — parent manages member users
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS parent_user_id integer REFERENCES master.users(id) ON DELETE CASCADE;
ALTER TABLE master.users ADD COLUMN IF NOT EXISTS member_role varchar(20); -- child|senior|adult|NULL=primary
CREATE INDEX IF NOT EXISTS users_parent_idx ON master.users (parent_user_id);
ALTER TABLE master.user_profiles ADD COLUMN IF NOT EXISTS linked_user_id integer REFERENCES master.users(id) ON DELETE SET NULL;
