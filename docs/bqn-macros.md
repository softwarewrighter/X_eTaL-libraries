# BQN in X_eTaL: the Bqn macros

`"bqn:" u_se< "Bqn"` reads BQN notation from a string when the program
is compiled and writes the X_eTaL it means. This page shows BQN's
characters (the library's README pages are ASCII, for GitHub); the
reference is [libs/Bqn/docs/README.md](../libs/Bqn/docs/README.md),
the design shared by every notation library is
[foreign-notations.md](foreign-notations.md).

```
"bqn:" u_se< "Bqn"
N := 10
@ bqn:b_qn< "2×↕N"          ## 0 2 4 ... 18
"z" bqn:d_ef< "≠ \"hello\""  ## z := 5
```

`just expand Bqn example` shows every call and what it became.

## Reading

BQN is read right to left: a function takes everything on its right
as its right argument, and the value on its left, if there is one, as
its left argument; functions have no precedence among them, so `2×3+4`
is 14. Values are numbers (`¯3` for minus three, `0.5`, `π`), strings
(`"abc"`), characters (`'a'`), the program's own values by name, and
lists: `1‿2‿3` or `⟨1, 2, N⟩`. A list of numbers or characters is flat;
a list of strings holds boxed strings. Every range, index, grade and
index-of counts from 0, as BQN's do; the code shifts them to X_eTaL's
1, so each value is BQN's.

Each function is written as the X_eTaL below, with its argument (⍵)
and its left argument (⍺) written in, parenthesized, so the code keeps
BQN's order. Where an argument is used twice, the code binds it once
in a lambda.

## One argument

| Glyph | BQN's name | X_eTaL (⍵ the argument) |
| ----- | ---------- | ------ |
| `+` | conjugate | `(⍵)` |
| `-` | negate | `(n_eg ⍵)` |
| `×` | sign | `({ v -> (v > 0) - v < 0 } ⍵)` |
| `÷` | reciprocal | `(1.0 / ⍵)` |
| `⋆` | exponential | `(e_xp ⍵)` |
| `√` | square root | `(s_qrt ⍵)` |
| `⌊` | floor | `(f_loor ⍵)` |
| `⌈` | ceiling | `(c_eiling ⍵)` |
| `\|` | absolute value | `(a_bs ⍵)` |
| `¬` | not | `(1 - ⍵)` |
| `≠` | length | `(t_ally ⍵)` |
| `≢` | shape | `(s_hape ⍵)` |
| `⥊` | deshape | `(r_avel ⍵)` |
| `↕` | range | `((r_ange ⍵) - 1)` |
| `⌽` | reverse | `(r_ev ⍵)` |
| `⍋` | grade up | `((g_rade ⍵) - 1)` |
| `⍒` | grade down | `((g_rade n_eg ⍵) - 1)` |
| `∧` | sort up | `(s_ort ⍵)` |
| `∨` | sort down | `(r_ev s_ort ⍵)` |
| `/` | indices | `({ v -> v r_eplicate (r_ange t_ally v) - 1 } ⍵)` |
| `⊑` | first | `(f_irst r_avel ⍵)` |
| `⍷` | deduplicate | `(u_nique ⍵)` |
| `⊢` | identity | `(⍵)` |
| `⊣` | identity | `(⍵)` |
| `<` | enclose | `(e_nclose ⍵)` |
| `⍉` | transpose | `({ v -> 2 < r_ankOf v ? @ p_anic< "bqn: transpose of rank 3 or more is not read"; o_\ v } ⍵)` |
| `⊏` | first cell | `(1 s_elect ⍵)` |
| `∊` | mark firsts | `({ v -> (v i_ndexOf v) = r_ange t_ally v } ⍵)` |
| `⊐` | classify | `({ v -> ((u_nique v) i_ndexOf v) - 1 } ⍵)` |
| `↑` | prefixes | `({ v -> '{ k -> k t_ake v } m_ap (r_ange 1 + t_ally v) - 1 } ⍵)` |
| `↓` | suffixes | `({ v -> '{ k -> k d_rop v } m_ap (r_ange 1 + t_ally v) - 1 } ⍵)` |
| `∾` | join | `(e_nlist ⍵)` |
| `>` | merge | `(m_ix ⍵)` |

## Two arguments

| Glyph | BQN's name | X_eTaL (⍺ left, ⍵ right) |
| ----- | ---------- | ------ |
| `+` | add | `(⍺ + ⍵)` |
| `-` | subtract | `(⍺ - ⍵)` |
| `×` | multiply | `(⍺ * ⍵)` |
| `÷` | divide | `(⍺ / ⍵)` |
| `⋆` | power | `(⍺ ^ ⍵)` |
| `√` | root | `(⍵ ^ 1.0 / ⍺)` |
| `⌊` | minimum | `(⍺ m_in ⍵)` |
| `⌈` | maximum | `(⍺ m_ax ⍵)` |
| `\|` | modulus | `(⍵ m_od ⍺)` |
| `¬` | span | `(⍺ { a b -> 1 + a - b } ⍵)` |
| `∧` | and | `(⍺ * ⍵)` |
| `∨` | or | `(⍺ { a b -> a + b - a * b } ⍵)` |
| `=` | equals | `(⍺ = ⍵)` |
| `≠` | not equals | `(⍺ != ⍵)` |
| `<` | less than | `(⍺ < ⍵)` |
| `>` | greater than | `(⍺ > ⍵)` |
| `≤` | at most | `(⍺ <= ⍵)` |
| `≥` | at least | `(⍺ >= ⍵)` |
| `≡` | match | `(⍺ m_atch ⍵)` |
| `≢` | not match | `(1 - ⍺ m_atch ⍵)` |
| `⥊` | reshape | `(⍺ r_eshape ⍵)` |
| `∾` | join to | `(⍺ c_at ⍵)` |
| `↑` | take | `(⍺ t_ake ⍵)` |
| `↓` | drop | `(⍺ d_rop ⍵)` |
| `⌽` | rotate | `(⍺ { n v -> n_ot 0 = r_ankOf n ? @ p_anic< "bqn: rotate by a list of amounts is not read"; n o_- v } ⍵)` |
| `/` | replicate | `(⍺ r_eplicate ⍵)` |
| `⊏` | select | `(⍺ { i v -> ((i m_od t_ally v) + 1) s_elect v } ⍵)` |
| `⊑` | pick | `(⍺ { i v -> n_ot 0 = r_ankOf i ? @ p_anic< "bqn: pick with a list of indices is not read"; ((i m_od t_ally v) + 1) s_elect v } ⍵)` |
| `⊐` | index of | `((⍺ i_ndexOf ⍵) - 1)` |
| `∊` | member of | `(⍺ m_ember? ⍵)` |
| `⊣` | left | `(⍺ { a b -> a } ⍵)` |
| `⊢` | right | `(⍺ { a b -> b } ⍵)` |

## Modifiers, trains and blocks

A modifier makes a function from its operands, as in BQN: a 1-modifier
binds to everything derived on its left (`+´¨` is `(+´)¨`), a
2-modifier to that and the one operand on its right. A value as an
operand is the function that gives that value. The derived function is
written as X_eTaL in BQN's order, so fold is from the right and scan
from the left, whatever the function.

| BQN | name | written with |
|---|---|---|
| `𝔽´ 𝕩`, `𝕨 𝔽´ 𝕩` | fold (from the right; `𝕨` the start) | `r_/` |
| `𝔽˝ 𝕩` | insert (over the first axis) | `r_/` |
| `𝔽` then the backtick | scan (from the left; lists only) | `p_ower` over the items |
| `𝔽¨` | each | `e_ach` |
| `𝔽⌜` | table (alone: the argument with itself) | `t_able` |
| `𝔽˜` | self and swap | the arguments rewritten |
| `𝔽˘ 𝕩` | cells (one argument) | `-1 r_ank` |
| `˙` | constant (of a value) | the value |
| `𝔽∘𝔾` `𝔽○𝔾` `𝔽⊸𝔾` `𝔽⟜𝔾` | atop, over, before, after | the operands' code composed |
| `𝔽⍟n` | repeat `n` times (a number) | `p_ower` |
| `𝔽⎉k 𝕩` | rank (one argument, a number) | `r_ank` |
| `(𝔽 𝔾)`, `(𝔽 𝔾 ℍ)` | atop and fork trains | the operands' code composed |
| `{𝕩 ...}`, `{𝕨 ... 𝕩}` | a block of one expression | a lambda |

A fork's left may be a value (`(1+⊢)`), as in BQN. A block that uses
`𝕨` has no one-argument form. Not read yet: undo `⁼`, `⌾ ⊘ ◶ ⚇ ⎊`,
two-argument cells and rank, `⍟` or `⎉` with a function on the right,
scan of a matrix (stopped when the program runs), `˙` of a function,
blocks of several statements or giving a function, and BQN's `𝕗 𝕘 𝕤`
and capitalized names.

## Refused

Not read yet, refused when the program is compiled (`error[bad-bqn]`,
naming what was found and the text): the modifiers listed above as not
read, assignment (`←`; bind with `d_ef<`), the BQN characters
`⋈ ≍ « » ⊔ ⊒ ! · @ •` and `𝕗 𝕘 𝕤`, and the one-argument forms of
`= ≤ ≥ ≡` and two-argument forms of `↕ ⍉ ⍋ ⍒ ⍷`. A character that is
not BQN (APL's `⍳`, say) is named as such. Malformed text is refused
too: two values side by side (`N N`), a text that is a function
(`+ ×`: apply it to a value), a modifier with no operand, unbalanced
or mismatched brackets, an empty list `⟨⟩`, an unterminated string, a
doubled quote inside a string, a number such as `1.2.3`, a name with
an underline (an X_eTaL function), a name starting with `bqn` (the
names the derived code binds), and the characters `⍺ ⍵ ¦ ¡`, which
the library uses itself. Each over a list of strings is stopped by
X_eTaL's type check, at the call.

Refused when the program runs, by name: a list item that holds an
array (`a‿b` with `b := 4 5`; nested lists are not read yet), rotate
by a list of amounts, pick with a list of indices, and a transpose of
rank 3 or more (BQN moves the first axis to the end; X_eTaL's `o_\`
reverses the axes, which agrees only up to rank 2).

From X_eTaL: BQN has one kind of number, X_eTaL keeps Int and Float
apart, so adding an Int value to a Float value is X_eTaL's type error,
and modulus takes Ints.

## Examples

Each line of `libs/Bqn/tests/basics.xtl` (with `N := 10`), the X_eTaL
it became and its value, as recorded by the library's tests.

### Ranges count from 0, as in BQN

```
↕N
```

becomes `(((r_ange N) - 1))` and gives

```
0 1 2 3 4 5 6 7 8 9
```

```
2×↕N
```

becomes `((2 * ((r_ange N) - 1)))` and gives

```
0 2 4 6 8 10 12 14 16 18
```


### Right to left, with no precedence among functions

```
2×3+4
```

becomes `((2 * (3 + 4)))` and gives

```
14
```

```
(2×3)+4
```

becomes `((((2 * 3)) + 4))` and gives

```
10
```


### Lists: a strand, angle brackets, strings

```
1‿2‿3 + 10
```

becomes `(((1 2 3) + 10))` and gives

```
11 12 13
```

```
⌽ ⟨1, 2, N⟩
```

becomes `} N))))` and gives

```
10 2 1
```

```
⟨"ab", "cd"⟩
```

becomes `(("ab" "cd"))` and gives

```
.>----------.
| .>-. .>-. |
| |ab| |cd| |
| '--' '--' |
'e----------'
```

```
≠ "hello"
```

becomes `((t_ally "hello"))` and gives

```
5
```

```
'a' = "banana"
```

becomes `(((f_irst "a") = "banana"))` and gives

```
0 1 0 1 0 1
```


### Numbers: high minus, a point, pi

```
¯2 + 0.5 × 3
```

becomes `(((n_eg 2) + (0.5 * 3)))` and gives

```
-0.5
```

```
⌊ 100 × π
```

becomes `((f_loor (100 * (p_i @))))` and gives

```
314
```


### One argument

```
- 1‿¯2‿3
```

becomes `} (n_eg 2)) c_at 3)))` and gives

```
-1 2 -3
```

```
× ¯5‿0‿7
```

becomes `} (n_eg 5)) c_at 0 c_at 7)))` and gives

```
-1 0 1
```

```
| ¯5‿0‿7
```

becomes `} (n_eg 5)) c_at 0 c_at 7)))` and gives

```
5 0 7
```

```
¬ 0‿1
```

becomes `((1 - (0 1)))` and gives

```
1 0
```

```
⍋ 30‿10‿20
```

becomes `(((g_rade (30 10 20)) - 1))` and gives

```
1 2 0
```

```
⍒ 30‿10‿20
```

becomes `(((g_rade n_eg (30 10 20)) - 1))` and gives

```
0 2 1
```

```
∧ 3‿1‿2
```

becomes `((s_ort (3 1 2)))` and gives

```
1 2 3
```

```
∨ 3‿1‿2
```

becomes `((r_ev s_ort (3 1 2)))` and gives

```
3 2 1
```

```
/ 2‿0‿1
```

becomes `(({ v -> v r_eplicate (r_ange t_ally v) - 1 } (2 0 1)))` and gives

```
0 0 2
```

```
⊑ 7‿8‿9
```

becomes `((f_irst r_avel (7 8 9)))` and gives

```
7
```

```
⍷ 3‿1‿3‿2‿1
```

becomes `((u_nique (3 1 3 2 1)))` and gives

```
3 1 2
```

```
∊ 3‿1‿3‿2‿1
```

becomes `(({ v -> (v i_ndexOf v) = r_ange t_ally v } (3 1 3 2 1)))` and gives

```
1 1 0 1 0
```

```
⊐ 3‿1‿3‿2‿1
```

becomes `(({ v -> ((u_nique v) i_ndexOf v) - 1 } (3 1 3 2 1)))` and gives

```
0 1 0 2 1
```

```
≢ 2‿3 ⥊ ↕6
```

becomes `((s_hape ((2 3) r_eshape ((r_ange 6) - 1))))` and gives

```
2 3
```

```
⥊ 2‿3 ⥊ ↕6
```

becomes `((r_avel ((2 3) r_eshape ((r_ange 6) - 1))))` and gives

```
0 1 2 3 4 5
```

```
⍉ 2‿3 ⥊ ↕6
```

becomes `} ((2 3) r_eshape ((r_ange 6) - 1))))` and gives

```
0 3
1 4
2 5
```

```
⊏ 2‿3 ⥊ ↕6
```

becomes `((1 s_elect ((2 3) r_eshape ((r_ange 6) - 1))))` and gives

```
0 1 2
```

```
√ 16
```

becomes `((s_qrt 16))` and gives

```
4.0
```

```
÷ 4
```

becomes `((1.0 / 4))` and gives

```
0.25
```


### Two arguments

```
7 | 23
```

becomes `((23 m_od 7))` and gives

```
2
```

```
2 ⋆ 10
```

becomes `((2 ^ 10))` and gives

```
1024
```

```
3 √ 27
```

becomes `((27 ^ 1.0 / 3))` and gives

```
3.0
```

```
3 ⌊ 1‿5‿2
```

becomes `((3 m_in (1 5 2)))` and gives

```
1 3 2
```

```
3 ⌈ 1‿5‿2
```

becomes `((3 m_ax (1 5 2)))` and gives

```
3 5 3
```

```
1‿0‿1 ∧ 1‿1‿0
```

becomes `(((1 0 1) * (1 1 0)))` and gives

```
1 0 0
```

```
1‿0‿1 ∨ 1‿1‿0
```

becomes `(((1 0 1) { a b -> a + b - a * b } (1 1 0)))` and gives

```
1 1 1
```

```
3 ≤ 1‿3‿5
```

becomes `((3 <= (1 3 5)))` and gives

```
0 1 1
```

```
"ab" ≡ "ab"
```

becomes `(("ab" m_atch "ab"))` and gives

```
1
```

```
"ab" ≢ "ab"
```

becomes `((1 - "ab" m_atch "ab"))` and gives

```
0
```

```
3 ↑ ↕N
```

becomes `((3 t_ake ((r_ange N) - 1)))` and gives

```
0 1 2
```

```
¯3 ↓ ↕N
```

becomes `(((n_eg 3) d_rop ((r_ange N) - 1)))` and gives

```
0 1 2 3 4 5 6
```

```
¯2 ⌽ ↕5
```

becomes `} ((r_ange 5) - 1)))` and gives

```
3 4 0 1 2
```

```
2‿0‿1 / "abc"
```

becomes `(((2 0 1) r_eplicate "abc"))` and gives

```
aac
```

```
(⍋ 30‿10‿20) ⊏ "abc"
```

becomes `(((((g_rade (30 10 20)) - 1)) { i v -> ((i m_od t_ally v) + 1) s_elect v } "abc"))` and gives

```
bca
```

```
¯1 ⊏ "abc"
```

becomes `(((n_eg 1) { i v -> ((i m_od t_ally v) + 1) s_elect v } "abc"))` and gives

```
c
```

```
1 ⊑ 7‿8‿9
```

becomes `} (7 8 9)))` and gives

```
8
```

```
"abc" ⊐ "cax"
```

becomes `((("abc" i_ndexOf "cax") - 1))` and gives

```
2 0 3
```

```
"abc" ∊ "cax"
```

becomes `(("abc" m_ember? "cax"))` and gives

```
1 0 1
```

```
1‿2 ∾ 3‿4
```

becomes `(((1 2) c_at (3 4)))` and gives

```
1 2 3 4
```

```
5 ⊣ 6
```

becomes `((5 { a b -> a } 6))` and gives

```
5
```

```
5 ⊢ 6
```

becomes `((5 { a b -> b } 6))` and gives

```
6
```


### A name bound to the value

## Examples with modifiers

Each line of `libs/Bqn/tests/modifiers.xtl` and its value, as recorded
by the library's tests (`bin/xetal expand libs/Bqn/tests/modifiers.xtl` shows the code).

### Fold and insert

```
+´↕N
45
```

```
×´1+↕5
120
```

```
-´1‿2‿3
2
```

```
10 +´ 1‿2‿3
16
```

```
+˝ 2‿3⥊↕6
3 5 7
```


### Scan, from the left

```
+`1‿2‿3‿4
1 3 6 10
```

```
-`1‿2‿3
1 -1 -4
```

```
10 +` 1‿2‿3
11 13 16
```

```
⌈`3‿1‿4‿1‿5
3 3 4 4 5
```


### Each, table, self and swap, cells

```
-¨ 1‿2
-1 -2
```

```
1‿2‿3 +¨ 10‿20‿30
11 22 33
```

```
1‿2‿3 ×⌜ 1‿2‿3
1 2 3
2 4 6
3 6 9
```

```
+⌜ ↕3
0 1 2
1 2 3
2 3 4
```

```
×˜ 5
25
```

```
2 -˜ 10
8
```

```
×˜¨ 1‿2‿3
1 4 9
```

```
+´˘ 2‿3⥊↕6
3 12
```


### Atop, over, before, after

```
-∘× ¯3‿0‿2
1 0 -1
```

```
≠∘⍷ 1‿1‿2‿3‿3
3
```

```
1‿2 +○≠ "abc"
5
```

```
2⊸× 1‿2‿3
2 4 6
```

```
×⟜2 1‿2‿3
2 4 6
```

```
-⊸+ 5
0
```

```
⌽⊸≡ 1‿2‿1
1
```

```
⌽⊸≡ 1‿2‿3
0
```

```
×⟜- 3
-9
```


### Repeat and rank

```
2 ×⍟3 1
8
```

```
1⊸+⍟5 0
5
```

```
+´⎉1 2‿3⥊↕6
3 12
```


### Trains

```
(+´÷≠) 1‿2‿3‿4
2.5
```

```
(1+⊢) 5
6
```

```
(-⌊) 2.7
-2
```

```
2 (+×-) 5
-21
```


### Blocks

```
{𝕩×𝕩} 7
49
```

```
3 {𝕨+𝕩×2} 4
11
```

```
{𝕩+1}¨ 1‿2‿3
2 3 4
```

```
+´{𝕩×𝕩}¨ ↕4
14
```
