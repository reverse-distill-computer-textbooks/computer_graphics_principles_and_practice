# Lab: Clip a ray against a box

## Solve one coordinate at a time

For a ray with origin `o`, direction `d`, and parameter `t`, a box bounds each coordinate of `o + t*d`. When one component of `d` is nonzero, divide to find the two plane crossings and sort them. Keep the largest entry and smallest exit over all three axes, starting from the query interval `[0, t_max]`. When a direction component is zero, test the unchanged coordinate instead of dividing. A point on a closed face counts as inside; an interval consisting of one point is a hit.

For example, the box `[1,3] × [0,2] × [−1,1]`, origin `(0,1,0)`, and direction `(2,0,1)` yield an x interval of `[0.5,1.5]` and a z interval of `[−1,1]`. The ray is inside for `[0.5,1]` if the query runs at least to 1.

## Compare against a different algorithm

The exact oracle enumerates the query endpoints and all rational plane crossing times. It evaluates the point at each candidate, keeps candidates satisfying every coordinate constraint, and takes the extremes. Even if the ray lies entirely in a face plane, a finite query or one of the other constraints supplies the endpoints. Neither implementation uses interval clipping for the oracle.

- [Python implementation and rational oracle](../code/python/slabs.py)
- [Rust implementation and small-integer oracle](../code/rust/slabs.rs)

```sh
python3 code/python/slabs.py
rustc --edition=2021 -D warnings -O code/rust/slabs.rs -o /tmp/cg-slabs
/tmp/cg-slabs
```

Each language checks 93,750 query and box combinations plus two explicit checks for a corner tangent and negative zero. The inputs include stationary rays, a collapsed box, and queries whose only time is zero.

## When to use the result

A bounding box is a conservative broad-phase test: a miss rejects everything properly enclosed by the box, but a hit is not necessarily a hit on a primitive. The lab uses small, well-scaled coordinates; it is not a guarantee of conservative rounding for arbitrary floating-point inputs. A production traversal needs a documented rounding strategy, robust construction of bounds, and tests for extreme coordinate scales.

See [Chapter 15](15.md) for rays and [Chapter 37](37.md) for spatial indexing.
