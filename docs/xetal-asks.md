# Asks for X_eTaL

Features the libraries need that X_eTaL does not have yet, and bugs
the libraries uncovered. This repo does not change X_eTaL: each ask is
filed here (and taken to `../X_eTaL`), the library uses the workaround
noted below or waits, and the workaround is removed when the ask
lands in the known-good commit (`XETAL_COMMIT`, now 23c71ea, X_eTaL main
2026-12-28).

Each entry: status (open, filed, landed, dropped), kind (feature, bug
or speed), which library or libraries need it, why, a minimal repro
or example, and the workaround in use.

| # | Status | Kind | Ask | Libraries | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| X1 | landed (6239aad, vendored) | feature | `.xtlm` macro libraries: user-defined macros `m:n_ame< := ...`, `(String, String) -> String`, imported with `u_se<` and invoked as `"l" x:n_ame< "r"` (decided upstream as MC10 and MC11, not yet implemented) | Control (`i_f<`, `u_nless<`, `e_ach<`), Test (saga 4) | none: those libraries wait (plan A9, saga 4) |
| X2 | landed (5c0319f, vendored 5dccb9b) | feature | `xetal --expand FILE`: the source after macro expansion, and a bounded expansion depth (X_eTaL now has `xetal expand`, with the system macros of MC14-MC17) | the domain macros' expansions (`just macros`) | none needed |
| X3 | landed (`p_anic<`, `a_ssert<` in 4abe761; catching in v0.1.0: `[]S_IGNAL`, `[]T_RAP`, `[]R_ECOVER`; upstream ledger at bcdd353: partly landed, its assert is Saga 33) | feature | Stopping with an error of one's own (an `a_ssert`, or a `[]S_IGNAL`-like raise) and catching errors (`t_ry`) | Check | none needed: Check keeps its lines by choice (goldens read them; a check that stops would hide the ones after it) |
| X4 | landed (512b3ee, v0.1.0: `[]U_CS`, `[]U_CHAR` for codes 0 to 127, `[]A`, `[]D`, `[]TS`) | feature | Character codes: `[]U_CS` (and the quad values `[]A`, `[]D`, `[]TS`), decided (QD2, QD3) but not implemented in the vendored X_eTaL | Strings (`u_pper`, `l_ower`), Dates (no today without `[]TS`) | removed: case by `[]U_CS`/`[]U_CHAR` (ASCII still, X16) |
| X5 | landed (d8b32e6) | bug | An empty Char vector is drawn with the numbers mark `~` (`d_isplay ""`, and the empty piece of `"," t:s_plit "a,,b"`); APL2 marks characters with a plain line | Strings (pages and goldens show it) | none: noted on the page |
| X6 | open (upstream ledger at bcdd353: declined for now, wish list after the launch; `2 ^ 70` still overflows) | feature | Big whole numbers (or exact rationals): Ints overflow at 64 bits (`-1 t_ake n:f_ib 93` is `error[integer-overflow]`); on the upstream wish list | Numbers (and Combinatorics next) | compute in Floats where a polymorphic function allows (`0.0 + n:f_ib 100`), losing exactness |
| X7 | open (upstream ledger at bcdd353: declined, not planned) | feature | Matrix divide (APL's domino); transpose landed (`o_\`, vendored 8eb3de2) | Matrix | Matrix solves by Gauss-Jordan in X_eTaL; its own transpose and Combinatorics' were replaced by `o_\` |
| X8 | open (upstream ledger at bcdd353: declined for now, wish list after the launch; `8 2 f_ormat 3.14159` still a type error) | feature | Number formatting with width and precision (APL's dyadic format; on the upstream wish list) | Format | Format builds the text from the digits (`f:f_ixed`, `f:a_mount`) |
| X9 | landed (512b3ee, v0.1.0: `d_ecode` is `Num a => a -> a -> a`, Horner on any numbers; upstream ledger at bcdd353: partly landed, `e_ncode` on Floats declined, not needed here) | feature | `d_ecode` (and `e_ncode`) on Floats: APL's decode is Horner's rule for any numbers (`2.0 d_ecode 3 -2 1` is a type error today) | Polynomials | removed: `pl:a_t` decodes (Horner) |
| X10 | landed (081fb3f) | bug | A comparison bound to a top-level name cannot be used in arithmetic (`up := 1 -2 3 > 0` then `up * 10` is a type error; inline, or inside a function, it works), though T1 says a Bool converts to Int in arithmetic. Also filed by X_eTaL-demos and X_eTaL-ML (M9) | Lists (the temperatures demo) | none now: the demo multiplies by the mask again |
| X11 | landed (4abe761: `@ c_fg< "cli"`, `@ i_nclude< "file"`, `--cfg NAME`) | feature | What a macro may know while it expands (the platform, flags) and an include macro (Rust's `cfg!`, `env!`, `include_str!`): conditional compilation | conditional compilation (docs/macros.md) | none: waits |
| X12 | landed (6239aad, vendored) | feature | A macro call with nothing on the left: `@ d_bg< "x"` or `d_bg< "x"` (today `bad-macro-call`) | the proposed `d_bg<` | `""` on the left |
| X13 | landed (6239aad, vendored) | feature | A macro reporting its own compile error at the call, with its own message (Rust's `compile_error!`) | Dates `d_ate<`, Polynomials `p_oly<`, Graphs `g_raph<` | expand to an undefined name that says what is wrong (`noSuchDate20260230`, `notAPolynomial`, `notAGraph`) |
| X14 | landed (6239aad, vendored; MC23: a `.xtlm` imports its own `.xtl` by path); the expansion still cannot name the importer's alias | feature | A `.xtlm` calling its own library's functions, or naming the importer's alias in its expansion (on the lane, `l:` in a `.xtlm` is refused and importing itself is a cycle) | Dates `d_ate<` (repeats the day arithmetic) | macros write self-contained code; logic repeated privately |
| X15 | landed (seen at 8c49bd8 and bcdd353: the macros' `[]R_EJECT` errors name file, line and column in the baselines, Dates `impossible.xtl:6:24`, Polynomials `malformed.xtl:6:18`, Graphs `badname.xtl:6:18`; X_eTaL's ledger still says planned, Saga 27, so its entry is stale) | bug | An error a macro reports with `[]R_EJECT` is located by byte range only (`error[bad-date]: ... at 199..211`), where other errors name the file, line and column (`impossible.xtl:6:13`) | Dates, Polynomials, Graphs macros | none needed |
| X16 | open (upstream ledger at bcdd353: planned, deferred with Unicode text; `[]U_CHAR 233` still `error[domain]`) | feature | `[]U_CHAR` beyond ASCII: it takes codes 0 to 127 (`[]U_CHAR 200` is `error[domain]`), so text outside ASCII cannot be made from codes, nor its case changed | Strings (`u_pper`, `l_ower`) | case for ASCII letters only (by code since v0.1.0) |
| X17 | landed (X_eTaL T10, step 197, D204; pinned bcdd353) | question | A comparison's result has an open numeric type in v0.1.0 (`(Num b, Truthy b)`), so an export built on one infers a result type the caller must fix: Bits' `a_nd` (`2 d_ecode (c_ols a) & c_ols b`) became `(Num a, Truthy a) => Int -> Int -> a` | Bits | Int arithmetic on the 0/1 digits (`m_in`, `m_ax`, `a_bs` of the difference): `Int -> Int -> Int`; kept: with `&`, `|` and `!=` Bits types `Int -> Int -> Int` and its and Random's baselines pass at bcdd353, but Random's Philox uses `x_or` in the recorded Glass presentation, so the change waits for a new render |
| X18 | landed (e0b0d87d, step 089; vendored cd8c726) | bug | A library that does not lex or parse is reported as exporting nothing (`library-exports-nothing`, PN4) by `u_se<`, hiding the real error (`bad-string`, `adjacent-values`, ...) and its place; seen at d8b32e6 while extending Plot | any library being edited | `xetal type libs/Name/src/Name.xtl` shows the real error |
| X19 | landed (X_eTaL D151, vendored 76c4833: hygiene by choice; the renaming that guessed is gone, `[]G_ENSYM` gives a macro its own names; not in X_eTaL's ledger) | bug | Hygiene (MC30) can rename a binder a macro wrote and not its reference: text copied from a call is found by runs of 3 or more bytes of an argument the macro took apart, so the same name is "copied" in one place (` at` after a space matches the call) and "the macro's own" in another (`(at,`); the binder becomes `g1:at`, the reference stays `at`, `error[undefined-name]`; seen at cd8c726 writing Tags | Tags | removed: Tags writes the parts' names and takes its own from `[]G_ENSYM` |
| X20 | landed (X_eTaL D146, vendored 76c4833; not in X_eTaL's ledger) | bug | The `redundant-lambda` lint suggests a quote no one can write: `'{ a b -> a ^ b }` is told "write `'^`", but `'^` is `error[bad-exponent]` (a touching `^` is an exponent, D-6) and `' ^` is `error[bad-quote]`; seen at 0d06ab7 | Polynomials (the curve demo) | removed: the lint no longer fires on power |
| X21 | landed (d5d54ae8, X_eTaL step 154, D178; not in X_eTaL's ledger) | feature | A notation side drawn by the library (`## takes: notation notation`, `## draws: t_ex<`, MC32), so an equation or an integral in a call is drawn as math, not as typed text; decided in X_eTaL (2026-10-18) | Equations (e_q<, b_oth<, c_onvolve<, c_orrelate< declare it, Saga 15) | none needed |
| X22 | landed (4aedfb12, X_eTaL step 169, B20/D187; pinned abdd371d; not in X_eTaL's ledger as its own entry, answered under X_eTaL-ML's M19) | feature | A `t_anh` built-in (X_eTaL has `s_in`, `c_os`, `e_xp`, `l_og`): GELU's tanh approximation, the LSTM and GRU gates, a hyperbolic activation all write it; a library builds it from `e_xp` today, which overflows past about 710 | Equations (the catalog's GELU; `tanh(x)` in the grammar once it exists) | `u:t_anh := { z -> ((e_xp z) - e_xp n_eg z) / (e_xp z) + e_xp n_eg z }` |
| X23 | landed in part, the rest declined (X_eTaL step 250, T9/D225; seen at 23c71ea: `0 t_ake []D`, `10 d_rop []D`, `f_ormat` of an empty and `"" c_at e` now give a Char empty; `e_nlist` and `m_ix` of no boxes stay the numeric empty by decision, a box array does not remember its items' kind) | bug | An empty result typed `Char` that is a numeric empty at run time: `f_ormat` of an empty number vector (typed `a -> Char`), `e_nlist` of no boxes, and `0 t_ake []D`, `10 d_rop []D`, `"" c_at e` (which takes the empty kind from the right) all give the numeric empty (`d_isplay` draws `~`); a `s_tring` conversion would be `f_ormat` once it keeps its type | Strings (`u_nwords`) | `c_at ""` on the right forces a Char empty; kept in `u_nwords`, since `e_nlist` of no boxes stays numeric |
| X24 | landed (X_eTaL b43a5346, step 278, B34/D248: b_itAnd, b_itOr, b_itXor, b_itNot, s_hiftLeft, s_hiftLeftWrap, s_hiftRight; pinned b43a5346) | speed | Bitwise operations on whole Int arrays (and, or, xor, not, shifts): X_eTaL has none, so a library emulates them, and Bits' `b:x_or` (63 bit columns per number, `e_ncode`, compare, `d_ecode`) is about 14 times slower than plain arithmetic of the same size: ten xors of 32,000 words take 1.48 s, ten mods and products 0.10 s | Bits (`x_or`, `g_ray`, `u_ngray`), Random (`p_hilox`, `s_amples`: 40 xors a batch, about 0.19 ms a draw; X_eTaL-WSP's ask L1) | Bits keeps its emulation; Random's Philox is to xor 32-bit words a byte at a time through a 65,536-entry table (about 6 times faster, same words) |
| X25 | landed (X_eTaL 13d763f2, step 284, T11/D252; pinned 13d763f2) | bug | The type of a function giving a pair of functions on a boxed list was printed with `Never` where a type variable belongs: Lens' `a_t` ran, and its uses were checked, but its type read `Int -> (Box Never -> Never, Never -> Box Never -> Box Never)` | Lens (`a_t`) | none needed |
| X26 | landed (X_eTaL 8ebfb311, XN16/D256; pinned 23c71ea: `[]X_SHOW 1 2 3` and `"1 2 3" []X_READ 0 0` both give `1 2 3`) | feature | `.xtln` read and written in memory, not only in files: `text []X_READ example` (the value of an entry-free `.xtln` text, typed by the example as `[]X_GET` types it, with its checks and errors) and `[]X_SHOW value` (the canonical text `[]X_PUT` writes). With them a library converts JSON, TOML or YAML to a typed value through `.xtln` text, and the language's one typed reader does every check | the planned format library (JSON, TOML, YAML; serde's role) | a scratch file: `text []N_PUT f` then `(f, "e") []X_GET example`, and `f []X_PUT ("e", v)` then `[]N_GET f` |
| X27 | open | feature | `xetal-runner`'s page hook (`use_runs`) keeps one worker between runs and lets a page warm it, or makes `worker_url` public so a page's own hook can: today it starts a new worker for every run, and a new worker's WebAssembly runs on baseline code until its hot functions are optimized | the live site (`site/src/runs.rs`) | the site's own hook, `site/src/runs.rs`: one worker started with the page, a warm-up program run first with its output dropped, replaced only after Stop; it copies `worker_url`'s loader shim |

