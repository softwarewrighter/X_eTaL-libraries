# Args

A program's arguments: flags, options with values, a `-N` count, help,
and the operands left.

```
"ar:" u_se< "Args"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `ar:` is the
recommended alias.

Every function reads a list of words, boxed texts: a program's
arguments as X_eTaL gives them (`[]ARGS`, the words after the
program's file, in X_eTaL 27387883 or later), or a list written out
(`"-n" "5" "notes.txt"`) to test with. As with X_eTaL's built-ins, the
option goes on the left and the words on the right: `"-n" ar:v_alue w`.

Options are read only before a `--`: every word after it is an
operand, even one that starts with a dash. A word is an option when it
is a dash followed by something (`-v`, `--verbose`); a lone `-` is an
operand.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `f ar:f_lag? w` | `Truthy a => Char -> Box Char -> a` | 1 when the option `f` (`"-v"`, `"--verbose"`) is among the words |
| `ar:h_elp? w` | `Truthy a => Box Char -> a` | 1 when `-h` or `--help` is among the words |
| `f ar:v_alue w` | `Char -> Box Char -> Char` | the value given to `f`: the word after it (`-n 5`) or after its `=` (`-n=5`); `error[args]` naming `f` when it has none |
| `(f, d) ar:o_r w` | `(Char, Char) -> Box Char -> Char` | the value given to `f`, or the default `d` when `f` is not given |
| `d ar:c_ount w` | `Int -> Box Char -> Int` | the `N` of the first `-N` word (a dash and digits, as `head -20`), or the default `d` |
| `opts ar:r_est w` | `Box Char -> Box Char -> Box Char` | the operands: the words that are neither options nor the value after one of the options in `opts` (those that take a value), then every word after `--` |

A value is text: read a number from it with `n_umbers`. `opts` is a
list of words; one option alone is `(e_nclose "-n")`.

## Examples

From `../tests/basics.xtl`, with
`w := "-v" "-n" "5" "--sep=," "-20" "a.txt" "--" "-x" "b.txt"`
(nested results drawn as `xetal --ascii` draws them):

```
      "-v" ar:f_lag? w
1
      ar:h_elp? "a.txt" "--help"
1
      "-n" ar:v_alue w
5
      "--sep" ar:v_alue w
,
      ("-k", "10") ar:o_r w
10
      10 ar:c_ount w
20
      ("-n" "--sep") ar:r_est w
.>---------------------.
| .>----. .>-. .>----. |
| |a.txt| |-x| |b.txt| |
| '-----' '--' '-----' |
'e---------------------'
```

An option given last, with nothing after it (`../tests/reject-value.xtl`):

```
      "-n" ar:v_alue "f.txt" "-n"
error[args]: -n needs a value
```

## A command-line program: head

`../demos/head.xtl` is a real command: it reads its own arguments,
`[]ARGS`, with Args, and prints the first lines of a file, as head(1)
does. With xetal on `PATH` and this library on `XETAL_PATH`:

```bash
export XETAL_PATH=/path/to/X_eTaL-libraries/libs/Args/src
xetal run libs/Args/demos/head.xtl notes.txt         # the first 10 lines
xetal run libs/Args/demos/head.xtl -3 notes.txt      # the first 3
xetal run libs/Args/demos/head.xtl -n 4 notes.txt    # the first 4
xetal run libs/Args/demos/head.xtl notes.txt -n=2    # options may follow FILE
xetal run libs/Args/demos/head.xtl --help            # the usage
```

With no words it prints the usage; more than one FILE prints it as an
error. Its main
function:

```
u:m_ain := { w ->
  0 = t_ally w ? usage
  ar:h_elp? w ? usage
  f := (e_nclose "-n") ar:r_est w
  1 != t_ally f ? []P_ANIC usage
  n := f_loor f_irst n_umbers ("-n", f_ormat 10 ar:c_ount w) ar:o_r w
  n u:h_ead []N_GET d_isclose f_irst f
}

u:m_ain []ARGS
```

`-n N` wins over `-N`, which wins over the default 10: `ar:c_ount`
gives the `-N` or 10, and `ar:o_r` gives `-n`'s value or that.

## Another command line, written out

`../demos/command-line.xtl` reads a head-like command line, `[-N]
[--sep S] FILE` with `-h` and `--help`:

```
u:r_ead := { w ->
  ar:h_elp? w ? "usage: head [-N] [--sep S] FILE"
  f := (e_nclose "--sep") ar:r_est w
  1 != t_ally f ? "error: give one FILE"
  n := 10 ar:c_ount w
  s := ("--sep", "|") ar:o_r w
  "lines " c_at (f_ormat n) c_at ", separator " c_at s c_at ", file " c_at d_isclose f_irst f
}
```

The demo writes its command lines out, to show four at once;
`u:r_ead []ARGS` would read the program's own.

## Demos

- [`demos/head.xtl`](../demos/head.xtl): head(1) in X_eTaL, its
  command line read from `[]ARGS`: `-N`, `-n N`, `-h`, `--help`, FILE.
- [`demos/command-line.xtl`](../demos/command-line.xtl): a head-like
  command line read four ways (options, defaults, help, a mistake).

## Provenance

Written for X_eTaL-libraries after X_eTaL gave programs their
arguments (`[]ARGS`, its decision QD10). The conventions (`-h` and
`--help`, `--` ending the options, `-n 5` and `-n=5`, head's `-N`) are
the common Unix and GNU ones; no code was copied.
