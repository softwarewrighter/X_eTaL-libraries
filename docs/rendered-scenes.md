# Rendered scenes

The live demos have two image sizes. The recorded presentation image
appears immediately, with its native resolution and sample count in its
caption. The landing page shows a scene gallery before the introductory
code and catalog. Graphics libraries open on their presentation-backed
example; explicit diagnostic links retain a clearly labeled reference.

The polished reference stays visible while editing and after Run. Open
Explore the program to read the source. Run small test executes the
small demo, with its low-resolution image inside a closed Show the small
test render panel. Open that panel when inspecting test output. Reset restores
the original program and clears the quick output.

The larger image uses the same geometry, materials, camera and rendering
functions as the demo. It traces new rays at the stated resolution;
it does not enlarge the quick render. Original polygonal letter shapes
and hard point-light shadow boundaries remain geometric features.

These are the published presentation settings. A diagnostic without its
own presentation shows a clearly labeled reference from the library's
default scene. Low-resolution output remains opt-in. Each presentation
states its native resolution and sample count in its caption.

| Demo | Presentation pixels | Samples per pixel |
| ---- | ------------------- | ----------------- |
| Scene/logo | 640 by 320 | 4 |
| Extrusion/logo | 800 by 200 | 4 |
| RayTrace/diagnostic | 640 by 426 | 4 |
| Glass/example | 640 by 360 | 64 |
| Glass/cap-convergence | 640 by 480 | 64 |

The Glass/example presentation selects the top 360 rows of its 640 by 480
camera raster, retaining the complete sphere, panel and shadow while
omitting extra lower foreground. Ray coordinates and samples are
unchanged; this is a native camera window, with no image scaling.
The manifest records both camera dimensions and output dimensions.

Glass/example is the presentation-backed lens/area scene. The former
basic example is now Glass/cap-convergence, a numerical diagnostic with a
presentation of its own. The Philox-based example stays the library's
default. Older links to #Glass/lens-area still open that same scene.

The cap-convergence presentation does not number its paths 0, 1, 2, ... as
the small demo does. `gl:u_niform` multiplies the path key by a constant,
so consecutive keys give evenly spaced samples, and a first 64-sample
render showed them as vertical bands. The presentation takes each path's
key from Random's Philox instead: the word for [pixel, sample,
4294967295, 0] under seed 123, modulo 2147483646, the size of
`gl:u_niform`'s key range. Each path then starts at an unrelated state of
the same generator. The modulus favors 4 of the keys by one part in two,
too few to show. On a 128 by 96 crop of the sphere at 64 samples per
pixel, the correlation of one pixel's noise with the next one's fell from
0.84 to -0.04 down and from -0.76 to -0.05 across, with the same mean
(92.1 and 92.0 of 255). Glass, its
`gl:u_niform` and the demo's recorded numbers are unchanged.

The keys are also stratified. The only random choices in a path are
reflect or refract at an interface, and the first two (entering and
leaving the sphere) carry most of the noise inside it. `gl:u_niform`
draws interaction k from the state 48271^(k+2) x modulo 2147483647, so a
key can be chosen for the values it gives: each pixel's 64 samples put
their first choice once in each of 64 strata of (0,1) and their second
once in each of 64 (a second permutation of the strata), each jittered
within its stratum by a Philox word (seeds 123 and 124). Both
permutations are shifted per pixel by a Philox word of the pixel alone:
a first render shifted them by multiples of the pixel number, and since
a row is 640 pixels, a multiple of 64, every pixel of a column had the
same strata, seen as faint vertical streaks. The first state
z0 is set in its stratum; adding d = ceil(gap / 48271) moves the second
state into its own while z stays in the first's stratum. The key is
x - 1 - 123, x = z times the inverse of 48271^2. The estimate stays
unbiased: on three strips inside the sphere, two seeds each, the mean
was 0.347 to 0.352 (display value 0 to 1) both ways, and the noise
(the standard deviation of the difference of two seeds, over the square
root of 2) fell from 9.3% and 10.3% of the mean to 2.9% to 3.3%, about
what 12 times as many samples would give.

Film samples use a centered square subpixel grid. X_eTaL averages
linear RGB before RayTrace applies exposure and the sRGB transfer.
The lens/area program retains deterministic Philox lens and transport
samples.
The presentation lens/area path cap is 16, versus 4 in the quick demo.
This does not add caustics, dispersion or bloom. Finite sampling can
still leave noise, especially around glass and soft shadows.

