# Bqn

Bqn: macros only -- `b_qn<` and `d_ef<`, BQN notation read when the
program is compiled and written as the X_eTaL it means.

```
"bqn:" u_se< "Bqn"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `bqn:` is the
recommended alias.

BQN's characters cannot be X_eTaL source (outside strings and comments
source is ASCII), so a BQN expression is written as a string and read
by a macro. The macro checks the notation when the program is compiled:
a text it cannot read stops the compiler at the call, by name, and what
it reads becomes ordinary X_eTaL, which `just expand` shows. Reading
an embedded notation at compile time is what a macro is for here
(docs/macros.md); a function would read the text only when the program
runs. This page is ASCII, as every README here is, so the glyphs, each
one's X_eTaL and worked examples are on
[docs/bqn-macros.md](../../../docs/bqn-macros.md).

## Macros

| Macro | Call | Gives |
| ----- | ---- | ----- |
| `bqn:b_qn<` | `@ bqn:b_qn< "..."` | the expression's value |
| `bqn:d_ef<` | `"name" bqn:d_ef< "..."` | `name := ` the value, a definition |

Both have the type `Char -> Char -> Char` of a macro (`Unit` on the
left of `b_qn<`, since nothing goes there).

## What is read

- **Values:** numbers (BQN's high minus for negatives, a decimal
  point, pi), strings in double quotes, a character in single quotes,
  and the program's own X_eTaL values by name (letters and digits, or
  a namespace and a name, as `a:b`).
- **Lists:** a strand of values tied with BQN's tie, or items between
  angle brackets separated by commas or diamonds. A list of numbers or
  of characters is flat; a list of strings is a list of boxed strings,
  as X_eTaL nests them.
- **Functions:** BQN's primitive functions with one argument and with
  two (the table on docs/bqn-macros.md), applied right to left with no
  precedence among them, as BQN reads them, and parentheses.
- **Counting from 0:** BQN's ranges, indices, grades and index-of
  count from 0; the code shifts them to X_eTaL's 1, so the value is
  BQN's. A negative index counts from the end, as in BQN.
- **Modifiers:** fold and insert, scan (of a list), each, table, self
  and swap, cells, constant, atop, over, before, after, repeat a
  number of times and rank (one argument), each written with the
  X_eTaL built-in that does the same (`'+ r_/`, `e_ach`, `t_able`,
  `p_ower`, `r_ank`) and in BQN's order: a fold goes from the right
  and a scan from the left, whatever the function. They bind as in
  BQN, a 1-modifier to everything on its left, a 2-modifier to that
  and one operand on its right; a value as an operand is the function
  that gives it.
- **Trains:** two functions in parentheses are an atop, three a fork
  (a fork's left may be a value), longer trains folded from the right.
- **Blocks:** a block of one expression using the right argument, or
  the left and the right; it becomes a lambda.

## What is refused (for now)

Refused by the compiler, with the text, under `error[bad-bqn]`:

- undo and the other modifiers not read yet (the BQN page lists
  them), repeat or rank with a function on the right, two-argument
  cells and rank, a block of several statements or giving a function,
  and BQN's own names for operands and functions;
- a character that is not BQN, or a BQN character not read yet (the
  message says which);
- two values side by side with nothing between them, a text that is a
  function (apply it to a value), a modifier with no operand, brackets
  that do not balance or match, an empty list, a string with no
  closing quote or with a doubled quote inside it, a number such as
  `1.2.3`;
- a name with an underline (an X_eTaL function), a name starting with
  `bqn` (the names the derived code binds), and the four characters
  the library itself uses as marks (the page lists them).

Each over a list of strings is stopped by X_eTaL's type check at the
call, since `e_ach` reads a flat array.

Refused when the program runs, by name (`error[panic]`, "bqn: ..."):
an item of a list that holds an array (nested lists are not read yet),
a scan of a matrix, rotate by a list of amounts, pick with a list of
indices, and a transpose of rank 3 or more (BQN's moves the first axis to the end;
X_eTaL's reverses the axes, so the two agree only up to rank 2).

## Limits that come from X_eTaL

BQN has one kind of number; X_eTaL keeps Int and Float apart. A value
that BQN computes the same either way does here too (division and
roots give a Float), but adding an Int value to a Float value is
X_eTaL's type error, reported at the call. Modulus (`m_od`) takes
Ints.

## Examples

Every example, the BQN line, the X_eTaL it became and its value, is
on [docs/bqn-macros.md](../../../docs/bqn-macros.md), copied from this
library's recorded test output (`../tests/basics.out`,
`../tests/expand-basics.out`, `../tests/modifiers.out`).

## Demos

- [`demos/example.xtl`](../demos/example.xtl): scores ranked, the best
  three, a count of those who passed, a word's vowels, the mean (a
  fork) and the running best (a scan).

## Provenance

Written for X_eTaL-libraries from BQN's documented behavior (the BQN
specification and documentation by Marshall Lochbaum,
https://mlochbaum.github.io/BQN/); no code was copied. Proposed by
X_eTaL's agent with a 15-line APL prototype, reimplemented here.
