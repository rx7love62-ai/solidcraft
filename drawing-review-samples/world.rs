// rustc --edition 2024 -O world.rs
// A drawing command reads placement before its final refresh.
// Toy x translations only. Keep every other cache key in the real engine.
use std::{hint::black_box, sync::Arc, time::Instant};

#[derive(Clone)]
struct Doc {
    sheet_x: i32,
    offsets: Arc<Vec<i32>>,
}
struct Cache {
    doc: Arc<Doc>,
    drag: i32,
    world: Arc<Vec<i32>>,
    builds: usize,
}
impl Cache {
    // Only for a proven drawing-only edit or its undo.
    fn retarget(&mut self, previous: &Arc<Doc>, current: &Arc<Doc>) {
        if Arc::ptr_eq(&self.doc, previous) {
            self.doc = current.clone();
        }
    }
    fn read(&mut self, doc: &Arc<Doc>, drag: i32) -> Arc<Vec<i32>> {
        if !Arc::ptr_eq(&self.doc, doc) || self.drag != drag {
            self.doc = doc.clone();
            self.drag = drag;
            self.world = Arc::new(doc.offsets.iter().map(|x| x + drag).collect());
            self.builds += 1;
        }
        self.world.clone()
    }
}

fn run(early: bool) {
    let mut doc = Arc::new(Doc {
        sheet_x: 0,
        offsets: Arc::new((0..256).collect()),
    });
    let mut c = Cache {
        doc: doc.clone(),
        drag: 0,
        world: doc.offsets.clone(),
        builds: 0,
    };
    let original = c.world.clone();
    let start = Instant::now();
    for x in 1..=4096 {
        let undo = doc.clone();
        Arc::make_mut(&mut doc).sheet_x = x;
        if early {
            c.retarget(&undo, &doc);
        }
        let placed = black_box(c.read(&doc, 0)); // e.g. checking a moved view's bounds
        assert_eq!(placed[17] + doc.sheet_x, 17 + x);
        assert_eq!(Arc::ptr_eq(&placed, &original), early);
        c.retarget(&undo, &doc); // final refresh alone would be too late
        c.retarget(&doc, &undo);
        doc = undo;
        assert_eq!(c.read(&doc, 0)[17] + doc.sheet_x, 17);
    }
    let elapsed = start.elapsed();
    assert_eq!(c.builds, if early { 0 } else { 4096 });
    assert_eq!(*c.world, *original);
    println!(
        "early={early} rebuilds={} batch_us={}",
        c.builds,
        elapsed.as_micros()
    );

    // A real placement edit must miss, even if another drawing edit intervenes.
    Arc::make_mut(&mut Arc::make_mut(&mut doc).offsets)[17] = 99;
    let moved = doc.clone();
    Arc::make_mut(&mut doc).sheet_x = 4;
    c.retarget(&moved, &doc); // stale key cannot match moved
    assert_eq!(c.read(&doc, 0)[17], 99);
    assert_eq!(c.read(&doc, 3)[17], 102); // changed drag, same document
}
fn main() {
    run(false);
    run(true);
}
