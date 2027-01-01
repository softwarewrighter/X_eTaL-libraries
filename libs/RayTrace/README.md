# RayTrace

Ordinary X_eTaL triangle tracing with pinhole rays, ambient/diffuse
point lighting, hard shadows, and one bounded mirror reflection.
Import with `"rt:" u_se< "RayTrace"`; put its source directory and
Vector3 and Matrix on `XETAL_PATH` (`just path`).

See the [reference](docs/README.md), [diagnostic](demos/diagnostic.xtl)
and [tests](tests/). Run `just demo RayTrace` or `just test-lib RayTrace`.
The diagnostic prints raw linear and display RGB; a host can encode it.

Analytic spheres and mixed triangle/sphere tracing return stable global
primitive IDs, with kind and local index arrays kept separate. The
[sphere demo](demos/sphere.xtl) shows outward entry/exit normals.

Explicit film offsets and thin-lens ray pairs consume sample arrays,
with exact zero-aperture pinhole compatibility and axial focal distance.

`rt:r_eflect`, `rt:s_phereNormals` and `rt:l_ensRays` check unit
lengths to 1e-10; for data held in single precision use their `Within`
forms, such as `rt:r_eflectWithin`, which take the tolerance first.

Points and directions are N by 3, one row a point, and meshes T by 3 by
3; angles are radians. `v:r_ows` (Vector3) converts 3 by N column points.
