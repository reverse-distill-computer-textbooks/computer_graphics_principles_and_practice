type Point = (i64, i64);

fn edge(a: Point, b: Point, p: Point) -> i128 {
    let dx = |u: i64, v: i64| i128::from(u) - i128::from(v);
    dx(b.0, a.0) * dx(p.1, a.1) - dx(b.1, a.1) * dx(p.0, a.0)
}

// Restrict coordinates to signed 32-bit values so the widened cross
// products and their difference always fit in i128.
fn covers([a, mut b, mut c]: [Point; 3], p: Point) -> bool {
    assert!([a, b, c, p].iter().all(|&(x, y)| {
        i32::try_from(x).is_ok() && i32::try_from(y).is_ok()
    }));
    match edge(a, b, c).cmp(&0) {
        std::cmp::Ordering::Equal => return false,
        std::cmp::Ordering::Less => std::mem::swap(&mut b, &mut c),
        std::cmp::Ordering::Greater => {}
    }
    [(a, b), (b, c), (c, a)].into_iter().all(|(u, v)| {
        let inclusive = v.1 < u.1 || (v.1 == u.1 && v.0 > u.0);
        let e = edge(u, v, p);
        e > 0 || (e == 0 && inclusive)
    })
}

fn winding(mut t: [Point; 3], flip: bool) -> [Point; 3] {
    if flip { t.reverse(); }
    t
}

fn main() {
    let mut count = 0;
    for x in -1..=1 {
        for y in -1..=1 {
            for w in 1..=4 {
                for h in 1..=4 {
                    let (a, b, c, d) = ((x,y),(x+w,y),(x+w,y+h),(x,y+h));
                    for (t,u) in [([a,b,c],[a,c,d]),([a,b,d],[b,c,d])] {
                        for ft in [false, true] {
                            for fu in [false, true] {
                                for px in (x-1)..=(x+w+1) {
                                    for py in (y-1)..=(y+h+1) {
                                        let owners = u8::from(covers(winding(t,ft),(px,py)))
                                            + u8::from(covers(winding(u,fu),(px,py)));
                                        assert_eq!(owners, u8::from(x<=px && px<x+w && y<=py && py<y+h));
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(!covers([(0,0),(1,1),(2,2)],(1,1)));
    assert!(covers([(0,0),(5,1),(1,4)],(2,2)));
    assert!(!covers([(0,0),(5,1),(1,4)],(3,3)));
    println!("{count} rectangle ownership samples; 3 standalone cases passed");
}
