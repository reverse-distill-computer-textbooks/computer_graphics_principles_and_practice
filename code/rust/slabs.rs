type V = [i64; 3];

fn intersect(o: [f64; 3], d: [f64; 3], a: [f64; 3], b: [f64; 3], cap: f64)
    -> Option<(f64, f64)>
{
    assert!(cap.is_finite() && cap >= 0.0);
    let (mut enter, mut leave) = (0.0_f64, cap);
    for i in 0..3 {
        assert!(o[i].is_finite() && d[i].is_finite()
            && a[i].is_finite() && b[i].is_finite() && a[i] <= b[i]);
    }
    for i in 0..3 {
        if d[i] == 0.0 {
            if o[i] < a[i] || o[i] > b[i] { return None; }
            continue;
        }
        let s = (a[i] - o[i]) / d[i];
        let t = (b[i] - o[i]) / d[i];
        enter = enter.max(s.min(t));
        leave = leave.min(s.max(t));
        if enter > leave { return None; }
    }
    Some((enter, leave))
}

fn exact(o: V, d: V, a: V, b: V, cap: i64) -> Option<(f64, f64)> {
    // All arithmetic before reporting the bounds is integer, for these tiny fixtures.
    let mut candidates = vec![(0,1),(cap,1)];
    for i in 0..3 {
        if d[i] != 0 {
            for plane in [a[i], b[i]] {
                candidates.push(((plane-o[i])*d[i].signum(), d[i].abs()));
            }
        }
    }
    candidates.retain(|&(n,q)| n >= 0 && n <= cap*q && (0..3).all(|i| {
        let p = o[i]*q + d[i]*n;
        a[i]*q <= p && p <= b[i]*q
    }));
    candidates.sort_by(|&(n,q), &(m,r)| (n*r).cmp(&(m*q)));
    let to_float = |&(n,q): &(i64,i64)| n as f64 / q as f64;
    Some((to_float(candidates.first()?), to_float(candidates.last()?)))
}

fn main() {
    let grid: Vec<V> = (-2..=2).flat_map(|x|
        (-2..=2).flat_map(move |y| (-2..=2).map(move |z| [x,y,z]))).collect();
    let cast = |v: V| v.map(|x| x as f64);
    let mut count = 0;
    for &o in &grid {
        for &d in &grid {
            for (a,b) in [([-1,-1,-1],[1,1,1]), ([-1,0,1],[1,0,2]), ([0;3],[0;3])] {
                for cap in [0,3] {
                    let hit = intersect(cast(o),cast(d),cast(a),cast(b),cap as f64);
                    match (hit, exact(o,d,a,b,cap)) {
                        (None,None) => {}
                        (Some((s,t)),Some((u,v))) => assert!((s-u).abs()<1e-12 && (t-v).abs()<1e-12),
                        _ => panic!("box disagreement: {o:?}, {d:?}, {a:?}, {b:?}, {cap}"),
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(intersect([0.;3],[1.,1.,0.],[1.,0.,-1.],[2.,1.,1.],3.),Some((1.,1.)));
    assert_eq!(intersect([0.;3],[-0.0,1.,1.],[1.,0.,0.],[2.,1.,1.],3.),None);
    println!("{count} exact rational box cases; tangency and negative zero passed");
}