Checked 2026-12-28 at 23c71ea by running the repros: X23 landed in
part (see its row) and X26 landed. X27 was not re-run. The other rows
are as checked on 2026-11-29.

Checked 2026-11-29 against X_eTaL's ledger at the pin (`docs/asks.toml`
and `docs/X_eTaL-libraries-asks.md` in bcdd353): X17 moved to landed
(T10); X3 and X9 are "partly landed" there (assert, Saga 33; `e_ncode`
on Floats declined), landed here for what the libraries need; X6, X7,
X8 are declined there and stay open here; X16 is planned; X15 is
planned there but already answered (see its row). X19, X20, X21 and
X22 are not in X_eTaL's ledger (X22 is answered under X_eTaL-ML's ask
M19): they landed in X_eTaL all the same.

## Promotion blockers (research4)

Re-audited 2026-10-03 by running every ask's repro (`scripts/asks.sh`,
and `scripts/asks.sh --upstream` against X_eTaL's committed HEAD built
from a snapshot): at release 3 (vendored 081fb3f) X10 has landed and
every other ask is still open.

| Priority | Asks | Why |
| -------- | ---- | --- |
| P0, launch gate | X1 and X2 landed (vendored 6239aad) | `.xtlm` and seeing expansions: the proof of "Extensible"; three repos wait (here Control and Test; X_eTaL-ML M1, a network macro; X_eTaL-extensions E2, binding macros) |
| P0, correctness | X5 landed (an empty text keeps its kind, X_eTaL T9) | X10 (a bound mask refusing arithmetic) landed in 081fb3f |
| after launch | X6, X7, X8 | features with working workarounds here (Floats, elimination, digit-built formatting); X3, X4 and X9 landed in v0.1.0 |

 (`just upstream` reports it from
`../X_eTaL`: its saga queue, and signs of each feature in its
committed code and in the vendored copy; checked at each saga start
and step):

