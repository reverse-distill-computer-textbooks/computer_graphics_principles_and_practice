# How to use this guide

This is an independent companion to the third edition of *Computer Graphics: Principles and Practice*. The 38 numbered chapters follow the publisher’s detailed contents. Use the chapter list to browse and the search box to find concepts across chapters.

## Start by deciding what you need the image to do

- **A crisp interactive display:** Take the route from coordinates ([Chapter 7](07.md)) through transformations and cameras ([10](10.md), [11](11.md), [13](13.md)) to coverage and depth ([15](15.md), [36](36.md)).
- **Predictable image sampling:** Start with [image representation](17.md). Continue through [filtering](18.md), [resampling](19.md), and [texture mapping](20.md). Check any proposed method against a checkerboard shrinking toward the horizon.
- **Physically plausible lighting:** Read [light](26.md) and [scattering](27.md) before [transport](29.md). Learn the stochastic tools in [Chapter 30](30.md), then compare the estimators and practical implementations in [Chapters 31](31.md) and [32](32.md).
- **Shape and motion:** Start with [meshes](08.md) and [functions on them](09.md). Compare [splines](22.md), [implicit shape](24.md), and [mesh operations](25.md), then add a time parameter in [Chapter 35](35.md).

## Two experiments worth doing by hand first

1. **Which triangle owns a boundary sample?** The [coverage lab](lab-raster.md) checks two diagonals and both windings against a half-open rectangle. Start by labeling a single horizontal edge in opposite directions.
2. **When is a camera ray inside a box?** The [slab lab](lab-slabs.md) checks the near and far parameters against an exact rational reference. Before running it, predict what happens when the ray lies in a face plane.

## A debugging habit that scales

Before comparing whole pictures, check one invariant at the stage where it belongs. A projected point must land in the appropriate viewport region, two triangles sharing an edge must agree on coverage ownership, and an exact scene simplification should preserve the measurements it promises to preserve. A pretty image can hide an incorrect convention until the camera moves.
