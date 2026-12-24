#!/usr/bin/env bash
set -e
git init
git add .
git commit -m "Initial KITA scaffold"
git remote add origin https://github.com/harys-rifai/KITA.git || true
git branch -M main
git push -u origin main
