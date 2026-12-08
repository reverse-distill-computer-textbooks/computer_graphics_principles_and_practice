# Lab: One owner per sample

## What goes wrong at a shared edge

With a non-strict edge predicate on every side, two adjacent triangles both shade samples on their shared diagonal. With a strict predicate everywhere, neither triangle shades those samples. Depth testing can mask double coverage in an opaque preview, but it does not fix duplicate blending or arbitrary order dependence.

![Two colored triangles join along a diagonal. Only one owns samples on the diagonal. The right and top boundaries of the enclosing rectangle are excluded.](../images/edge-ownership.svg)

## Make the tie-break deterministic

On this integer screen grid, positive y is up. The oriented area of the triangle formed by an edge and a sample is positive when the sample is to its left. First normalize input winding to counterclockwise. For a sample exactly on an edge, accept it only if that directed edge runs downward or is horizontal and runs rightward. Reversing a nonzero edge reverses that decision. For two triangles covering an axis-aligned rectangle, the ownership convention is the half-open set `x0 <= x < x1` and `y0 <= y < y1`, not the identical pixel rule of every graphics API.

## Read and run

- [Python implementation and assertions](../code/python/raster.py)
- [Rust implementation and assertions](../code/rust/raster.rs)

```sh
python3 code/python/raster.py
rustc --edition=2021 -D warnings code/rust/raster.rs -o /tmp/cg-raster
/tmp/cg-raster
```

Each implementation tests 34,848 sample positions with different origins, sizes, diagonals, and windings, plus three standalone inside, outside, and degenerate cases. The expected rectangle answer uses two interval comparisons, not a second copy of the triangle test.

## Extensions and limits

This tests coverage, not shading, clipping, interpolation, or antialiasing. For subpixel samples, use a finer fixed-point grid and transform both vertices and sample locations to it before evaluation. Keep the grid and rounding convention identical across all primitives. A next check is to render a half-transparent rectangle as two triangle primitives and confirm that switching its diagonal leaves its alpha unchanged.

Return to [Chapter 15](15.md).
