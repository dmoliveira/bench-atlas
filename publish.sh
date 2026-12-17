#!/bin/bash
# From the extracted directory on macOS. Never force-push or reuse a different remote.
set -euo pipefail
cd "$(dirname "$0")"
repo=dmoliveira/bench-atlas
url="https://github.com/$repo"
command -v gh >/dev/null || { echo "Install GitHub CLI with brew install gh first."; exit 1; }
if ! gh api user --jq .login >/dev/null 2>&1; then gh auth login --hostname github.com --web --git-protocol https; fi
[[ "$(gh api user --jq .login)" == dmoliveira ]] || { echo "Switch GitHub CLI to dmoliveira first."; exit 1; }
if [[ ! -d .git ]]; then
  git init -b main
  git add START_HERE.md PRIORITIES.md BENCHMARKS.md synthetic.psv docs/manifest.json .gitignore .github/workflows/test.yml README.md CHANGELOG.md DATASETS.md DOWNLOADS.md downloads.json atlas.py build.py sources.py requirements.txt checksums.json catalogue.psv site.html docs/{.nojekyll,index.html,hero.png,results.json} test_atlas.py publish.sh
  git -c user.name=dmoliveira -c user.email=4332052+dmoliveira@users.noreply.github.com commit -m 'Launch Bench Atlas with ten P1 loaders and nine measured baselines'
fi
[[ "$(git branch --show-current)" == main ]] || exit 1
if ! git remote get-url origin >/dev/null 2>&1; then
  gh repo create "$repo" --public --description "50 ML datasets, reproducible splits and reference scores for cross-library benchmarks" --source=. --remote=origin
fi
case "$(git remote get-url --push origin)" in
 "$url"|"$url.git"|"git@github.com:$repo.git") ;;
 *) echo 'Unexpected remote. Stopping.'; exit 1;;
esac
# Use GitHub CLI only for this push.
git -c credential.helper= -c "credential.helper=!gh auth git-credential" push -u origin main
if ! gh api "repos/$repo/pages" --silent 2>/dev/null; then
  echo '{"source":{"branch":"main","path":"/docs"}}' | gh api --method POST "repos/$repo/pages" --input - --silent
fi
if ! gh release view v0.2.1 --repo "$repo" >/dev/null 2>&1; then
 gh release create v0.2.1 --repo "$repo" --target "$(git rev-parse HEAD)" --title 'Bench Atlas v0.2.1 • Research handover' --notes-file CHANGELOG.md
fi
gh api "repos/$repo/pages" --jq '.html_url, .status'
