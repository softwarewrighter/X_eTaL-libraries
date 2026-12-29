# Macros in X_eTaL-libraries

A macro is a function from the source text written left and right of
its call to the source that replaces the call, run before the program
is compiled (X_eTaL MC10). This page says when a macro is warranted,
which macros belong to X_eTaL and which here, and what is built.

## The rule

Use a macro only where a function or a guard cannot do the job, and
when a demo uses one, it demonstrates that purpose (the user's rule).
An if/else is a guard; a family of values is a function of a
parameter; neither needs a macro. A macro is warranted to:

1. **use an argument's source text** (a function sees only the value):
   a check named by its own expression, a debug print;
2. **check an embedded notation when the program is compiled** (a
   function parses its text when the program runs): date literals,
   maths notation, format strings;
3. **choose what is compiled** (a guard type-checks both branches):
   conditional compilation for a platform or a flag;
4. **create names** (a function computes values, never definitions):
   a variable per node of a graph, generated bindings.

## Which macros go where (decided with the user)

General-purpose macros are X_eTaL's own, system macros: format strings
and printing (Rust's `format!`, `println!`), `dbg!`, `assert!` and
`assert_eq!`, `include_str!`, `cfg!` and `env!`, the source location
(`file!`, `line!`), and a way for a macro to report its own compile
error (`compile_error!`). They need knowledge a `.xtlm` text-to-text
function lacks (files, the platform, locations) or are wanted by every
program. Proposed to X_eTaL from here: `"label" d_bg< "expr"` (prints
`label expr = value` and gives the value back; tried on X_eTaL's macros
lane as a `.xtlm`: `"dbg:" t:d_bg< "y"` prints `dbg: y = 6`) and
`"expr" e_xpect< "want"` (a check named by its expression).

This repository's macro libraries are domain macros, each beside its
library in `libs/<Name>/src/<Name>.xtlm` (X_eTaL MC11 loads both under
one alias), each solving one of the problems above for its domain.

## Built

| Library | Macro | Purpose (from the rule) | Example |
| ------- | ----- | ----------------------- | ------- |
| Dates | `d:d_ate<` | 2: a date literal checked, its day number written in | `@ d:d_ate< "2026-10-03"` becomes `20729`; `"2026-02-30"` stops the compiler (`error[bad-date]`) |
| Polynomials | `pl:p_oly<` | 2: maths notation compiled | `@ pl:p_oly< "3x^2 - 2x + 1"` becomes `3.0 -2.0 1.0` |
| Bits | `b:f_ields<` | 4 (and 2): named getters and setters, the layout checked and compiled in | `@ b:f_ields< "on:1 mode:3 level:8"` defines `u:m_ode`, `u:s_etMode`, ... |
| Check | `ch:c_ases<` | 1: checks named by their own source text | `c"u:c_lamp" ch:c_ases< "5 -> 5; 42 -> 10"` writes `ok: u:c_lamp 5`, ... |
| Tags | `tg:e_num<`, `tg:p_arts<` | 4: names created (a macro-only library) | `@ tg:e_num< "Color: black red green"` defines `BLACK`, `RED`, `GREEN`, `COLOR`; `@ tg:p_arts< "State: w k"` defines `STATE`, `u:s_tate`, `u:s_tateW`, `u:s_etStateW`, the lens `stateW`, ... |
| Csv | `cs:c_olumns<` | 4: a variable per column, its kind type-checked | `"city:text population:number" cs:c_olumns< c"t"` defines `city`, `population` |
| Graphs | `g:g_raph<` | 4: names created | `"town" g:g_raph< "airport-bridge-center"` defines `airport`, `bridge`, `center` and `town` |
| Extrusion | `ex:e_xtrude<` | 4 and 2: named contour/mesh or letter-solid bindings, validated by the ordinary geometry functions | `"tile" ex:e_xtrude< "depth .5 contour 0 0; 2 0; 2 1; 0 1"` defines `tiledepth`, `tilecontour` and `tiletriangles` |
| Scene | `sc:s_cene<`, `sc:s_cene2<` | 4 and 2: resolve scene labels and emit eight v1 arrays or explicit v2 geometry/material/lens/emitter arrays | `"logo" sc:s_cene< TEXT` defines `logotriangles`, `logomaterialids`, `logogroupids`, `logomaterials`, `logotransforms`, `logopivots`, `logocamera` and `logolights` |
| Bqn | `bqn:b_qn<`, `bqn:d_ef<` | 2 (and 4): BQN notation in a string checked and compiled to X_eTaL (docs/foreign-notations.md, docs/bqn-macros.md) | `@ bqn:b_qn< "..."` with BQN's two times range of N becomes `((2 * ((r_ange N) - 1)))`; an APL glyph stops the compiler (`error[bad-bqn]`) |
| Ranges | `rg:f_or<` | 4: names created (a macro-only library) | `@ rg:f_or< "for i:=0..10 by 2"` defines `i` as `0 2 4 6 8 10` |
| Equations | `e:e_q<`, `e:t_ex<`, `e:b_oth<`, `e:c_onvolve<`, `e:c_orrelate<` | 2 and 4: a sum or an integral as a paper prints it, a convolution or correlation as the sum it is, checked and compiled to array code, to its LaTeX, or both | `"Y[o,h,w] \| O Ho Wo" e:e_q< "sum c:=0..C - 1, sum r:=0..Kh - 1, sum s:=0..Kw - 1 \| X[c,h+r,w+s] * W[o,c,r,s]"` becomes a grid, gathers and three reductions; `sum c=0..C - 1` stops the compiler (`error[bad-equation]`) |

A macro that parses a notation parses it through `Parsing` (`pa:`),
whose parsers each use all of their text or refuse the call, and
writes its parse back to compare with the text (`pa:w_hole`), so
nothing written is silently dropped. Extrusion accounts for every header
word and then requires exactly two coordinates per point and a matching
semicolon count, or exactly one supported letter word. This also prevents
trailing or empty points from being discarded (the Equations case of
2026-10-17); Equations and Tags do so, each refusing with its own
error code (`"bad-equation right" pa:r_eference t`).
[`libs/Parsing/docs/guide.md`](../libs/Parsing/docs/guide.md) builds a
small notation macro this way, one tool at a time.

Every macro here says `## uses: parsed` in its doc block: it parses
the text of its arguments and takes responsibility for using all of
it, rather than X_eTaL's default contract (`## uses: copied`: every
name and number of an argument appears in the expansion, else
`error[unused-argument]`), which a notation in a string cannot meet.

Every macro also declares the shape of call it takes, `## takes:`
(MC31): a side is `text` (a notation the macro reads), `code` (X_eTaL
the caller writes, which the caller marks `c"..."` so it is lexed with
the file and checked; the `string-kind` lint says when a plain string
is passed there) or `@` (no argument). The code sides here: Check's
`c_ases<` takes the function on its left (`c"u:c_lamp" ch:c_ases< "5
-> 5"`), Csv's `c_olumns<` the table on its right (`"city:text"
cs:c_olumns< c"t"`); Equations, Graphs, Dates, Polynomials, Bits and
Tags take text. A notation side's drawing (`## takes: text notation`,
`## draws: e:t_ex<`, MC32) waits for X_eTaL step 154
(docs/xetal-asks.md).