| Ask | Upstream saga | Queue position (2026-10-03, release 2) |
| --- | ------------- | --------------------------- |
| X1, X2 | Saga 19, macros (9 steps: long prefixes, `.xtlm` lookup, macro calls, the engine, the expand tool, examples, user macros, retrofit, release) | 5th: after Saga 30 (a speed regression), 25 (the terminal, active) and 28 (the course) |
| X3 | Saga 21, errors of one's own | landed (v0.1.0) |
| X4 | Saga 13, quads | landed (v0.1.0) |
| X5 | Saga 20, array kinds (empty arrays remember their kind) | 8th |
| X6, X8 | the wish list (no saga) | -- |
| X9 | decided as B18 | landed (v0.1.0) |
| X7 | none (transpose landed; matrix divide not planned) | -- |

Asks already filed by the sibling repos
(`../X_eTaL-demos/docs/xetal-asks.md`,
`../X_eTaL-games/docs/xetal-asks.md`) that a library also hits are
copied here with the library named, so this list stands on its own.

## Details

### X1: `.xtlm` macro libraries

X_eTaL has one macro, `u_se<`, built into the macro phase (MC1-MC9);
users cannot define macros. The design this repo plans against is
`docs/research.txt`'s, as X_eTaL decided it (MC10 and MC11 in
`../X_eTaL/docs/lang-choices.md`, 2026-10-02, not yet implemented;
plan A9):

