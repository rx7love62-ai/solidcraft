// rustc --edition 2024 -O pick.rs
// One warm index for regular and hidden strokes in a non-section view.
// Vertical segments from y=-2 to y=2 only. A sorted x index stands in for
// the engine's tree. Only the candidate filter changes, never paint order.
use std::{hint::black_box, time::Instant};

type Stroke = (f64, bool, bool); // x, dashed, has a model owner
type Hit = Option<(usize, f64)>;
fn nearest(items: &[Stroke], ids: &[usize], p: [f64; 2], band: f64, hidden: bool) -> Hit {
    let mut best: Hit = None;
    for &i in ids {
        let (x, dashed, owned) = items[i];
        if !owned || (hidden && !dashed) {
            continue;
        }
        if x + band < p[0] || x - band > p[0] || p[1].abs() > 2. + band {
            continue;
        }
        // A dash gap still belongs to the continuous path.
        let d = (x - p[0]).hypot(p[1] - p[1].clamp(-2., 2.));
        if d <= band && best.is_none_or(|(j, old)| d < old || (d == old && i > j)) {
            best = Some((i, d));
        }
    }
    best
}

fn main() {
    let mut s: Vec<Stroke> = (0..2048).map(|i| (100. + i as f64, i % 2 == 0, true)).collect();
    s[0] = (1., true, true);
    s[3] = (0., false, true);
    s[137] = (-1., true, true);
    s[2047] = (0., true, false);
    let scan: Vec<_> = (0..s.len()).collect();
    let mut index = scan.clone();
    index.sort_by(|&a, &b| s[a].0.total_cmp(&s[b].0));
    let candidates = |x: f64, band: f64| {
        let lo = index.partition_point(|&i| s[i].0 + band < x);
        let hi = index.partition_point(|&i| s[i].0 - band <= x);
        &index[lo..hi]
    };
    let ids = candidates(0., 1.);
    assert_eq!(nearest(&s, ids, [0., 0.], 1., true), Some((137, 1.)));
    assert_eq!(nearest(&s, ids, [0., 0.], 1., false), Some((3, 0.)));
    assert_eq!(nearest(&s, ids, [0., 0.], 1_f64.next_down(), true), None);
    assert_eq!(nearest(&s, ids, [1., 2.], 0., true), Some((0, 0.)));
    assert_eq!(nearest(&s, ids, [1., 2.5], 0.5, true), Some((0, 0.5)));

    let run = |indexed| {
        let start = Instant::now();
        let mut hits = Vec::new();
        for i in 0..2048 {
            let x = (i * 37 % 2200) as f64 + 0.5;
            let y = (i % 7) as f64 - 3.;
            for band in [0., 0.5, 1., 2.] {
                let ids = if indexed { candidates(x, band) } else { &scan[..] };
                hits.push(nearest(&s, black_box(ids), [x, y], band, true));
            }
        }
        println!(
            "indexed={indexed} queries={} batch_us={}",
            hits.len(),
            start.elapsed().as_micros()
        );
        hits
    };
    assert_eq!(run(false), run(true));
    println!("origin candidates {} -> {}", scan.len(), ids.len());
}
