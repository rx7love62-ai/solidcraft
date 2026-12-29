// rustc --edition 2024 -O zoom.rs
// Zoom step on a synthetic sheet. Cache paper points only, never screen meshes.
// Each group has a polyline and optionally a semicircle. No text, fills or GPU.
use std::{f64::consts::PI, sync::Arc, time::Instant};

type Scene = [bool; 96]; // true if a group has an arc
type Points = Arc<Vec<[f64; 2]>>;
struct Marks<'a> {
    scene: &'a Scene,
    generation: u64,
    detail: bool,
    error: bool,
    groups: Vec<Points>,
}

fn flatten(i: usize, arc: bool, tol: f64) -> Points {
    let y = i as f64;
    let mut p: Vec<_> = (0..=480).map(|x| [x as f64, y + (x % 2) as f64]).collect();
    if arc {
        let n = (PI / (2. * (1. - tol / 8.).acos())).ceil() as usize;
        for j in 1..=n {
            let a = PI * j as f64 / n as f64;
            p.push([480. + 8. * a.sin(), y + 8. * (1. - a.cos())]);
        }
    }
    Arc::new(p)
}

fn build<'a>(scene: &'a Scene, tol: f64, prev: Option<&Marks>, mut budget: usize) -> Option<Marks<'a>> {
    let (generation, detail) = (7, true);
    let old = prev.filter(|m| {
        std::ptr::eq(scene, m.scene) && m.generation == generation && m.detail == detail && !m.error
    });
    let mut groups = Vec::new();
    for (i, &arc) in scene.iter().enumerate() {
        let points = match old {
            Some(m) if !arc => m.groups[i].clone(),
            _ => flatten(i, arc, tol),
        };
        budget = budget.checked_sub(points.len())?; // charge reused groups too
        groups.push(points);
    }
    Some(Marks {
        scene,
        generation,
        detail,
        error: false,
        groups,
    })
}

fn main() {
    let scene = std::array::from_fn(|i| i % 10 == 9);
    let mut prev = build(&scene, 0.5, None, usize::MAX).unwrap();
    for tol in [0.25, 0.125, 0.0625, 0.5, 0.03125] {
        let t = Instant::now();
        let full = build(&scene, tol, None, usize::MAX).unwrap();
        let full_us = t.elapsed().as_micros();
        let t = Instant::now();
        let next = build(&scene, tol, Some(&prev), usize::MAX).unwrap();
        let reuse_us = t.elapsed().as_micros();
        assert_eq!(next.groups, full.groups);
        for (i, &arc) in scene.iter().enumerate() {
            assert_eq!(Arc::ptr_eq(&next.groups[i], &prev.groups[i]), !arc);
        }
        assert_ne!(next.groups[9].len(), prev.groups[9].len());
        let count = full.groups.iter().map(|g| g.len()).sum::<usize>();
        assert!(build(&scene, tol, Some(&prev), count - 1).is_none());
        println!("tol={tol} groups rebuilt 96 -> 9 full_us={full_us} reuse_us={reuse_us}");
        prev = next;
    }

    let mut changed = scene;
    changed[0] = true;
    let misses = |scene: &Scene, old: &Marks| {
        let fresh = build(scene, 0.5, Some(old), usize::MAX).unwrap();
        assert!(!Arc::ptr_eq(&fresh.groups[1], &old.groups[1]));
    };
    misses(&changed, &prev);
    prev.generation += 1;
    misses(&scene, &prev);
    prev.generation -= 1;
    prev.detail = false;
    misses(&scene, &prev);
    prev.detail = true;
    prev.error = true;
    misses(&scene, &prev);
}