The live tests use deliberately small workloads: Glass is 8 by 6 at one
sample per pixel, Scene is 8 by 4, Extrusion is 40 by 10, and RayTrace is
32 by 24. Glass traces 48 paths instead of the previous 6144. The displayed
run time measures evaluator execution. Source formatting and macro inspection
are cached until the source changes. Larger edited sizes cost more time.
The cap-convergence button says Run diagnostic because it runs a heavier
numerical exercise.

## Reproduce

From the repository root, with the pinned evaluator built:

```sh
just xetal
just presentation-scene Scene/logo
just presentation-scene Extrusion/logo
just presentation-scene RayTrace/diagnostic
just presentation-scene Glass/example
just presentation-scene Glass/cap-convergence
just check-presentations --require-all
```

The default renderer uses eight worker processes, launched by a Python
thread pool. Use `--jobs 4` to reduce CPU use. Set `--chunk 1024` for
opaque scenes or `--chunk 128` for glass to bound evaluator batches.
These are offline CPU renders. High-sample glass images can take hours;
they are deliberately outside the regression test time limit.

Interrupted jobs resume verified chunks under `work/presentation/`.
New invocations freeze their template and copy library sources into a
content-addressed snapshot there, so unrelated workspace edits cannot
change a running job's implementation.
Each chunk records its exact executed X_eTaL source, dependency/source
hashes, RGB bytes and elapsed time. Global pixel and sample identities
are independent of chunk size and worker scheduling. The host launches
the evaluator, rounds returned display RGB to RGB8, concatenates chunks
and writes lossless PNG; it does no geometry, shading or interpolation.

The final PNG is embedded in `libs/NAME/docs/presentation-DEMO.html`
with a quality caption. Its companion JSON records dimensions, sample
count, seed, language pin, library/source hashes and every chunk's pixel
range and hashes. The PNG master and exact chunk programs stay under
`work/presentation/`; the embedded PNG is the published master too.
Avoid editing generated snapshots by hand.

## Validation

`just gate` runs small native comparisons that split real opaque/glass
ray batches at different pixel boundaries. It checks unchanged sample
identities and output, and independently decodes the lossless PNG.
Recorded images are checked for native dimensions, captions, PNG CRCs,
pixel coverage, chunk hashes and current source/dependency provenance.
A manifest records the X_eTaL commit that made its image. When the
language pin has moved since, the image is not rerendered: the recorded
commit must precede the pin, and the current evaluator recomputes
twelve pixels of the recorded program, three four-pixel windows where
the recorded image changes (the first, middle and last such windows in
frame order), which must equal the recorded PNG's. A library source
change does not require a new render when the probe pixels, computed
from the changed sources, still equal the recorded image's: the change
re-records only those sources' digests in `library_sources` (and says
so in its commit), and the probes confirm the image on every check.
A change the probes disagree with requires a new render. Examples: the
underline lint fix of Glass, Random, RayTrace and Scene (`step_` to
`s_tep`, rename only), and Strings' `u_nwords` and wider blanks (the
scenes' macros import Strings but none of their text holds a carriage
return, vertical tab or form feed). Likewise a change to the
render script that leaves a scene's chunk programs unchanged (every
recorded chunk source hash still matches) re-records only its
`renderer_sha256`, as the Glass/cap-convergence keys did for the
other four scenes. Pending offline images are
reported explicitly. Before the presentation
work is complete, `just check-presentations --require-all` must pass for
all five scenes in the table.

The existing small SVG pictures remain exact native/browser regression
fixtures. The site tests execute these small demos and compare their
actual output with the recorded SVGs. Large presentation frames are
validated from recorded pixels rather than recomputed inside the gate.

For a real-browser check, build the site and run `just serve-pages` in
one terminal and `chromedriver --port=9461` in another. Then run:

```sh
just browser-scenes
```

Chrome/Chromium and a matching ChromeDriver must be installed. The client
uses Python's standard library; `--browser PATH` selects another browser
binary if automatic discovery does not find it. This optional check
verifies desktop/mobile first views, direct Glass/example and older
lens-area links, compact navigation, and reference persistence across
editing, Run and Reset. Screenshots are saved in `work/browser-scenes/`.

The browser check also clicks each unedited featured demo and measures
click-to-paint latency against a configurable 2000 ms budget. Results are
saved in `work/browser-scenes/preview-latency.json`. This is a regression
budget on the test machine, not a timing guarantee on every device.