- A file with the extension `.xtlm` is a macro library. It defines
  macros under `m:` with the macro suffix: `m:u_nless< := { cond body
  -> ... }`. A macro is an ordinary X_eTaL function of the source
  text written left and right of the call (two strings) whose result,
  a string of X_eTaL source, replaces the call and goes back through
  the parser.
- `"x:" u_se< "Control"` finds `Control.xtlm` as it finds
  `Control.xtl` (MC4); the macro library is compiled and run before
  the importing file is expanded, so a file never uses a macro it
  defines itself.
- A call is written like a dyadic function with the macro suffix,
  under the importer's alias: `"n = 0" x:u_nless< "100 / n"`.
  `u_` stays X_eTaL's own system macros (`u_se<`); research.txt's
  `u_if<` and `u_each<` live here as the Control library's `x:i_f<`
  and `x:e_ach<`.
- `"x:" u_se< "Control"` loads `Control.xtl` and `Control.xtlm` from
  the same directory together, under the one alias (MC11): functions
  as `x:f_`, macros as `x:f_<`. A library here keeps both in its
  `src/`.
- Expansion is recursive but bounded (for example 32 levels), and
  errors point at both the call and the macro's definition.

Minimal example of what should work:

```
# Control.xtlm
m:u_nless< := { cond body -> "{ @ -> (" c_at cond c_at ") ? 0.0; " c_at body c_at " } @" }
```

