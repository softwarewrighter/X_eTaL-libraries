# X_eTaL libraries

<p align="center">
  <img src="images/xetal-logo.png" alt="X_eTaL: eXperimental Extensible Typed Array Language" width="144">
</p>

<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL-libraries/">The live demo</a></b>
  -- every library's demos, editable and runnable in your browser (WebAssembly)
</p>

Libraries for [X_eTaL](https://github.com/softwarewrighter/X_eTaL),
the eXperimental Extensible Typed Array Language: thirty-one of them, from
text and dates to matrices, statistics and graphs, each written in
X_eTaL itself, typed, tested, documented and runnable in the browser.

## Start here

**Try one now**, nothing to install: open
[the live demo](https://softwarewrighter.github.io/X_eTaL-libraries/),
pick a library, press Run, then Edit the program. Every library here
can be imported by any program there.

**Use one** in your own program: one line imports it, with an alias
of your choice; its functions then read like the built-ins.

```
"t:" u_se< "Strings"
t:u_pper "hello"            # HELLO
```

**How this fits.** X_eTaL extends in three ways:

| Extends | With | Where |
| ------- | ---- | ----- |
| the vocabulary | `.xtl` libraries: functions written in X_eTaL | **this repository** |
| the language | `.xtlm` macro libraries: source in, source out, before the program runs | this repository too: domain macros beside their libraries (Dates, Polynomials, Graphs, Bits, Csv, Check) and two macro-only libraries (Tags, Ranges) |
| the machine | native code behind typed X_eTaL facades | [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions) |

The rest of the ecosystem: the language itself and its live demo
([X_eTaL](https://github.com/softwarewrighter/X_eTaL)), visual demos
([X_eTaL-demos](https://github.com/softwarewrighter/X_eTaL-demos)),
machine learning ([X_eTaL-ML](https://github.com/softwarewrighter/X_eTaL-ML)),
games ([X_eTaL-games](https://github.com/softwarewrighter/X_eTaL-games)).

Many functions are ported from the libraries of other array languages
(Dyalog APL's dfns workspace, J's addons, BQN's bqn-libs):
reimplemented from their documented behavior and credited on each
library's page.

## Libraries

| Group | Library | Alias | What |
| ----- | ------- | ----- | ---- |
| Foundations | [Check](libs/Check/README.md) | `ch:` | assertions that report as text, for tests and teaching |
| | [Strings](libs/Strings/README.md) | `t:` | case, trim, words, split and join, find, replace, pad |
| | [Lists](libs/Lists/README.md) | `li:` | differences, windows, run lengths, chunks, binary search |
| | [Sets](libs/Sets/README.md) | `se:` | union, intersection, difference, subset, counts |
| | [Parsing](libs/Parsing/README.md) | `pa:` | total parsers for macro authors: a notation in a string, its pieces out or a refusal, nothing dropped |
| | [Args](libs/Args/README.md) | `ar:` | a program's arguments (`[]ARGS`): flags, options with values and defaults, a `-N` count, `-h` and `--help`, the operands left |
| | [Tags](libs/Tags/README.md) | `tg:` | macros only: named choices (codes that index tables), tagged tuples with getters, setters and lenses, and sums with a checked case |
| | [Bqn](libs/Bqn/README.md) | `bqn:` | macros only: BQN notation in a string, read when the program is compiled and written as X_eTaL ([glyphs](docs/bqn-macros.md)); values, lists and the primitive functions so far, modifiers next |
| | [Lens](libs/Lens/README.md) | `le:` | a path to one part of a nested value (tuples, boxed lists, arrays), named once, then used to read, replace or update it |
| | [Ranges](libs/Ranges/README.md) | `rg:` | macros only: a list of stepped ranges written as a paper would, each bound to a name |
| Data | [Csv](libs/Csv/README.md) | `cs:` | comma-separated values: fields, tables, columns, back to text |
| | [Grouping](libs/Grouping/README.md) | `gr:` | counts, sums, means and any function per key |
| | [Search](libs/Search/README.md) | `sr:` | positions, merges, top k, ranks with ties, nearest |
| | [Statistics](libs/Statistics/README.md) | `sx:` | median, quantiles, z-scores, correlation, linear fit |
| | [Dates](libs/Dates/README.md) | `d:` | day numbers, weekdays, leap years, ISO dates, calendars |
| Mathematics | [Numbers](libs/Numbers/README.md) | `n:` | gcd, lcm, primes, factors, digits |
| | [Combinatorics](libs/Combinatorics/README.md) | `cb:` | factorial, binomial, combinations, permutations, subsets |
| | [Matrix](libs/Matrix/README.md) | `mx:` | identity, trace, determinant, inverse, solve, orthonormal basis, rank, projection, symmetric eigen, SVD, best rank-k, principal angles |
| | [Polynomials](libs/Polynomials/README.md) | `pl:` | evaluate, add, multiply, differentiate, integrate, real roots |
| | [Equations](libs/Equations/README.md) | `e:` | equations as printed in papers (sums, products, max and min and integrals by a written rule as terms, exp log sqrt sin cos; convolution and correlation as the sums they are): one macro call to the array computation, its LaTeX, or both; drawn as typeset math where a program is drawn |
| | [Geometry](libs/Geometry/README.md) | `ge:` | distances, areas, centroids, transforms, convex hulls |
| | [Vector3](libs/Vector3/README.md) | `v:` | batched 3D dot/cross, safe normalization and rigid transforms; row and column point layouts converted |
| | [RayTrace](libs/RayTrace/README.md) | `rt:` | pinhole/thin-lens rays, triangle/sphere hits, stable mixed IDs, opaque shadows and reflection |
| | [Extrusion](libs/Extrusion/README.md) | `ex:` | simple contour triangulation, outward extrusion and original block glyphs; named geometry macro |
| | [Scene](libs/Scene/README.md) | `sc:` | explicit v1/v2 scenes, closed solids, spheres, rigid groups, lens and emitter declarations |
| | [Glass](libs/Glass/README.md) | `gl:` | bounded Fresnel/Snell transport, absorption, explicit media, counter sampling and visible area emitters; tolerances for single-precision data |
| | [Trig](libs/Trig/README.md) | `tr:` | tangent, inverse sine and cosine, two-argument arctangent, hyperbolics and their inverses, degrees and radians, hypot |
| | [Eigencube](libs/Eigencube/README.md) | `ec:` | a Rubik's cube as rotation matrices: turns, stickers, a solver |
| | [Graphs](libs/Graphs/README.md) | `g:` | adjacency matrices, reachability, shortest paths, components |
| | [Bits](libs/Bits/README.md) | `b:` | binary digits, popcount, and, or, xor, Gray codes |
| | [Random](libs/Random/README.md) | `r:` | effectful draws/distributions, pure Philox counter identities and uniform-disk samples |
| Output | [Format](libs/Format/README.md) | `f:` | fixed decimals, thousands, money, columns, text tables |
| | [Plot](libs/Plot/README.md) | `p:` | text charts (bars, sparklines, histograms, scatter), line and function charts with axes, labels and several lines |
| Macros | Dates | `d:` | `d:d_ate<`: date literals checked when the program is compiled |
| | Polynomials | `pl:` | `pl:p_oly<`: maths notation, `3x^2 - 2x + 1`, compiled |
| | Graphs | `g:` | `g:g_raph<`: a graph written by its node names, the names defined |
| | Bits | `b:` | `b:f_ields<`: named bit fields, a getter and setter each, offsets compiled in |
| | Csv | `cs:` | `cs:c_olumns<`: a table's columns as named, typed variables |
| | Check | `ch:` | `ch:c_ases<`: table-driven checks, each named by its own source text |
| | Tags | `tg:` | `tg:e_num<`, `tg:p_arts<` and `tg:s_um<`: constants for choices; a tagged tuple's constructor, getters, setters and rows; a sum's constructors and case |
| | Bqn | `bqn:` | `bqn:b_qn<` and `bqn:d_ef<`: a BQN expression in a string, checked and translated when the program is compiled, its value or a name bound to it |
| | Ranges | `rg:` | `rg:f_or<`: a list of stepped ranges written as a paper would, each bound to a name, `for i:=0..10 by 2` |
| | Equations | `e:` | `e:e_q<`, `e:t_ex<`, `e:b_oth<`, `e:t_exSymbols<`, `e:c_onvolve<`, `e:c_orrelate<`: an equation as a paper prints it (`(sum j:=0..M-1 \| W[i,j] * x[j]) + b[i]`), to its value, its LaTeX, or both; `"Y[o,h,w] \| O Ho Wo" e:e_q< "sum c:=0..C - 1, ... \| X[c,h+r,w+s] * W[o,c,r,s]"`, compiled to array code |

The alias is your choice; the recommended ones do not clash with each
other or with the standard libraries, so any of them can be used
together.

## Using the libraries

Each library is a directory, `libs/<Name>/`, whose `src/` holds the
library file. Put the `src/` directories on `XETAL_PATH` (`just path`
prints them, joined with `:`):

```bash
export XETAL_PATH="$(cd /path/to/X_eTaL-libraries && just path)"
xetal run my-program.xtl
```

X_eTaL looks for a library named in `u_se<` beside the importing
file, then in `userlibs/` in the current directory, then in each
directory of `XETAL_PATH`, then among its standard libraries. You can
also copy a single `libs/Name/src/Name.xtl` into your own `userlibs/`
(with any library it imports).

## Adding and testing libraries

```bash
just libs                            # the libraries, with their aliases
just types Strings                   # each export and its type
just demo Strings                    # run its demos
just show Strings word-count         # a demo as a notebook: each statement, then its output
just expand Statistics heights       # a demo's macro calls and what each became (xetal expand)
just run Strings                     # run its test programs
just test-lib Strings                # check its reg-rs baselines
just new-lib Lists q: "list functions"   # start a library from templates/Library
just bless Lists                     # create or accept its baselines (review the diff)
just eval '"t:" u_se< "Strings"
t:u_pper "hi"'                       # try an expression with every library available
```

Each library is its own directory:

| Path | What it is |
| ---- | ---------- |
| `libs/Name/README.md` | what it is, the import line, its directories |
| `libs/Name/src/Name.xtl` | the library (later also `Name.xtlm`, macros); its header names it, says what it is, and gives the import line with the recommended alias |
| `libs/Name/docs/README.md` | the reference: every function, its type, examples, demos, limits, where it was ported from |
| `libs/Name/demos/*.xtl` | programs that use it for something recognizable |
| `libs/Name/tests/` | reg-rs baselines: each test program `NAME.xtl` with `NAME.rgt`, `NAME.out` and `NAME.err`; `types.rgt`, every export's type (an interface change fails); `demo-D.rgt` for each demo |

Baselines run from `tests/` through `scripts/xt`: the bundled xetal
with every library on `XETAL_PATH`, `--seed 1` and `--ascii`. Tests
use the Check library: a line of output starting with `FAIL` fails
the test even if it was blessed, unless the program says it shows
failures on purpose (`# shows failures`).

## The live demo

```bash
just serve            # the site, rebuilt on change: http://127.0.0.1:8459/
just pages            # build it into pages/ (not tracked), doc/ included
just doc              # build just the cross-reference site into pages/doc
just serve-pages      # preview pages/ at http://127.0.0.1:8459/X_eTaL-libraries/
just publish          # publish pages/ as the gh-pages branch (the live site)
```

The site (`site/`, a Rust app in WebAssembly built with
[trunk](https://trunkrs.dev)) embeds every library at build time: for
each one its demos, runnable in the browser on the bundled X_eTaL and
editable (the ASCII editor beside the rendered form, as in X_eTaL's
live demo; any library can be imported with `u_se<`), its reference
page, its source and its exported types. All X_eTaL there is shown in
its rendered form, drawn by X_eTaL's own renderer; a program that uses
macros (X_eTaL's system macros `i_f<`, `u_nless<`, `e_ach<`) can be
expanded beside it, as `xetal expand` prints it. A page's address
names what it shows (`#Strings/word-count`). Beside it, at `/doc/`, is
a cross-reference site (`xetal doc`, `scripts/doc-site.sh`): every
library, macro library and demo, indexed and searchable by name or
type, every call linked to its definition, as rustdoc or JavaDoc read.
`pages/` is built
locally and not tracked (the gate builds it too): `just publish` pushes
it as the only commit of the `gh-pages` branch, replaced on every
publish, and GitHub Pages serves that branch at
<https://softwarewrighter.github.io/X_eTaL-libraries/>. It refuses
uncommitted changes or a stale build, so the site always matches a
commit of `main`.

## Build

Prerequisites: [Rust](https://rustup.rs) (stable),
[`just`](https://github.com/casey/just) and [`uv`](https://docs.astral.sh/uv/)
(`scripts/*.py` run through it, `uv run python3`, never a system
Python; `uv venv` makes `.venv/` the first time any of them run); for
the tests, `reg-rs`; for the live demo,
`rustup target add wasm32-unknown-unknown` and
[trunk](https://trunkrs.dev); for the gate (maintainers),
`sw-markdown-checker`.

```bash
just                                 # list the tasks
just xetal                           # clone and build X_eTaL at the known-good commit
just eval "'+ r_/_2 2 3 r_eshape r_ange 6"   # try it: row sums, 6 15
just gate                            # the pre-commit gate
```

The libraries are tested against one known-good X_eTaL commit,
recorded in `XETAL_COMMIT`, so they do not change under you as X_eTaL
develops. No copy of X_eTaL is tracked: `just xetal` clones it into
`work/xetal/` (gitignored), checks that commit out, builds it and
links `bin/xetal` (the first build takes a few minutes;
`XETAL_SOURCE=../X_eTaL just xetal` clones from a local checkout).
`just xetal-version` shows the commit. Maintainers move the pin with
`just bump` (the latest commit of `../X_eTaL`) or `just bump REF`,
then commit `XETAL_COMMIT` on its own after `just gate` passes. The
libraries themselves work with any X_eTaL at least as new as that
commit.

## Status

Thirty-one libraries (311 functions, and Tags and Ranges, macros
only) are ready, each with
tests, demos and a reference page, all runnable in the live demo,
against the known-good X_eTaL in `XETAL_COMMIT` (`just xetal-version`
shows which commit). Nine of them have macros beside
them, used where a macro solves what a function cannot
([`docs/macros.md`](docs/macros.md)): Dates' date literals and
Polynomials' maths notation checked at compile time, Equations' checked
array equations, Graphs' named
nodes, Bits' named bit fields, Csv's typed columns, Extrusion's named
contours and letter solids, Scene's named scene arrays, Check's
table-driven checks; Tags and Ranges are macros alone, names for
choices and for the parts of tagged tuples, and a list of stepped
ranges bound to names; their demos run in the live demo too. `just upstream` shows where X_eTaL
stands, `just asks` which asks are open. Tag `v0.5.1` is the latest
release; `main` has moved past it since (not yet retagged).

## Documentation

- [`docs/plan.md`](docs/plan.md) -- architecture decisions, the
  catalog, the roadmap (including the macro library design)
- [`docs/macros.md`](docs/macros.md) -- when a macro is warranted,
  which belong to X_eTaL, the macros built here
- [`docs/xetal-asks.md`](docs/xetal-asks.md) -- features and fixes the
  libraries need from X_eTaL
- [`CHANGES.md`](CHANGES.md) -- every change, newest first
- `docs/research.txt` -- the archival design discussion
- [`CLAUDE.md`](CLAUDE.md) (also `AGENTS.md`) -- the agent workflow
  (agentrail sagas) and rules

## Development

Development is tracked with agentrail sagas, as in X_eTaL: `agentrail
status` shows the current step, `agentrail next` its instructions.
Every step ends with the gate passing, docs updated, a commit to `main`
and a push.

## Related Projects

- [X_eTaL](https://github.com/softwarewrighter/X_eTaL) -- the language
  ([try it live](https://softwarewrighter.github.io/X_eTaL/))
- [X_eTaL-demos](https://github.com/softwarewrighter/X_eTaL-demos) --
  visual demos in X_eTaL
  ([live](https://softwarewrighter.github.io/X_eTaL-demos/))
- [X_eTaL-games](https://github.com/softwarewrighter/X_eTaL-games) --
  small games in X_eTaL
- [sw-mlpl](https://github.com/sw-ml-study/sw-mlpl) -- Software
  Wrighter's Machine Learning Programming Language, a Rust array
  language inspired by APL, APL2, J, and BQN.

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).


## Rendered scene previews

Presentation previews trace larger images with antialiasing: 640 pixels
wide or more, four samples per pixel for opaque scenes and 64 for glass.
They are separate from the small runnable regression demos. Captions
state the recorded image quality. The landing gallery and graphics
libraries show these images first. Run keeps the reference visible and
puts the quick output behind an explicit control.
See [rendered scenes](docs/rendered-scenes.md) for settings, offline
render commands, provenance checks and resumable chunks.

The live demos show actual computed color images, before their editable
programs: [logo](https://softwarewrighter.github.io/X_eTaL-libraries/#Scene/logo),
[box and crystal](https://softwarewrighter.github.io/X_eTaL-libraries/#RayTrace/diagnostic),
and [glass/lens/area light](https://softwarewrighter.github.io/X_eTaL-libraries/#Glass/example).
Run recomputes the image. Rendering, shadows and reflections stay in
X_eTaL; SVG only displays the resulting pixels.

`just scene-previews` renders SVG/PNG review artifacts under
`work/scene-previews/`. After a renderer/demo change, `just record-scenes`
regenerates the five tracked SVG snapshots in the libraries' docs
directories. Review those images before accepting them. The site tests
require those snapshots to match the programs' actual picture output.
