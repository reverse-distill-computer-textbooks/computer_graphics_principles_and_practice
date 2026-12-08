"""Clip a bounded ray to a closed 3D axis-aligned box."""
from fractions import Fraction
from itertools import product
from math import isclose, isfinite


def intersect(origin, direction, low, high, t_max):
    """Finite inputs, ordered bounds, nonnegative finite t_max."""
    assert all(len(v) == 3 for v in (origin, direction, low, high))
    assert isfinite(t_max) and t_max >= 0
    assert all(isfinite(x) for v in (origin, direction, low, high) for x in v)
    assert all(a <= b for a, b in zip(low, high))
    enter, leave = 0.0, float(t_max)
    for o, d, a, b in zip(origin, direction, low, high):
        if d == 0:
            if not a <= o <= b:
                return None
            continue
        s, t = (a - o) / d, (b - o) / d
        enter = max(enter, min(s, t))
        leave = min(leave, max(s, t))
        if enter > leave:
            return None
    return enter, leave


def candidate_oracle(origin, direction, low, high, t_max):
    # Every exact endpoint is a bound of the query or lies on a box plane.
    candidates = [Fraction(0), Fraction(t_max)]
    for o, d, a, b in zip(origin, direction, low, high):
        if d:
            candidates.extend([Fraction(a-o, d), Fraction(b-o, d)])
    valid = [t for t in candidates if 0 <= t <= t_max and all(
        a <= o + d*t <= b for a, b, o, d in zip(low, high, origin, direction)
    )]
    return (min(valid), max(valid)) if valid else None


def self_test():
    count = 0
    for o in product(range(-2, 3), repeat=3):
        for d in product(range(-2, 3), repeat=3):
            for low, high in [((-1,-1,-1),(1,1,1)), ((-1,0,1),(1,0,2)),
                              ((0,0,0),(0,0,0))]:
                for cap in [0, 3]:
                    hit = intersect(o, d, low, high, cap)
                    exact = candidate_oracle(o, d, low, high, cap)
                    if exact is None:
                        assert hit is None
                    else:
                        assert hit is not None
                        assert all(isclose(a, float(b), abs_tol=1e-12) for a, b in zip(hit, exact))
                    count += 1
    assert intersect((0,0,0),(1,1,0),(1,0,-1),(2,1,1),3) == (1,1)
    assert intersect((0,0,0),(-0.0,1,1),(1,0,0),(2,1,1),3) is None
    print(f"{count} exact rational box cases; tangency and negative zero passed")


if __name__ == "__main__":
    self_test()