```
# program.xtl
"x:" u_se< "Control"
n := 4
"n = 0" x:u_nless< "100 / n"     # expands to { @ -> (n = 0) ? 0.0; 100 / n } @, which is 25.0
```

Today: `x:u_nless<` is `error: unknown macro` (MC8 row 14) and a
`.xtlm` file is not looked for.

Workaround: none. The macro libraries are not emulated with functions
(a function cannot choose what source is compiled); they wait in
saga 4.

### X2: seeing expansions

For a teaching language, macro expansion should be visible: `xetal
--expand FILE` printing the program after expansion (and perhaps
`--expand-macro FILE:LINE`, the call, its expansion and where the
macro is defined). Needed to test macro libraries by golden
(the expansion, not only the result).

### X3: assertions and errors of one's own

A program cannot stop with an error it chooses, nor catch one: the
only errors are the interpreter's (`error[domain]`, `error[index]`,
...), and every one ends the program. A test library would like
`ch:a_ssert c "message"` to stop with that message (and a non-zero
exit status, so a script or CI fails), and a program would like to
recover from a failing `[]N_GET`. The upstream wish list has both
("Error handling", "Tests in XeTaL").

Minimal example of what should work (spelling to be decided
upstream):

```
"ch:" u_se< "Check"
ch:a_ssert 6 = '+ r_/ 1 2 3      # nothing
ch:a_ssert 5 = '+ r_/ 1 2 3      # error[assert]: ..., exit status 1
```

Workaround in Check: a check is a value, the line `ok` or `FAIL:
expected ..., got ...`; `ch:r_eport` adds a summary and `ch:p_assed?`
says whether all passed. Tests here are goldens, so a `FAIL` line
still fails `just test`.

### X4: character codes

`[]U_CS "A"` (65) and `[]U_CS 65` (`"A"`), with `[]A` and `[]D`, are
decided in lang-choices (QD2, QD3) and planned in X_eTaL's quads saga,
but the vendored X_eTaL answers `error[unknown-builtin]: there is no
built-in []U_CS`. Strings needs them for case conversion beyond ASCII
(and for character classes such as digits and letters).

Workaround: `t:u_pper` and `t:l_ower` map each character through the
strings `"abc...z"` and `"ABC...Z"` with `i_ndexOf`; other characters
are unchanged. Removed when X4 landed (v0.1.0): case is now by code,
`[]U_CS` and `[]U_CHAR`; the ASCII limit stays (X16).

### X5: an empty Char vector is drawn as numbers (landed)

Landed in X_eTaL Saga 20 (T9, empty arrays keep their kind); seen here
when XETAL_COMMIT moved to d8b32e6, and the goldens re-blessed.

```
      d_isplay ""
.O.
| |
'~'
```

APL2's DISPLAY marks a character array with a plain bottom line and
numbers with `~`; an empty Char vector should draw as `.O.`, `| |`,
`'-'`. Seen in Strings' split results (`"," t:s_plit "a,,c"`), where
the empty piece looks like an empty number vector. The value is
right (its type is `Char`); only the picture is wrong.

Workaround: none; the page says so.

### X16: `[]U_CHAR` beyond ASCII

```
      []U_CHAR 72 105
Hi
      []U_CHAR 233
error[domain]: []U_CHAR takes codes 0 to 127, got 233
```

