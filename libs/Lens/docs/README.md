# Lens

Reading and changing one part of a nested value: lenses, pairs of a
getter and a setter that compose into a path to the part.

```
"le:" u_se< "Lens"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `le:` is the
recommended alias.

Replacing one part of a tuple is a short function. Replacing a part of
a part of a part means taking every level apart and building each one
again around the new part. A lens does that once: it is a tuple of two
functions for one part of a whole,

- a getter, which takes the whole and gives the part, and
- a setter, which takes the new part on its left and the whole on its
  right and gives a copy of the whole with that part.

Two lenses, one inside the other, make a lens (`le:i_n`), so the path
to a deep part is written once and then used to read it, replace it or
apply a function to it. Nothing is changed in place: each update gives
a new value, and the old one stays.

A plain array needs no lens for its own items: `s_elect` reads them
and `a_mend` replaces them. Lenses are for tuples, boxed lists and
arrays inside one another.

## Functions

In the types, a lens on a part `b` of a whole `a` is
`(a -> b, b -> a -> a)`; the checker prints it a little more generally,
with a letter for the new part's type of its own.

| Function | Type | What |
| -------- | ---- | ---- |
| `lens le:g_et s` | `(a -> b, c) -> a -> b` | the part of `s` the lens reaches |
| `(lens le:p_ut v)_ s` | `(a, b -> c -> d) -> b -> c -> d` | a copy of `s` with `v` as that part |
| `(lens le:o_ver 'f)_ s` | `(a -> b, c -> a -> d) -> (b -> c) -> a -> d` | a copy of `s` with `f` applied to that part |
| `outer le:i_n inner` | `(a -> b, c -> a -> d) -> (b -> e, f -> b -> c) -> (a -> e, f -> a -> d)` | the lens to the part `inner` reaches in the part `outer` reaches |
| `le:a_t k` | `Int -> (Box a -> a, a -> Box a -> Box a)` | what is in box `k` of a boxed list |
| `le:c_ells k` | `Int -> (a -> a, b -> b -> b)` | the items of a plain array at the positions `k`, one or many; a matrix's rows |
| `le:e_very lens` | `(a -> b, c -> d -> e) -> (Box a -> b, c -> Box d -> Box e)` | one number (or character) in every box of a list, together as a plain array |
| `le:e_veryBox lens` | `(a -> b, c -> d -> e) -> (Box a -> Box b, Box c -> Box d -> Box e)` | the same for a part that is an array or a tuple: the parts as a boxed list |

`le:p_ut` and `le:o_ver` are curried: the group applied to the whole
is written with the underline, `(lens le:p_ut v)_ s`.

Because `le:e_very` gives the parts as one plain array, the function
given to `le:o_ver` works on all of them at once: `c * 10`, not a loop.

## Making a lens

`le:a_t`, `le:c_ells`, `le:e_very` and `le:e_veryBox` make the lenses
for arrays. The lens for a tuple's part is written with two patterns:

```
count := ('{ (_, c) -> c }, '{ v (n, _) -> (n, v) })
```

or by Tags, which writes one for each part it names:
`@ tg:p_arts< "Line: name count"` defines `lineName` and `lineCount`
with the getters and setters ([Tags](../../Tags/docs/README.md)).

## Examples

From `../tests/basics.xtl`, an order of a customer, an address and a
boxed list of lines, each a name and a count:

```
      order := ("ann", ("Elm St", "Salem"), (e_nclose ("pen", 2)) c_at e_nclose ("ink", 5))
      (address le:i_n city) le:g_et order
Salem
      second := lines le:i_n (le:a_t 2) le:i_n count
      second le:g_et order
5
      (second le:o_ver '{ c -> c * 10 })_ order
(1: ann
, 2: (Elm St, Salem)
, 3:
 .>-----------------------.
 | .--------. .---------. |
 | |(pen, 2)| |(ink, 50)| |
 | 'e-------' 'e--------' |
 'e-----------------------'
)
      counts := lines le:i_n le:e_very count
      counts le:g_et order
2 5
```

Plain arrays, the negative items of a vector and one cell of a matrix:

```
      ((le:c_ells w_here v < 0) le:p_ut 0)_ v
3 0 4 0 5
      cell := (le:c_ells 2) le:i_n le:c_ells 3
      (cell le:p_ut 0)_ M
1 2 3
4 5 0
```

## The laws

A getter and a setter that belong together satisfy three laws, and
then a path made of them does too. `../tests/laws.xtl` checks them for
every function here that makes a lens:

1. What was put is what is got.
2. Putting back the part that is there changes nothing.
3. A second put replaces the first.

A lens you write yourself is not checked: a setter that puts the new
value in another part than the getter reads breaks the first law.

## What is checked, and when

| Mistake | Caught | Example |
| ------- | ------ | ------- |
| a new part of another type in a list of texts or numbers | when the program is checked: `error[type-mismatch]` | `../tests/reject-type.xtl` |
| a position that is not there | when it runs: `error[index]` | `../tests/reject-position.xtl` |
| `le:e_very` given another number of new parts than there are items | when it runs: `error[shape-mismatch]`; one part alone goes to every item | `../tests/reject-count.xtl` |

## Limits

- A lens bound to a name serves one type of whole in a program: after
  `count le:g_et ("pen", 2)`, the same `count` is refused a
  `("pen", 2.5)`. Write a second lens for the second type.
- `le:c_ells` with one position twice breaks the first law when the two
  new items differ.
- The type of `le:a_t` is printed with `Never` for its items at this
  X_eTaL (ask X25, [docs/xetal-asks.md](../../../docs/xetal-asks.md));
  it runs, and its uses are checked, as the table says.
- An update that keeps the old whole copies each list on the path. A
  chain of updates that keeps only the last one does not: 200 updates
  of one item in a list of 200,000 took no measurable time, as with
  `a_mend` itself. `le:e_very` calls the lens once per item, about 0.5
  seconds for a list of that length.

## Demos

- [`demos/order.xtl`](../demos/order.xtl): an order corrected four ways
  (the city in its address, one line's count, every price), each path
  written once, with the lenses of the named parts written by Tags
  (`just demo Lens order`).

## Provenance

| Functions | After |
| --------- | ----- |
| `g_et`, `p_ut`, `o_ver`, the laws | the lenses of Foster et al., "Combinators for Bidirectional Tree Transformations" (POPL 2005), and Haskell's `view`, `set` and `over` |
| `i_n` | composition of lenses as getter and setter pairs; J's `&.>` and APL's `@` for the update under a selection |
| `e_very`, `e_veryBox` | Haskell's `traverse` as an optic, here a lens on the whole array of parts |

From a prototype by X_eTaL's agent (2026-12-16). Written for
X_eTaL-libraries; no code copied.
