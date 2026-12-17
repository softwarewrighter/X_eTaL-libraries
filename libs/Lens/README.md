# Lens

Reading and changing one part of a nested value: lenses, pairs of a
getter and a setter that compose into a path to the part.

```
"le:" u_se< "Lens"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Lens.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, provenance |
| [`demos/`](demos/) | programs that use it: `order.xtl`, corrections to an order with an address and a list of lines |
| [`tests/`](tests/) | reg-rs baselines: the test programs (`laws.xtl` checks the lens laws), the pinned export types (`types.rgt`) and the demos (`demo-*.rgt`) |

```bash
just demo Lens         # run its demos
just run Lens          # run its test programs
just test-lib Lens     # check every baseline
```
