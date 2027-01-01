# Extrusion

Triangulate simple 2D contours and extrude them into closed, outward-facing
3D meshes. Original block glyphs cover `X_eTaL`. One statement macro
creates named contour or letter meshes with compile-time validation.

Import with `"ex:" u_se< "Extrusion"`; put its `src` directory and
Geometry, Vector3, Matrix, Parsing and Strings on `XETAL_PATH`
(`just path`). Parsing and Strings support the macro loaded by name.

See the [reference](docs/README.md), [logo demo](demos/logo.xtl), and
[tests](tests/). Run `just demo Extrusion` or `just test-lib Extrusion`.

Use `just glyph-preview` to inspect unshaded lowercase glyphs and the
full word at zero and modest rotation. Outputs live under `work/`.

A contour is Geometry's layout, 2 by N, one column a point; the meshes
made from it are T by 3 by 3 with one row a point, as Vector3, Scene
and RayTrace hold them.
