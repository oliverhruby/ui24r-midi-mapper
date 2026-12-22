#!/usr/bin/env sh
# Creates the GitHub repository from this folder and pushes it.
# Requires the GitHub CLI: https://cli.github.com (run `gh auth login` once).
#
# Usage:  sh publish.sh <your-github-username>
set -eu

owner="${1:?usage: sh publish.sh <your-github-username>}"

# Point every placeholder at your account before the first push.
grep -rl "OWNER" --exclude-dir=.git --exclude=publish.sh . | while read -r f; do
  sed -i.bak "s/OWNER/$owner/g" "$f" && rm -f "$f.bak"
done
git add -A
git diff --cached --quiet || git commit -q -m "chore: set repository owner to $owner"

gh repo create "$owner/ui24r-midi-mapper" --private --source . --remote origin --push
echo "Done: https://github.com/$owner/ui24r-midi-mapper"
echo "Next: set branch protection on main (see CONTRIBUTING.md)."
