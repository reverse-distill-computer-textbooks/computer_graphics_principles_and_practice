"""Exact sample ownership on a small integer screen grid, with y pointing up."""
from itertools import product


def edge(a, b, p):
    """Positive means p is strictly to the left of the directed edge."""
    return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])


def covers(vertices, p):
    """Normalize winding; count shared edges on exactly one side."""
    a, b, c = vertices
    signed_area = edge(a, b, c)
    if signed_area == 0:
        return False
    if signed_area < 0:
        b, c = c, b
    for u, v in [(a, b), (b, c), (c, a)]:
        dx, dy = v[0] - u[0], v[1] - u[1]
        inclusive = dy < 0 or (dy == 0 and dx > 0)
        e = edge(u, v, p)
        if e < 0 or (e == 0 and not inclusive):
            return False
    return True


def self_test():
    count = 0
    for x, y, w, h in product(range(-1, 2), range(-1, 2), range(1, 5), range(1, 5)):
        a, b, c, d = (x, y), (x + w, y), (x + w, y + h), (x, y + h)
        for t, u in [((a, b, c), (a, c, d)), ((a, b, d), (b, c, d))]:
            for flip_t, flip_u in product([False, True], repeat=2):
                for px, py in product(range(x - 1, x + w + 2), range(y - 1, y + h + 2)):
                    owners = covers(t[::-1] if flip_t else t, (px, py))
                    owners += covers(u[::-1] if flip_u else u, (px, py))
                    assert owners == int(x <= px < x + w and y <= py < y + h)
                    count += 1
    assert not covers(((0, 0), (1, 1), (2, 2)), (1, 1))
    assert covers(((0, 0), (5, 1), (1, 4)), (2, 2))
    assert not covers(((0, 0), (5, 1), (1, 4)), (3, 3))
    print(f"{count} rectangle ownership samples; 3 standalone cases passed")


if __name__ == "__main__":
    self_test()
