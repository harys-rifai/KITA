#!/usr/bin/env bash
set -e
export DATABASE_URL="postgres://postgres:Password09!@localhost:5006/db_assitant"

# Kill any stale backend still holding port 8080
pkill -f "target/debug/backend" 2>/dev/null || true
sleep 1

cargo run -p backend