They use what X_eTaL 6239aad gives macro libraries: `@` on a side
that takes no argument (MC22), errors of their own with `[]R_EJECT`
(MC20), their own library's functions imported by path (MC23).
Each has a demo of its purpose (`demos/literals.xtl`,
`demos/notation.xtl`, `demos/stations.xtl`, in the live demo too,
where Expand shows the expansion) and a test of the compile-time error
(`tests/impossible.xtl`, `tests/malformed.xtl`, `tests/badname.xtl`);
every program that calls a library's macro also pins its expansion
(`expand-*.rgt`, `xetal expand`). The gate checks every `.xtlm` with
`xetal type` (each macro `Char -> Char -> Char` or
`Unit -> Char -> Char`). `just asks-upstream REF` still builds any ref
of `../X_eTaL` to try a lane.

Not here: regular expressions. A regex engine is a large standard
with a long tail of semantics (Unicode classes, case folding, match
order, captures) and performance guarantees (linear time); a
reimplementation in X_eTaL would be a new, untested dialect. It belongs
in X_eTaL-extensions on the Rust `regex` crate, where it is already
planned (`Regex`, `rx:`; the crate builds for wasm32, so it can run in
the browser too). A macro checking a pattern when the program is
compiled would go beside that facade there, if a macro body may call
an extension while expanding; otherwise the crate reports a bad
pattern at first use.

