-- migration_v10: task bertingkat — todo_tasks.parent_task_id (subtask dari task induk)
ALTER TABLE user_data.todo_tasks ADD COLUMN IF NOT EXISTS parent_task_id INTEGER;
CREATE INDEX IF NOT EXISTS idx_todo_tasks_parent ON user_data.todo_tasks (parent_task_id);