Strings changes case by code (`[]U_CS`, the two cases 32 apart), so
it covers ASCII letters only; an e with an acute accent (code 233) stays as it is. Wanted: codes of
all of Unicode, and ideally case mapping as a built-in (Unicode case
is not a fixed offset).

### X17: an open numeric type from a comparison

```
"b:" u_se< "Bits"
# Before (4abe761): l:a_nd : Int -> Int -> Int
# v0.1.0, the same source:
l:a_nd := { a b -> 2 d_ecode (c_ols a + 0 * b) & c_ols b + 0 * a }
# l:a_nd : (Num a, Truthy a) => Int -> Int -> a
```

A comparison (or `&`, `|`) now gives a number of any type the context
wants, and `d_ecode` (now on any numbers, X9) passes that type
through, so the export's result type is free: the caller fixes it.
Values are right; only the pinned interface widened. A question for
X_eTaL: is a free result type intended for library exports, or
should the type default to Int (as a literal does)?

Workaround in Bits: `m_in`, `m_ax` and `a_bs` of the difference on
the 0/1 digits (Int arithmetic), so the types stay `Int -> Int -> Int`.

Landed in X_eTaL as T10 (step 197, D204, 2026-11-19): a top-level
function's result that is both a number and a condition, and appears
in no argument, is settled to Int. Pinned at bcdd353, where Dates'
`d_aysIn`, Graphs' `a_djacency` and Parsing's `n_ame?` and `r_equire`
narrowed to Int. The workaround could go (`&`, `|`, `!=` give
`Int -> Int -> Int` and the baselines pass) but is kept: Random's
Philox calls `b:x_or`, and the recorded Glass presentation depends
on it, so changing Bits' source waits for a new render
(docs/rendered-scenes.md).

### X18: a library that does not parse "exports nothing"

```
# Bad.xtl
l:f_ := { x -> "\q" }
# use.xtl
"b:" u_se< "Bad"
b:f_ 1
```

`xetal run use.xtl` says `error[library-exports-nothing]: library Bad
exports nothing; mark its exports with l:`, while `xetal type Bad.xtl`
gives the real error, `error[bad-string]: unknown escape` at 16..18.
The check that a library exports something (PN4) runs on a library
whose parse failed, and its error replaces the parse error. Expected:
the library's own error, with its file and place, as before PN4.

Landed in X_eTaL e0b0d87d (step 089): the renamer reports a library
that does not lex or parse with its own error (`xetal run use.xtl`
now says `error[bad-string]: unknown escape ... at ./Bad.xtl:1:17`).
`scripts/asks.sh` keeps the repro.

### X19: hygiene renames a binder but not its reference

```
# Pick.xtlm
m:p_ick< := { none t -> ({ @ -> 0 })_ none; n := 2 d_rop t; "u:f_ := { (" c_at n c_at ", y) -> (0, " c_at n c_at ") }" }
# use.xtl
"m:" u_se< "Pick"
@ m:p_ick< "x at"
u:f_ (1, 2)
```

`xetal expand use.xtl` gives `u:f_ := { (g1:at, g2:y) -> (0, at) }`
and `xetal run` says `error[undefined-name]: at is not defined`. The
macro took its argument apart (`2 d_rop t`), so the argument is not
found whole in the expansion, and copied text is found by runs of at
least 3 bytes (`copied.rs`, `RUN`): ` at` in `(0, at` matches the
argument `x at`, so that `at` counts as the call's text and is left
alone, while `at` in `(at, y)` (no run of 3 matches) counts as the
macro's own binder and is renamed (`hygiene.rs`). Expected: a binder
and its references renamed together, or a name the macro builds from
its argument's text treated as the call's in every place. Seen at
cd8c726 (and X_eTaL main); the workaround in Tags is on its page.

Landed in X_eTaL as a change of design (MC30, D151, decided with the
user 2026-10-12): hygiene is by choice. Names a macro writes stay as
written; a macro asks for names of its own with `[]G_ENSYM "t"`
(`g1:t`); the call's text cannot bind a declared anaphor. Vendored at
76c4833; Tags now writes the parts' names.

### X20: redundant-lambda suggests `'^`, which does not lex

```
V := 2 '{ a b -> a ^ b } t_able 1 2
```

`xetal lint` says `warning[redundant-lambda]: this lambda only passes
its arguments to `^`: write `'^``, but `2 '^ t_able 1 2` is
`error[bad-exponent]` (a `^` touching what precedes it is an
exponent, D-6) and `2 ' ^ t_able 1 2` is `error[bad-quote]`. Power has
no quoted form, so the lint should not fire for `^` (or the language
should give power one). Seen at 0d06ab7.

