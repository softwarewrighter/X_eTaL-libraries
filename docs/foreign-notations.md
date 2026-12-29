# Foreign notations: other array languages read by macros

Macro libraries that read the notation of other array languages, one
library per language: Bqn (BQN), then Apl, J, Kq (K and Q) and Uiua,
in that order (docs/plan.md, Sagas 28-32). This page is the design
they share. Each language's own page, `docs/<language>-macros.md`,
shows its glyphs, the X_eTaL each becomes, examples and limits; those
pages may use Unicode, since only READMEs are kept ASCII (for GitHub).

## Why a macro, and why a string

A glyph cannot be X_eTaL source: outside strings and comments source is
ASCII (X_eTaL I1), and a macro's name is an ASCII name, so a macro per
glyph cannot exist. A string may hold any Unicode (ST2), so each
library takes a whole expression as a string. The macro reads it when
the program is compiled, which is what a macro is for here (reading an
embedded notation, docs/macros.md, purpose 2): a text it cannot read
stops the compiler at the call, by name, and what it reads becomes
ordinary X_eTaL. `just expand` shows the X_eTaL of every line, so each
library also teaches X_eTaL to a reader of the other language.

## Call shapes

- `@ lang:f< "text"`: the expression's value, where the call stands.
- `"name" lang:d_ef< "text"`: `name := ` that value, a definition
  (creating a name, the macro rule's purpose 4).

The macro's own name is the language's (`bqn:b_qn<`, `apl:a_pl<`);
the alias is the library's, recommended as the language's name.

## Rules

1. **Names pass through.** A name in the text is the program's own
   X_eTaL value, unchanged; numbers, strings and parentheses are read
   as the language writes them.
2. **Refuse, never guess.** What a library does not read is refused
   with its name and the text (`error[bad-<lang>]`): a character that
   is not the language's, one of the language's not read yet, a
   construct the subset leaves out, malformed text. What can only be
   known when the program runs (whether a list item holds an array, a
   list of rotation amounts) is checked then, and a failure names
   itself (`<lang>: ...`). A library never writes code whose value
   could differ from the language's on what it accepts.
3. **The value is the language's.** Index origins are shifted (BQN, J,
   K count from 0; X_eTaL and APL from 1), and every function keeps
   its argument order, so the value is what the language would give.
4. **Explicit axes.** The code names its axis. First-axis functions
   (BQN's, APL's first-axis forms) are X_eTaL's first-axis defaults.
   APL's last-axis defaults (reduce, reverse, rotate, catenate) need
   no rank known at compile time: X_eTaL's `r_ank` counts cells from
   the last axes, as APL's rank does, so `1 '{ '+ r_/ _r } r_ank x`
   reduces along the last axis of x whatever its rank. An explicit
   axis (APL's bracket axis, J's rank) is written as the matching
   subscript or rank.
5. **A subset first.** Each library starts with values, lists,
   parentheses and the primitive functions, then the modifiers,
   operators or adverbs, then blocks and trains; each page lists what
   is read and what is refused.
6. **Types are X_eTaL's.** An X_eTaL array holds one kind of item and
   keeps Int and Float apart, so a mixed list is refused and an Int
   added to a Float is X_eTaL's type error, reported at the call.

## Showcase

Each language's saga ends with the classic compact solutions its users
show (Conway's Life, Project Euler problems, Advent of Code puzzles
with their input in the demo, a prime sieve, FizzBuzz, frequency
counts), each a demo with the original line, its X_eTaL and its value,
recorded by the tests, and the limits met on the way.

## Pages

READMEs (the library's README and its docs page) stay ASCII so GitHub
renders them; they say what the library reads and refuses and link to
`docs/<language>-macros.md`, which shows the glyphs and is generated
from the library's own tables and recorded test output. A README that
needs to show glyphs uses a screen capture; an `.org` file, published
as HTML and PDF, may carry them too.

## Per language

- **BQN** (libs/Bqn, docs/bqn-macros.md): leading-axis, as X_eTaL is;
  0-origin; strands, lists, the primitive functions first, then
  modifiers (functions as template pairs a modifier derives from),
  trains and blocks.
- **APL**: 1-origin; last-axis defaults through `r_ank` (rule 4);
  dfns with their left and right argument names; bracket axis.
- **J**: ASCII, but still in a string (it clashes with X_eTaL's
  lexing); 0-origin; a two-function train is a hook, not an atop.
- **K and Q**: a numeric subset and Q's words; dictionaries, tables
  and queries refused.
- **Uiua**: stack code whose glyphs have fixed arities, tracked by the
  macro and rebuilt as expressions; straight-line code only.
