#!/bin/bash
set -e

# Ensure cargo is on PATH (Windows/MSYS2 environments may not source profiles)
if ! command -v cargo >/dev/null 2>&1; then
    for cargo_path in "$HOME/.cargo/bin" "/c/Users/$USER/.cargo/bin" "/c/Users/cahya/.cargo/bin" "/usr/local/cargo/bin"; do
        if [ -x "$cargo_path/cargo" ]; then
            export PATH="$cargo_path:$PATH"
            break
        fi
    done
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: cargo not found. Install Rust with rustup, then reopen this terminal." >&2
    exit 127
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$SCRIPT_DIR"

# Detect psql
PSQL=""
for psql_path in "/c/Program Files/PostgreSQL/18/bin/psql.exe" "/c/Program Files/PostgreSQL/17/bin/psql.exe" "/c/Program Files/PostgreSQL/16/bin/psql.exe" "/usr/bin/psql"; do
    if [ -x "$psql_path" ]; then
        PSQL="$psql_path"
        break
    fi
done

if [ -z "$PSQL" ]; then
    echo "Error: psql not found. Install PostgreSQL client, then reopen this terminal." >&2
    exit 127
fi

export PGPASSWORD="Password09!"
export DATABASE_URL="postgres://postgres:Password09!@localhost:5006/db_assistant"
export PORT=8080

echo "============================================================"
echo " KITA backend"
echo "------------------------------------------------------------"
echo " Local      : http://localhost:${PORT}"
echo " DB         : ${DATABASE_URL}"
echo " App logs   : stderr (this terminal)"
echo "------------------------------------------------------------"

# Kill stale backend processes
if command -v pkill >/dev/null 2>&1; then
    pkill -f "target/debug/backend" || true
elif command -v taskkill.exe >/dev/null 2>&1; then
    taskkill.exe //F //IM "backend.exe" 2>/dev/null || true
fi
sleep 1

# ---------------------------------------------------------
# Database setup: auto-create database, schema, tables, seed
# ---------------------------------------------------------
echo "============================================================"
echo " Setting up database"
echo "------------------------------------------------------------"

# 1. Auto-create database if it doesn't exist
DB_EXISTS=$("$PSQL" -h localhost -p 5006 -U postgres -d postgres -t -A -c "SELECT 1 FROM pg_database WHERE datname='db_assistant';" 2>/dev/null | tr -d ' ')
if [ "$DB_EXISTS" != "1" ]; then
    echo "Creating database db_assistant..."
    "$PSQL" -h localhost -p 5006 -U postgres -d postgres -c "CREATE DATABASE db_assistant;" >/dev/null 2>&1 || true
fi

# 2. Apply schema (creates master and user_data schemas + all tables) - idempotent
echo "Applying schema_clean.sql..."
"$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -v ON_ERROR_STOP=1 -f "$SCRIPT_DIR/scripts/schema_clean.sql" >/dev/null 2>&1 || true

# 3. Apply migrations (in order) - idempotent
for mig in "$SCRIPT_DIR"/scripts/migration_v*.sql; do
    [ -f "$mig" ] || continue
    echo "Applying $(basename "$mig")..."
    "$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -v ON_ERROR_STOP=1 -f "$mig" >/dev/null 2>&1 || true
done

# 3b. Apply complete migration (missing tables/views referenced by Rust code)
if [ -f "$SCRIPT_DIR/scripts/migration_complete.sql" ]; then
    echo "Applying migration_complete.sql..."
    "$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -v ON_ERROR_STOP=1 -f "$SCRIPT_DIR/scripts/migration_complete.sql" >/dev/null 2>&1 || true
fi

# 5. Seed demo data only if tables are empty
SEED_CHECK=$("$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -t -A -c "SELECT count(*) FROM master.users;" 2>/dev/null | tr -d ' ')
if [ "$SEED_CHECK" = "0" ] || [ -z "$SEED_CHECK" ]; then
    echo "Seeding base demo users..."
    # Insert base demo users if they don't exist (needed by seed_v2.sql)
    "$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -v ON_ERROR_STOP=1 -c "
        INSERT INTO master.users (id, email, phone, password_hash, subscription_status, parent_verified)
        SELECT 41, 'h4rysrifai@gmail.com', '081234567890', '\$2b\$10\$dummy_hash_for_demo', 'active', true
        WHERE NOT EXISTS (SELECT 1 FROM master.users WHERE id=41);
        INSERT INTO master.users (id, email, phone, password_hash, subscription_status, parent_verified)
        SELECT 42, 'admin@kita.app', NULL, '\$2b\$10\$dummy_hash_for_demo', 'active', true
        WHERE NOT EXISTS (SELECT 1 FROM master.users WHERE id=42);
    " >/dev/null 2>&1 || true
    echo "Seeding seed_v2.sql (first time)..."
    "$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -v ON_ERROR_STOP=1 -f "$SCRIPT_DIR/scripts/seed_v2.sql" >/dev/null 2>&1 || true
else
    echo "Seed data already exists, skipping seed_v2.sql..."
fi

# Verify tables exist
TABLE_COUNT=$("$PSQL" -h localhost -p 5006 -U postgres -d db_assistant -t -A -c "SELECT count(*) FROM information_schema.tables WHERE table_schema IN ('master','user_data');" 2>/dev/null | tr -d ' ')
echo "Tables in master/user_data: ${TABLE_COUNT:-0}"

echo "============================================================"
echo " Starting backend server"
echo "------------------------------------------------------------"

# Build backend
echo "Building backend..."
cargo build -p backend >/dev/null 2>&1 || { echo "Build failed, check logs"; cargo build -p backend; exit 1; }

mkdir -p logs
cd "$SCRIPT_DIR" && ./target/debug/backend > logs/backend.log 2>&1 &
echo $! > logs/backend.pid

echo "Backend started (PID: $(cat logs/backend.pid))"
echo "Backend is running at: http://localhost:${PORT}"
echo "Web client at: http://localhost:8070"