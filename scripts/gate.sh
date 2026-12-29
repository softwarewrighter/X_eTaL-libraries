#!/usr/bin/env bash
# The pre-commit gate: the known-good X_eTaL (scripts/check-xetal.sh),
# the library tooling (scripts/selftest-libs.sh), every library's tests
# (scripts/test-libs.sh, reg-rs), the pages' examples against the
# baselines (scripts/check-examples.py), the recorded LaTeX through
# KaTeX (scripts/check-latex.sh), the live demo (site/: its
# tests, its wasm32 build, pages/ built, including pages/doc/, the
# cross-reference site), then ASCII-only markdown for the docs we own.
#   scripts/gate.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
"$root/scripts/check-xetal.sh"
"$root/scripts/selftest-libs.sh"
"$root/scripts/test-libs.sh"
"$root/scripts/check-examples.py"
"$root/scripts/check-latex.sh"
"$root/scripts/check-presentations.py" --self-test
"$root/scripts/check-presentations.py"
# The live demo (site/): every demo through xetal-play as recorded, natively; the wasm32 build checks.
(cd "$root/site" && cargo test -q >/dev/null 2>&1 && cargo check -q --target wasm32-unknown-unknown) \
  || { (cd "$root/site" && cargo test -q); echo "FAIL: site"; exit 1; }
echo "ok: site"
# The site built fresh into pages/ (not tracked; just publish publishes it).
"$root/scripts/build-pages.sh" >/dev/null 2>&1 || { "$root/scripts/build-pages.sh"; exit 1; }
echo "ok: pages"
[ -f "$root/pages/doc/index.html" ] || { echo "FAIL: pages/doc/index.html missing (scripts/doc-site.sh)" >&2; exit 1; }
echo "ok: doc"
# Every macro library (.xtlm) type-checks, its macros text to text.
"$root/scripts/check-xtlm.sh" >/dev/null || { "$root/scripts/check-xtlm.sh"; exit 1; }
echo "ok: macro libraries"
# American spellings only (and the checker checks itself first).
"$root/scripts/check-spelling.py" --self-test
"$root/scripts/check-spelling.py"
md=(README.md CHANGES.md docs/rendered-scenes.md docs/scene-v2.md docs/plan.md docs/xetal-asks.md docs/macros.md docs/doctest-plan.md docs/tuples.md docs/foreign-notations.md)
for f in libs/*/README.md libs/*/docs/*.md; do [ -e "$f" ] && md+=("$f"); done
for f in "${md[@]}"; do sw-markdown-checker -f "$f" >/dev/null || { sw-markdown-checker -f "$f"; exit 1; }; done
echo "gate: ok"
