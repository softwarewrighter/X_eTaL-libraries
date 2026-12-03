# X_eTaL-libraries tasks. Recipes call scripts/*.sh, which hold the
# logic and work without just too. `just` alone lists the recipes.

set positional-arguments

# List the recipes
default:
    @just --list

# Get and build xetal at the known-good commit (XETAL_COMMIT): work/xetal, bin/xetal
xetal:
    scripts/xetal.sh

# Move XETAL_COMMIT to a committed ref of ../X_eTaL (default HEAD) and build it; then gate and commit
bump ref="HEAD":
    scripts/bump-xetal.sh "$1"

# The known-good X_eTaL: XETAL_COMMIT and the binary's version
xetal-version: xetal
    @cat XETAL_COMMIT
    @bin/xetal --version | head -1

# Evaluate an expression with the known-good xetal, every library on XETAL_PATH: just eval "'+ r_/ 1 2 3"
eval expr:
    @scripts/xt eval --ascii -e "$1"

# Check the known-good X_eTaL: the CLI builds, answers and imports a standard library
check-xetal:
    scripts/check-xetal.sh

# The libraries: name, recommended alias, what it is
libs:
    @scripts/libs.py table | column -t -s "$(printf '\t')"

# The directories to put on XETAL_PATH: export XETAL_PATH="$(just path)"
path:
    @scripts/libs.py path

# Start a library from templates/Library: just new-lib Lists q: "list functions"
new-lib name alias summary:
    scripts/new-lib.sh "$1" "$2" "$3"

# Run a library's test programs (or one): just run Strings search
run name prog="":
    @scripts/run-lib.sh "$1" ${2:+"$2"}

# Run a library's demos (or one): just demo Strings word-count
demo name prog="":
    @scripts/run-lib.sh --demos "$1" ${2:+"$2"}

# A demo or test as a notebook, each statement then its output: just show Strings word-count
show name prog="":
    @scripts/run-lib.sh --echo --demos "$1" ${2:+"$2"}

# A demo's macro calls and what each became (xetal expand): just expand Statistics heights
expand name prog:
    @scripts/expand.py "libs/$1/demos/${2%.xtl}.xtl"

# The same, the whole program with the changes marked
expand-all name prog:
    @scripts/expand.py --all "libs/$1/demos/${2%.xtl}.xtl"

# The math a demo or test program prints: its $$ lines as LaTeX, and a page drawing them with KaTeX, opened in the browser: just tex Equations cnn
tex name prog:
    @scripts/tex.py "$1" "$2"

# The exported names and their types: just types Strings
types name:
    @scripts/xt type "libs/$1/src/$1.xtl"

# Test every library with reg-rs: pinned types, test programs, demos
test:
    scripts/test-libs.sh

# Test one library: just test-lib Strings
test-lib name:
    scripts/test-libs.sh "$1"

# Create missing baselines and accept new output for one library (review the diff!)
bless name:
    XETAL_BLESS=1 scripts/test-libs.sh "$1"

# Build the live demo into pages/ (not tracked; the gate builds it too)
pages:
    scripts/build-pages.sh

# Build just the cross-reference site (xetal doc) into pages/doc
doc:
    scripts/doc-site.sh

# Publish pages/ as the gh-pages branch's only commit (the live site); needs a clean work tree
publish:
    scripts/publish-pages.sh

# Serve the live demo, rebuilt on change: http://127.0.0.1:8459/
serve port="8459":
    cd site && trunk serve --port {{port}} --address 127.0.0.1

# Serve the built pages/ as GitHub Pages will: http://127.0.0.1:8459/X_eTaL-libraries/
serve-pages port="8459":
    scripts/serve-pages.sh "$1"

# Where X_eTaL stands on our asks: its saga queue, each ask in its HEAD and in the known-good commit
upstream:
    @scripts/upstream.sh

# Run every ask's repro with the known-good xetal: which are still open
asks:
    @scripts/asks.sh

# The same against X_eTaL's committed HEAD, or any committed ref (a lane's branch): just asks-upstream origin/pr/macros-example
asks-upstream ref="HEAD":
    @scripts/asks.sh --upstream "$1"

# American spellings only: every tracked file we own, British forms flagged
spelling:
    @scripts/check-spelling.py

# Render a lossless offline antialiased preview; resume verified chunks automatically
presentation-scene scene *args:
    scripts/presentation-scenes.py "$@"

# Validate recorded presentation images and provenance (no large rerender)
check-presentations *args:
    scripts/check-presentations.py "$@"

# Check the initial desktop/mobile scene views through a local ChromeDriver
browser-scenes *args:
    scripts/check-scene-pages.py "$@"

# The full pre-commit gate
gate:
    scripts/gate.sh

# Show the agentrail saga state and the current step
status:
    agentrail status

# Open the saga plan
plan:
    @cat docs/plan.md

# Unshaded glyph/word readability from the exported meshes, at zero and modest rotation
glyph-preview:
    scripts/glyph-preview.sh

# Render actual color scenes to work/scene-previews (SVG; PNG when available)
scene-previews:
    scripts/scene-previews.sh

# Record those exact renderer pictures as instant live-demo previews
record-scenes:
    scripts/scene-previews.sh --record

# The never-deferred checks: no build warning and clippy -D warnings, every Cargo workspace or those under the directories named (docs/toolchain.md)
warnings *dirs:
    scripts/check-warnings.sh {{dirs}}

# After rustup update: move rust-toolchain.toml to the new stable (or VERSION) and run the warning check
toolchain-bump *version:
    scripts/toolchain-bump.sh {{version}}
