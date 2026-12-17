# Args

A program's arguments: flags, options with values, a `-N` count, help,
and the operands left.

```
"ar:" u_se< "Args"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Args.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, provenance |
| [`demos/`](demos/) | programs that use it |
| [`tests/`](tests/) | reg-rs baselines: the test programs, the pinned export types (`types.rgt`) and the demos (`demo-*.rgt`) |

Try a real command, head(1) in X_eTaL, which reads its arguments with
Args (`docs/README.md`, "A command-line program: head"):

```bash
export XETAL_PATH=$PWD/libs/Args/src     # from the repository root
xetal run libs/Args/demos/head.xtl -3 README.md
```

```bash
just demo Args         # run its demos
just run Args          # run its test programs
just test-lib Args     # check every baseline
```