Landed in X_eTaL (D146): redundant-lambda exempts power. Vendored at
76c4833; the curve demo's `# lint: allow` is gone.

### X21: a notation side drawn by the library

Equations' macros take an equation on each side, a notation that is
not X_eTaL, so a program that called them was drawn with the equation
as typed text. X_eTaL decided MC32 (2026-10-18) and built it in step
154 (D178, d5d54ae8): a macro declares `## takes: notation notation`
and `## draws: t_ex<` (a macro of the same library, named without the
alias), the program phase runs the drawer per call, and the views draw
the two strings as one math box after the macro's name (KaTeX in HTML;
the terminal styles the typed text). Landed here in Saga 15: the pin
moved, Equations declares it (`e_q<`, `b_oth<` drawn by `t_ex<`;
`c_onvolve<`, `c_orrelate<` by the new `c_onvolveTex<`,
`c_orrelateTex<`), the live demo draws programs through
`xetal_play::decorated` and X_eTaL's `xetal-katex`.

### X22: t_anh

```
t_anh 1.0
```

`error[unknown-builtin]: there is no built-in t_anh`. `s_in`, `c_os`,
`e_xp` and `l_og` exist; tanh is the activation of the LSTM and GRU
gates and of GELU's approximation, so every ML equation that uses it
builds it from `e_xp`, which overflows for |z| past about 710 where
tanh is 1 to the last bit. Expected: `t_anh : Float -> Float`
beside `s_in`; Equations then adds `tanh(x)` to its functions.

Landed: X_eTaL step 169 (B20, D187, 4aedfb12) adds `t_anh` with
`s_qrt`, `e_xpm1`, `l_og1p`, `e_rf`, `e_rfc`, each `Num a => a ->
Float`; `s_qrt` of a negative number and `l_og1p` of -1 or less are
`error[domain]`. Pinned at abdd371d (2026-10-31). Trig uses the
builtin and keeps no copy (docs/plan.md, Saga 18).


### X23: a Char-typed empty that is numeric at run time

```
d_isplay 0 t_ake []D           # ~: the simplest case (APL's 0 take of the digits is a Char empty)
d_isplay 10 d_rop []D          # ~
e := e_nlist 0 r_eshape e_nclose ""
d_isplay e                     # the numeric empty: the bottom edge is ~
d_isplay "" c_at e             # still ~
d_isplay f_ormat 0 r_eshape 0  # still ~, though f_ormat is a -> Char
d_isplay e c_at ""             # a Char empty: a plain line
```

The checker types `e` as `Char` (`e_nlist : Box a -> a`), but the value
is the numeric empty, which `m_atch` cannot tell from `""` and
`d_isplay` (and a page drawing it) can. `e_nlist`'s reference says no
boxes give an empty number vector (as `m_ix` does). `f_ormat` should
give `""` for any empty argument, since it is typed `a -> Char`; it is
the conversion to a string (as `f_loat` is to Float), so no new
`s_tring` is needed once it keeps its type. `c_at` of two empties
should take the kind of the static type, not of its right argument.
Expected: each line above draws a Char empty. Seen at c908ffe9.

At 23c71ea (X_eTaL step 250, T9, D225): `0 t_ake []D`, `10 d_rop []D`,
`"" c_at e` and `f_ormat 0 r_eshape 0` draw a Char empty. `e_nlist` of
no boxes (the third line) and what is dropped or taken from it stay
the numeric empty: X_eTaL decided a box array does not remember its
items' kind, so this part is declined.

Workaround: Strings' `u_nwords` ends with `c_at ""`, which makes the
result a Char empty when there are no words.

### X24: bitwise operations on Int arrays

```
"b:" u_se< "Bits"
k := r_ange 32000
a := (k * 7919) m_od 4294967296
b := (k * 104729) m_od 4294967296
'+ r_/ (a b:x_or b) + (b b:x_or a) + (a b:x_or a) + (b b:x_or b) + (a b:x_or 7) + (b b:x_or 9) + (a b:x_or 3) + (b b:x_or 5) + (a b:x_or 1) + (b b:x_or 2)
```

