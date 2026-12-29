# Bqn

Macros only: BQN notation, read from a string when the program is
compiled and written as the X_eTaL it means.

```
"bqn:" u_se< "Bqn"
```

The glyph table, examples and limits are on
[docs/bqn-macros.md](../../docs/bqn-macros.md) (it shows BQN's
characters, which this page, kept ASCII for GitHub, does not).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the macro library, `Bqn.xtlm` |
| [`docs/`](docs/README.md) | the reference: the macros, what is read and refused |
| [`demos/`](demos/) | programs that use it |
| [`tests/`](tests/) | reg-rs baselines: the test programs, each refusal, the pinned macro types (`types.rgt`), the demos (`demo-*.rgt`) and what each program expands to (`expand-*.rgt`) |

```bash
just demo Bqn             # run its demos
just expand Bqn example   # each BQN line and the X_eTaL it became
just run Bqn              # run its test programs
just test-lib Bqn         # check every baseline
```
