#!/usr/bin/env bash
# Push seluruh project ke github.com/harys-rifai/KITA
set -e
cd "$(dirname "$0")"

git init -q
git add -A

if git diff --cached --quiet; then
  echo "Tidak ada perubahan untuk di-commit."
else
  git commit -m "Update KITA $(date +%Y-%m-%d)" || \
    git -c user.name="Devin" -c user.email="158243242+devin-ai-integration[bot]@users.noreply.github.com" \
        commit -m "Update KITA $(date +%Y-%m-%d)"
fi

git remote add origin https://github.com/harys-rifai/KITA.git 2>/dev/null || true
git branch -M main
git push -u origin main