Set aside: Control (`x:c_ase<`, `x:w_hen<`, `x:l_et<`): conveniences a
guarded function already gives; its design is in the git history
(before this page).

## Upstream (X_eTaL v0.1.0, 512b3ee, the known-good commit)

X_eTaL runs macro libraries (`.xtlm`, X1) with `@` for no argument
(X12), errors of their own by `[]R_EJECT` (X13) and imports of their
own `.xtl` by path (X14); its system macros, in `lib/System.xtlm`, are
the general ones this page proposed: `f_ormat<` (interpolation),
`d_bg<`, `a_ssert<`, `p_anic<`, `i_nclude<`, `c_fg<` (conditional
compilation, X11), `l_ine<`, `f_ile<`, `e_rror<`, besides `i_f<`,
`u_nless<`, `e_ach<` and `u_se<`. The domain macros here use only what
they need; none of them repeats a system macro.

## The system macros used here, and why

Each where it solves a problem a function cannot, and nowhere else:

| Macro | Where | The problem it solves |
| ----- | ----- | --------------------- |
| `i_nclude<` | Csv's `cities` demo: `data := @ i_nclude< "cities.csv"` | the data file is built into the program when it is compiled, so it runs with no file access, in a terminal or the browser (a function cannot read the source tree at compile time) |
| `p_anic<` | guards in eleven libraries (a singular matrix, a month of 13, dealing more than there are, ...) | misuse stops with a message naming the bad value, located at the library's line, instead of an obscure error from deep inside (X_eTaL has no raise of its own otherwise) |
| `f_ormat<` | Format's `invoice` (the tax line) and Random's `dice` (each row) | text of several pieces written as it reads, each value in braces, instead of a chain of `c_at`; the format string is checked before the program runs. A label and one value stay `"label " c_at value` |

Not used: `d_bg<` and `a_ssert<` (debugging aids; the tests are
goldens and Check's lines, and a demo has nothing to debug), `c_fg<`
(nothing here differs between the terminal and the browser), `l_ine<`,
`f_ile<` and `e_rror<` (the domain macros refuse calls with
`[]R_EJECT`, which names the code; `e_rror<` would add nothing).

## What the macros taught (asks for X_eTaL)

Found by running these macros on the lane, filed in
[`xetal-asks.md`](xetal-asks.md):

- X11: what a macro may know while expanding (the platform, flags),
  and an include macro; needed for conditional compilation.
- X12 (landed, 6239aad: `@`): a call with nothing on the left: `@ d_bg< "x"` or
  `d_bg< "x"` are `bad-macro-call`; `""` on the left works.
- X13 (landed, 6239aad: `[]R_EJECT`): a macro reporting its own compile error: a bad literal today
  expands to an undefined name (`noSuchDate20260230`) or the body fails
  (`the macro ... failed: division by zero`).
- X14 (landed, 6239aad: import by path): a `.xtlm` cannot call its own library's functions (`l:` is
  refused, importing itself is a cycle) nor name the importer's alias
  in what it writes, so `d_ate<` repeated Dates' day arithmetic.
- X15 (open): an error from `[]R_EJECT` is located by byte range only,
  not file, line and column.