Ten xors of 32,000 words: 1.48 s, against 0.10 s for ten `m_od`s,
`d_iv`s and products of the same words (`xetal run` natively, an Apple
Silicon Mac, starting xetal included, at c908ffe9). Bits' `x_or` is
`2 d_ecode a_bs (h:c_ols a) - h:c_ols b`, each number expanded into 63
bit columns, so every xor costs some 63 array operations.

Random's Philox4x32-10 (`r:p_hilox`, under `r:s_amples`) does 4 xors a
round for 10 rounds: one call of 4,000 draws takes 0.77 s and one of
32,000 takes 6.21 s, about 0.19 ms a draw, almost all of it the xors.
X_eTaL-WSP asks for faster draws (its `docs/asks.md`, L1: a task of a
quarter of a million draws takes close to a minute).

Asked: built-ins for bitwise and, or, xor and not on Int arrays (with
scalar extension, as `+`), and left and right shifts, on the 64-bit
two's-complement Int or documented as unsigned. Bits would wrap them;
Random's Philox would cost about as much as its 16-bit-limb
multiplications. Also useful beyond these two: hashing, bitsets, Gray
codes, a Fenwick tree's lowest set bit.

Landed at b43a5346 (pinned): Random's Philox uses `b_itXor`, with the
same words; one call of 32,000 draws takes 0.41 s instead of 6.21 s,
256,000 take 2.80 s. The byte-table workaround planned here was never
needed. Bits still emulates its operations (its own step: wrap the
built-ins).

### X25: Never in a printed type

```
u:a_t := { k -> ('{ v -> d_isclose k s_elect v }, '{ x v -> v a_mend (k, e_nclose x) }) }
```

`xetal type` prints `u:a_t : Int -> (Box Never -> Never, Never -> Box
Never -> Box Never)` at b43a5346. Expected: `Int -> (Box a -> a, b ->
Box b -> Box b)`. A use is typed correctly: putting a number in a list
of texts is `error[type-mismatch]`. Found by X_eTaL's agent writing the
prototype of Lens.

Landed at 13d763f2 (pinned): `(Any a, Any b) => Int -> (Box a -> a, b ->
Box b -> Box b)`.

### X26: `.xtln` in memory

`[]X_GET`, `[]X_PUT` and `[]X_TEXT` work on files only. A library that
reads JSON, TOML or YAML (X_eTaL's `demos/xtln/` converters read each
into a node table and write it as `.xtln` text) can give that text a
type only by writing it to a file and reading it back:

```
text := "db := ((\"host\", \"x.local\"), (\"port\", 5432))\n"
_ := text []N_PUT "scratch.xtln"
("scratch.xtln", "db") []X_GET (("host", ""), ("port", 0))
```

gives `(("host", "x.local"), ("port", 5432))` at 13d763f2, and the
other way `"scratch.xtln" []X_PUT ("db", v)` then `[]N_GET
"scratch.xtln"`. A file is wrong for a library: the live demo has no
disk, two calls at once would share the path, and the file outlives
the call.

Asked for: `text []X_READ example`, the value written in `.xtln` text
(one value, no entry name), with `[]X_GET`'s rules: the type fixed
where the program is compiled, the example's shape and field names
checked, errors naming what differs, nothing in the text run; and
`[]X_SHOW value`, the canonical text `[]X_PUT` writes for it. Names
and the exact form are X_eTaL's to decide.

Why it matters: Rust's serde gives a typed value from JSON by
deriving code for each type. Here the typed reader already exists in
the language; these two let every format reach it, so no library has
to check types a second time.

### X27: one warm worker for a page's runs

`xetal-runner` gives a page its worker, its protocol and its output
reducer, and its hook `use_runs` starts a new `Worker` for every run
(`session.rs`, at 13d763f2). A new worker's WebAssembly starts on the
browser's baseline code: on the live site a featured scene's small
test took about 5 s in a fresh worker and about 1 s on the page
itself, measured in one tab, before the site kept its worker.

The site now has its own hook (`site/src/runs.rs`): one worker
started when the page loads, a short warm-up program (an import of
Glass and a loop through the evaluator) run first with its output
dropped, the worker replaced only after Stop or a failure. To reach
the worker it copies `worker_url`'s loader shim, since that function
is `pub(crate)`.

Asked for: `use_runs` (or a variant) that keeps its worker between
runs and accepts a warm-up request, or a public `worker_url`, so the
site can use the runner's hook and drop its copy. Names and the form
are X_eTaL's to decide.
