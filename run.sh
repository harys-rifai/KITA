#!/usr/bin/env bash
set -e
export DATABASE_URL="postgres://postgres:Password09!@localhost:5006/db_assitant"
cargo run -p backend
