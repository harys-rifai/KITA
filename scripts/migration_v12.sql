-- Add relational constraints for references that were previously stored as bare IDs.
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'todo_tasks_parent_task_id_fkey'
          AND conrelid = 'user_data.todo_tasks'::regclass
    ) THEN
        IF NOT EXISTS (
            SELECT 1 FROM user_data.todo_tasks child
            LEFT JOIN user_data.todo_tasks parent ON parent.id = child.parent_task_id
            WHERE child.parent_task_id IS NOT NULL AND parent.id IS NULL
        ) THEN
            ALTER TABLE user_data.todo_tasks
                ADD CONSTRAINT todo_tasks_parent_task_id_fkey
                FOREIGN KEY (parent_task_id) REFERENCES user_data.todo_tasks(id)
                ON DELETE SET NULL;
        ELSE
            ALTER TABLE user_data.todo_tasks
                ADD CONSTRAINT todo_tasks_parent_task_id_fkey
                FOREIGN KEY (parent_task_id) REFERENCES user_data.todo_tasks(id)
                ON DELETE SET NULL NOT VALID;
        END IF;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'family_events_user_id_fkey'
          AND conrelid = 'user_data.family_events'::regclass
    ) THEN
        IF NOT EXISTS (
            SELECT 1 FROM user_data.family_events event
            LEFT JOIN master.users account ON account.id = event.user_id
            WHERE account.id IS NULL
        ) THEN
            ALTER TABLE user_data.family_events
                ADD CONSTRAINT family_events_user_id_fkey
                FOREIGN KEY (user_id) REFERENCES master.users(id)
                ON DELETE CASCADE;
        ELSE
            ALTER TABLE user_data.family_events
                ADD CONSTRAINT family_events_user_id_fkey
                FOREIGN KEY (user_id) REFERENCES master.users(id)
                ON DELETE CASCADE NOT VALID;
        END IF;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'family_events_profile_id_fkey'
          AND conrelid = 'user_data.family_events'::regclass
    ) THEN
        IF NOT EXISTS (
            SELECT 1 FROM user_data.family_events event
            LEFT JOIN master.user_profiles profile ON profile.id = event.profile_id
            WHERE event.profile_id IS NOT NULL AND profile.id IS NULL
        ) THEN
            ALTER TABLE user_data.family_events
                ADD CONSTRAINT family_events_profile_id_fkey
                FOREIGN KEY (profile_id) REFERENCES master.user_profiles(id)
                ON DELETE SET NULL;
        ELSE
            ALTER TABLE user_data.family_events
                ADD CONSTRAINT family_events_profile_id_fkey
                FOREIGN KEY (profile_id) REFERENCES master.user_profiles(id)
                ON DELETE SET NULL NOT VALID;
        END IF;
    END IF;
END $$;
