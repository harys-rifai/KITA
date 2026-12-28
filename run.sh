#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

export DATABASE_URL="postgres://postgres:Password09!@localhost:5006/db_assitant"
PORT=8080

# Kill any stale backend still holding the port
pkill -f "target/debug/backend" 2>/dev/null || true
sleep 1

# Detect LAN IP for sharing on the local network
LAN_IP=$(ipconfig getifaddr en0 2>/dev/null || ipconfig getifaddr en1 2>/dev/null || hostname -I 2>/dev/null | awk '{print $1}' || echo "")

echo "============================================================"
echo " KITA backend"
echo "------------------------------------------------------------"
echo " Local      : http://localhost:${PORT}"
[ -n "$LAN_IP" ] && echo " LAN        : http://${LAN_IP}:${PORT}"
echo " Client app : http://localhost:${PORT}/app"
echo " Admin      : http://localhost:${PORT}/"
echo " Health     : http://localhost:${PORT}/health"
echo "------------------------------------------------------------"
echo " Database   : ${DATABASE_URL}"
echo " App logs   : stdout (this terminal)"
echo "            : tail -f logs/backend.log"
echo " DB data    : schemas master + user_data in db_assitant"
echo " SQL scripts: scripts/migration_v2.sql, scripts/seed_v2.sql"
echo "============================================================"

# Build if needed, then run; tee output to a log file as well
cargo build -p backend
mkdir -p logs
./target/debug/backend 2>&1 | tee logs/backend.log
