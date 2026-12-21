//! Bounded desktop preparation of independent imported bodies, collected in file order.
use cad_geom::det::DetMath;
use std::sync::{Arc, Condvar, Mutex};

use super::p21::{Entity, Param};
use super::{Body, Exchange, IDENTITY, KernelError, M4, Units};

pub(super) struct Job {
    pub source: Source,
    /// Where the body goes (its instance's placement in the assembly).
    pub placement: M4,
    pub check_mesh: bool,
}

/// What a job places: a solid item to read from the file (and orient), or a part an earlier
/// instance of the same item already read and oriented.
pub(super) enum Source {
    Item { item: u64, units: Units },
    Oriented(Arc<Part>),
}

/// A solid item read and oriented where the file defines it, placed by each of its instances.
#[derive(Clone)]
pub(super) struct Part {
    pub body: Body,
    /// The shells are closed.
    pub closed: bool,
    /// Faces the file had.
    pub file_faces: usize,
    /// The file face of each kernel face.
    pub face_origin: Vec<u64>,
    /// No B-rep could be made of the whole solid, and this is why: the body is a surface body of
    /// the faces that read ([`surface_part`]).
    pub refused: Option<String>,
    /// SMLib edges the export split because only sheet faces use them more than twice (each once).
    pub split_edges: usize,
}

/// A prepared instance.
pub(super) struct Made {
    /// The part, placed.
    pub body: Body,
    /// Faces the mesher missed (counted when the job asked).
    pub missing: usize,
    pub part: Arc<Part>,
    /// This job read the item: what the read repaired and the faces it left out.
    pub read: Option<Vec<Note>>,
}

/// What reading an item noted.
pub(super) enum Note {
    /// Repaired on the way (the reader's notes).
    Repaired(String),
    /// A face left out, with the reason.
    LeftOut(String),
}

/// What `part`'s body says of itself in its notes when it is not the whole solid, so it is never
/// open without saying why: the import's warning is cut short in the timeline.
fn missing_note(part: &Part, read: &[Note]) -> Option<String> {
    // Sewing can close a shell whose original topology was refused. Describe the final body.
    if part.closed {
        return None;
    }
    if let Some(why) = &part.refused {
        return Some(format!("imported as surfaces: {why}"));
    }
    let mut left = read.iter().filter_map(|n| match n {
        Note::LeftOut(why) => Some(why),
        Note::Repaired(_) => None,
    });
    let first = left.next()?;
    Some(match left.count() {
        0 => format!("faces left out: {first}"),
        more => format!("faces left out, the first of {} reasons: {first}", more + 1),
    })
}

/// Why a job made no body: the item could not be read (`read`), or its body not made.
pub(super) struct Failure {
    pub read: bool,
    pub msg: String,
}

type Prepared = std::result::Result<Made, Failure>;

/// The most threads an import reads and orients its solids on. On many-core servers the kernel's
/// own pool measured its best at or below 32 threads and slower at 64 and more (#34241), and one
/// thread per core there would start a hundred or more import threads per process.
pub(super) const MOST_WORKERS: usize = 32;

/// Threads that read and orient an import's solids: one per hardware thread, up to
/// [`MOST_WORKERS`] (one in the browser). The solids in memory at once stay bounded whatever the
/// count, by the batch of at most `MAX_WINDOW` jobs and the queue's two-window work-ahead limit.
pub(super) fn workers() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::available_parallelism().map_or(1, |n| n.get().min(MOST_WORKERS))
    }
    #[cfg(target_arch = "wasm32")]
    {
        1
    }
}

/// Control-point weight of a B-spline curve entity (simple or complex), or 0 for other curves.
fn bspline_curve_weight(ex: &Exchange, e: &Entity) -> u64 {
    const MAX_CURVE_NESTING: usize = 32;
    let mut target = e;
    for _ in 0..MAX_CURVE_NESTING {
        if target.is_complex() {
            break;
        }
        match target.name() {
            "SURFACE_CURVE" | "SEAM_CURVE" | "INTERSECTION_CURVE" | "BOUNDED_SURFACE_CURVE" | "TRIMMED_CURVE" => {
                let Some(next) = target.params().get(1).and_then(Param::as_ref_id).and_then(|id| ex.get(id)) else {
                    break;
                };
                target = next;
            }
            _ => break,
        }
    }
    let pts = if target.is_complex() {
        target.record("B_SPLINE_CURVE").and_then(|r| r.get(1)).and_then(Param::as_list)
    } else if matches!(
        target.name(),
        "B_SPLINE_CURVE" | "B_SPLINE_CURVE_WITH_KNOTS" | "BEZIER_CURVE" | "UNIFORM_CURVE" | "QUASI_UNIFORM_CURVE" | "RATIONAL_B_SPLINE_CURVE"
    ) {
        target.params().get(2).and_then(Param::as_list)
    } else {
        None
    };
    pts.map_or(0, |list| (list.len() as u64).saturating_mul(4))
}

/// Control-point weight of a B-spline surface entity (simple or complex), or 0 for other surfaces.
fn bspline_surface_weight(e: &Entity, steps: &mut usize, max_walk: usize) -> u64 {
    let rows = if e.is_complex() {
        e.record("B_SPLINE_SURFACE").and_then(|r| r.get(2)).and_then(Param::as_list)
    } else if matches!(
        e.name(),
        "B_SPLINE_SURFACE"
            | "B_SPLINE_SURFACE_WITH_KNOTS"
            | "BEZIER_SURFACE"
            | "UNIFORM_SURFACE"
            | "QUASI_UNIFORM_SURFACE"
            | "RATIONAL_B_SPLINE_SURFACE"
    ) {
        e.params().get(3).and_then(Param::as_list)
    } else {
        None
    };
    let Some(rows) = rows else { return 0 };
    let mut count = 0u64;
    for row in rows {
        if *steps >= max_walk {
            break;
        }
        *steps += 1;
        count = count.saturating_add(row.as_list().map_or(0, |r| r.len() as u64));
    }
    count.saturating_mul(4)
}

/// Cheap, bounded estimate of the conversion cost of STEP item `#item`, used to schedule the
/// heaviest parts first on parallel workers (#25383). Accounts for face count, void count,
/// edge/loop count, B-spline curve/surface control-point counts, and tessellated facet counts.
/// Hostile or cyclic STEP references stop at a fixed visit budget and never panic.
pub(super) fn item_weight(ex: &Exchange, item: u64) -> u64 {
    const MAX_WALK: usize = 65_536;
    let Some(root) = ex.get(item) else { return 0 };
    if super::tessellated::is_item(root) {
        return root.params().iter().take(MAX_WALK).fold(0u64, |acc, param| acc.saturating_add(param.as_list().map_or(1, |l| l.len() as u64)));
    }
    let mut steps = 0usize;
    let mut shells: Vec<u64> = Vec::new();
    let mut direct_faces: Vec<u64> = Vec::new();
    let mut is_voids = false;
    let p = root.params();
    fn push_shell_list(shells: &mut Vec<u64>, steps: &mut usize, list: &[Param], max_walk: usize) {
        for param in list {
            if *steps >= max_walk {
                break;
            }
            *steps += 1;
            if let Some(id) = param.as_ref_id() {
                shells.push(id);
            }
        }
    }
    match root.name() {
        "MANIFOLD_SOLID_BREP" | "FACETED_BREP" => {
            if let Some(s) = p.get(1).and_then(Param::as_ref_id) {
                shells.push(s);
            }
        }
        "BREP_WITH_VOIDS" => {
            is_voids = true;
            if let Some(s) = p.get(1).and_then(Param::as_ref_id) {
                shells.push(s);
            }
            if let Some(list) = p.get(2).and_then(Param::as_list) {
                push_shell_list(&mut shells, &mut steps, list, MAX_WALK);
            }
        }
        "SHELL_BASED_SURFACE_MODEL" => {
            if let Some(list) = p.get(1).and_then(Param::as_list) {
                push_shell_list(&mut shells, &mut steps, list, MAX_WALK);
            }
        }
        "CLOSED_SHELL" | "ORIENTED_CLOSED_SHELL" | "OPEN_SHELL" | "ORIENTED_OPEN_SHELL" => {
            shells.push(item);
        }
        _ => direct_faces.push(item),
    }

    let mut weight = 0u64;
    let mut seen_curves = std::collections::HashSet::new();
    let mut seen_surfaces = std::collections::HashSet::new();

    let mut visit_face = |face_id: Option<u64>| -> bool {
        if steps >= MAX_WALK {
            return false;
        }
        steps += 1;
        let Some(face) = face_id.and_then(|id| ex.get(id)) else { return steps < MAX_WALK };
        weight = weight.saturating_add(16);
        let fp = face.params();
        if let Some(surf_id) = fp.get(2).and_then(Param::as_ref_id)
            && seen_surfaces.insert(surf_id)
            && let Some(surf) = ex.get(surf_id)
        {
            weight = weight.saturating_add(bspline_surface_weight(surf, &mut steps, MAX_WALK));
            if steps >= MAX_WALK {
                return false;
            }
        }
        if let Some(bounds) = fp.get(1).and_then(Param::as_list) {
            for bound_ref in bounds {
                if steps >= MAX_WALK {
                    return false;
                }
                steps += 1;
                let Some(bound_id) = bound_ref.as_ref_id() else { continue };
                let Some(bound) = ex.get(bound_id) else { continue };
                let Some(loop_id) = bound.params().get(1).and_then(Param::as_ref_id) else { continue };
                let Some(eloop) = ex.get(loop_id) else { continue };
                let Some(edges) = eloop.params().get(1).and_then(Param::as_list) else { continue };
                weight = weight.saturating_add(edges.len() as u64);
                for oe_ref in edges {
                    if steps >= MAX_WALK {
                        return false;
                    }
                    steps += 1;
                    let Some(oe_id) = oe_ref.as_ref_id() else { continue };
                    let Some(oe) = ex.get(oe_id) else { continue };
                    let Some(ec_id) = oe.params().get(3).and_then(Param::as_ref_id) else { continue };
                    let Some(ec) = ex.get(ec_id) else { continue };
                    let Some(curve_id) = ec.params().get(3).and_then(Param::as_ref_id) else { continue };
                    if seen_curves.insert(curve_id)
                        && let Some(curve) = ex.get(curve_id)
                    {
                        weight = weight.saturating_add(bspline_curve_weight(ex, curve));
                    }
                }
            }
        }
        steps < MAX_WALK
    };

    for face_id in direct_faces {
        if !visit_face(Some(face_id)) {
            break;
        }
    }
    let mut outer_faces = 0u64;
    'shells: for (idx, shell_id) in shells.iter().copied().enumerate() {
        let Some(shell) = ex.get(shell_id) else {
            if !visit_face(None) {
                break 'shells;
            }
            continue;
        };
        let faces = match shell.name() {
            "CLOSED_SHELL" | "OPEN_SHELL" => shell.params().get(1).and_then(Param::as_list),
            "ORIENTED_CLOSED_SHELL" | "ORIENTED_OPEN_SHELL" => shell
                .params()
                .get(2)
                .and_then(Param::as_ref_id)
                .and_then(|inner| ex.get(inner))
                .and_then(|inner| inner.params().get(1))
                .and_then(Param::as_list),
            _ => None,
        };
        if let Some(faces) = faces {
            if idx == 0 {
                outer_faces = faces.len() as u64;
            }
            for f in faces {
                if !visit_face(f.as_ref_id()) {
                    break 'shells;
                }
            }
        }
    }
    if is_voids && shells.len() > 1 {
        let voids = (shells.len() - 1) as u64;
        weight = weight.saturating_add(voids.saturating_mul(outer_faces).saturating_mul(4));
    }
    weight
}

fn job_weight(ex: &Exchange, job: &Job) -> u64 {
    match &job.source {
        Source::Item { item, .. } => item_weight(ex, *item),
        Source::Oriented(_) => 0,
    }
}

pub(super) fn prepare(ex: &Exchange, job: &Job) -> Prepared {
    // On a worker thread: the span says which item of the file it reads (#22473); a part read
    // before is placed again, and the import's own span names the file's feature.
    let span = solidcraft_profile::span("import", "step.body");
    let _span = match &job.source {
        Source::Item { item, .. } => span.arg("item", format_args!("#{item}")),
        Source::Oriented(_) => span,
    };
    let (part, read) = match &job.source {
        Source::Oriented(part) => (part.clone(), None),
        Source::Item { item, units } => {
            // AP242 triangles (#3924): a mesh body, as STL and 3MF bring in.
            if ex.get(*item).is_some_and(super::tessellated::is_item) {
                let body = super::tessellated::read(ex, *item, units.units.len).map_err(|msg| Failure { read: true, msg })?;
                let closed = body.is_closed_mesh();
                (Arc::new(Part { body, closed, file_faces: 0, face_origin: Vec::new(), refused: None, split_edges: 0 }), Some(Vec::new()))
            } else {
                let read = || {
                    smlib_part(ex, *item, *units).or_else(|refused| {
                        if solidcore_ops::cancel::is_cancelled() {
                            return Err(refused);
                        }
                        surface_part(ex, *item, *units, refused)
                    })
                };
                let (mut part, read) = match solidcraft_smlib::stop::token() {
                    Some(token) => solidcore_ops::cancel::within_plain_token(&token, read),
                    None => read(),
                }?;
                if let Some(note) = missing_note(&part, &read) {
                    part.body = part.body.with_import_note(note);
                }
                (Arc::new(part), Some(read))
            }
        }
    };
    let body = solidcraft_profile::scope("import", "step.place", || placed(&part.body, &job.placement))
        .map_err(|e| Failure { read: false, msg: e.to_string() })?;
    // Counted on the part (a placement meshes the same faces). A part not moved is the body
    // itself: it keeps the display plan its check made, which its display then takes.
    let (body, missing) = match job.check_mesh {
        false => (body, 0),
        true if job.placement == IDENTITY => {
            let body = body.keeping_plans();
            let span = solidcraft_profile::span("import", "step.mesh_check");
            let _span = match &job.source {
                Source::Item { item, .. } => span.arg("item", format_args!("#{item}")),
                Source::Oriented(_) => span,
            };
            let missing = body.unmeshed_display_faces();
            drop(_span);
            (body, missing)
        }
        true => {
            let span = solidcraft_profile::span("import", "step.mesh_check");
            let _span = match &job.source {
                Source::Item { item, .. } => span.arg("item", format_args!("#{item}")),
                Source::Oriented(_) => span,
            };
            let missing = part.body.unmeshed_faces();
            drop(_span);
            (body, missing)
        }
    };
    Ok(Made { body, missing, part, read })
}

/// What [`heal`] did with a part.
pub(super) enum Healed {
    /// Healed: the part with its body and file faces replaced, what the import says of it, and
    /// SMLib's check of the body kept ([`crate::ToleranceHeal::check`]: `None` when it passes),
    /// and for each face of it the face of the part it was ([`crate::ToleranceHeal::face_source`]).
    Kept(Box<Part>, String, Option<crate::CheckFailure>, Vec<usize>),
    /// Nothing the heal could prove, or a result whose check is not better: the part as it was.
    NotKept,
    /// The heal could not run (the part as it was): never a reason to change it.
    CouldNotRun(KernelError),
    /// The token over the import's work stopped it (the part as it was).
    Stopped,
}

/// A part whose check fails, healed of its tolerance-scale defects
/// ([`crate::heal_tolerance_defects`]) when that can be proved and leaves the check failing
/// fewer tests: a new part, with its body and its faces' file faces (the heal only removes
/// faces) replaced. Otherwise [`Healed`] says why not. `own` is SMLib's check of `part.body`
/// when the import already ran it ([`crate::tolerance_heal::heal_given_check`]; `None`: the heal
/// runs it when it needs it).
pub(super) fn heal(part: &Part, item: u64, own: Option<&crate::CheckFailure>) -> Healed {
    heal_part(part, item, own, false)
}

// Work ahead on a large failed source only. The two routines read the original
// record and edit independent kernel copies. If the tolerance heal keeps a body,
// its new record always gets its own cusp pass. A helper is never required.
type TolerancePass = crate::Result<Option<(Body, crate::tolerance_heal::ToleranceHeal)>>;
type CuspPass = crate::Result<Option<(Body, crate::tolerance_heal::CurveCuspHeal)>>;

#[cfg(not(target_arch = "wasm32"))]
fn should_pair(early: bool, has_own: bool, faces: usize, cpus: usize, counted: bool) -> bool {
    early && has_own && (192..=1024).contains(&faces) && cpus >= 12 && !counted
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn step_early_cusp_work_needs_a_large_checked_source_and_uncounted_budget() {
    assert!(should_pair(true, true, 192, 12, false));
    assert!(should_pair(true, true, 1024, 32, false));
    assert!(!should_pair(false, true, 250, 32, false));
    assert!(!should_pair(true, false, 250, 32, false));
    assert!(!should_pair(true, true, 191, 32, false));
    assert!(!should_pair(true, true, 1025, 32, false));
    assert!(!should_pair(true, true, 250, 8, false));
    assert!(!should_pair(true, true, 250, 32, true));
}

#[cfg(not(target_arch = "wasm32"))]
fn pair_heals(
    part: &Part, own: Option<&crate::CheckFailure>, early: bool,
) -> (TolerancePass, Option<CuspPass>) {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use solidcraft_smlib::stop;
    static BUSY: AtomicUsize = AtomicUsize::new(0);
    let first = || crate::tolerance_heal::heal_given_check(&part.body, own);
    if !should_pair(
        early, own.is_some(), part.face_origin.len(),
        std::thread::available_parallelism().map_or(1, usize::from),
        stop::token().is_some_and(|t| t.polls().is_some()),
    ) || stopped()
        || BUSY.fetch_update(Relaxed, Relaxed, |n| (n < 2).then_some(n + 1)).is_err()
    {
        return (first(), None);
    }
    struct Slot;
    impl Drop for Slot {
        fn drop(&mut self) { BUSY.fetch_sub(1, Relaxed); }
    }
    let _slot = Slot;
    let scope = crate::validation::current();
    let watch = crate::watch::current();
    let trace = solidcraft_smlib::trace::current();
    let held = crate::tolerance_heal::held_current();
    let parent = stop::current();
    std::thread::scope(|group| {
        struct Cancel(stop::Stop);
        impl Drop for Cancel {
            fn drop(&mut self) { self.0.stop(); }
        }
        let cancel = Cancel(stop::Stop::new());
        let token = cancel.0.clone();
        let child = crate::par::kernel_thread("step-early-cusps").spawn_scoped(group, move || {
            let work = || {
                let _span = solidcraft_profile::span("import", "step.cusp_candidate");
                crate::guard("STEP early cusp heal", || {
                    crate::tolerance_heal::heal_curve_cusps_given_check(&part.body, own)
                })
            };
            crate::tolerance_heal::within_held(held, || crate::watch::scoped(watch, || {
                solidcraft_smlib::trace::scoped(trace, || stop::scoped(parent, || {
                    token.within(|| crate::validation::within(scope, work))
                }))
            }))
        });
        let result = first();
        let Ok(child) = child else { return (result, None) };
        let unchanged = matches!(&result, Ok(None)) && !stopped();
        if !unchanged {
            cancel.0.stop();
        }
        let answer = child.join();
        let next = match answer {
            Ok(Ok(ok)) if unchanged && !stopped() => {
                let _span = solidcraft_profile::span("import", "step.cusp_used");
                Some(Ok(ok))
            }
            _ => None,
        };
        (result, next)
    })
}

#[cfg(target_arch = "wasm32")]
fn pair_heals(
    part: &Part, own: Option<&crate::CheckFailure>, _early: bool,
) -> (TolerancePass, Option<CuspPass>) {
    (crate::tolerance_heal::heal_given_check(&part.body, own), None)
}

// An early attempt must not substitute a partially successful heal after a later stage
// failed. The ordinary run decides what to keep and reports any error in its usual place.
fn heal_part(part: &Part, item: u64, own: Option<&crate::CheckFailure>, early: bool) -> Healed {
    let mut current_body = part.body.clone();
    let mut current_origin = part.face_origin.clone();
    let mut current_source: Vec<usize> = (0..part.face_origin.len()).collect();
    let mut summaries = Vec::new();
    let mut latest_check: Option<crate::CheckFailure> = own.cloned();
    let mut any_kept = false;

    let (tolerance, cusp) = pair_heals(part, own, early);
    match tolerance {
        Ok(Some((body, heal))) => {
            let Some(origin) = heal.face_source.iter().map(|&f| current_origin.get(f).copied()).collect::<Option<Vec<u64>>>() else {
                return Healed::CouldNotRun(KernelError::Heal(crate::HealFailure::CouldNotRun(format!(
                    "the heal of item #{item} named a face the part does not have"
                ))));
            };
            summaries.push(heal.summary());
            current_body = body;
            current_origin = origin;
            current_source = heal.face_source;
            latest_check = heal.check;
            any_kept = true;
        }
        Ok(None) => {}
        Err(KernelError::Heal(crate::HealFailure::Stopped)) => return Healed::Stopped,
        Err(e) => return Healed::CouldNotRun(e),
    }

    if !any_kept || latest_check.is_some() {
        let cusp = cusp.filter(|_| !any_kept).unwrap_or_else(|| {
            crate::tolerance_heal::heal_curve_cusps_given_check(&current_body, latest_check.as_ref())
        });
        match cusp {
            Ok(Some((body, cusp))) => {
                let Some(origin) = cusp.face_source.iter().map(|&f| current_origin.get(f).copied()).collect::<Option<Vec<u64>>>() else {
                    return Healed::CouldNotRun(KernelError::Heal(crate::HealFailure::CouldNotRun(format!(
                        "the curve cusp heal of item #{item} named a face the part does not have"
                    ))));
                };
                let Some(mapped_source) = cusp.face_source.iter().map(|&f| current_source.get(f).copied()).collect::<Option<Vec<usize>>>() else {
                    return Healed::CouldNotRun(KernelError::Heal(crate::HealFailure::CouldNotRun(format!(
                        "the curve cusp heal of item #{item} lost source face mapping"
                    ))));
                };
                summaries.push(cusp.summary());
                current_body = body;
                current_origin = origin;
                current_source = mapped_source;
                latest_check = cusp.check;
                any_kept = true;
            }
            Ok(None) => {}
            Err(KernelError::Heal(crate::HealFailure::Stopped)) => return Healed::Stopped,
            Err(e) => {
                if early || !any_kept {
                    return Healed::CouldNotRun(e);
                }
                if matches!(e, KernelError::Internal(_)) {
                    log::warn!(target: "step", "the curve cusp heal of item #{item} failed after stage-1 heal: {e}");
                } else {
                    log::debug!(target: "step", "the curve cusp heal of item #{item} could not run after stage-1 heal: {e}");
                }
            }
        }
    }

    if latest_check.is_some() {
        match crate::tolerance_heal::heal_periodic_seams(&current_body, latest_check.as_ref()) {
            Ok(crate::tolerance_heal::SeamHealOutcome::Healed(body, seam)) => {
                let Some(origin) = seam.face_source.iter().map(|&f| current_origin.get(f).copied()).collect::<Option<Vec<u64>>>() else {
                    return Healed::CouldNotRun(KernelError::Heal(crate::HealFailure::CouldNotRun(format!(
                        "the seam heal of item #{item} named a face the part does not have"
                    ))));
                };
                let Some(mapped_source) = seam.face_source.iter().map(|&f| current_source.get(f).copied()).collect::<Option<Vec<usize>>>() else {
                    return Healed::CouldNotRun(KernelError::Heal(crate::HealFailure::CouldNotRun(format!(
                        "the seam heal of item #{item} lost source face mapping"
                    ))));
                };
                summaries.push(seam.summary());
                current_body = *body;
                current_origin = origin;
                current_source = mapped_source;
                latest_check = seam.check;
                any_kept = true;
            }
            Ok(crate::tolerance_heal::SeamHealOutcome::Unchanged) => {}
            Err(KernelError::Heal(crate::HealFailure::Stopped)) => return Healed::Stopped,
            Err(e @ KernelError::Internal(_)) => {
                if early || !any_kept {
                    return Healed::CouldNotRun(e);
                }
                log::warn!(target: "step", "the periodic-seam heal of item #{item} failed after earlier heal: {e}");
            }
            Err(e) => {
                if early || !any_kept {
                    return Healed::CouldNotRun(e);
                }
                log::debug!(target: "step", "the periodic-seam heal of item #{item} could not run after earlier heal: {e}");
            }
        }
    }

    if !any_kept {
        return Healed::NotKept;
    }
    let healed = Part {
        body: current_body,
        closed: part.closed,
        file_faces: part.file_faces,
        face_origin: current_origin,
        refused: part.refused.clone(),
        split_edges: part.split_edges,
    };
    Healed::Kept(Box::new(healed), format!("healed SMLib's check failures: {}", summaries.join("; ")), latest_check, current_source)
}

/// The part's body where its instance goes: the very same body at the identity (it keeps the
/// SMLib body the read made), else its record moved there.
pub(super) fn placed(body: &Body, m: &M4) -> crate::Result<Body> {
    if *m == IDENTITY {
        return Ok(body.clone());
    }
    let moved = crate::ops::transform_matrix(body, *m)?.without_history();
    // A move keeps which shell encloses the others: a part whose SMLib form has that order proven
    // gives its copy the form at once, on this worker, rather than have it proven again by casting
    // rays when the copy is first sent to SMLib.
    let proven = body.smlib.get().is_some_and(|b| b.enclosing_shell_order_proven());
    // Shell counts are invariant under placement. Inspect the source so this test does not
    // materialize every single-shell instance's lazy record just to find it needs no form.
    if proven && body.record().regions.iter().any(|r| r.shells.len() > 1) {
        let _span = solidcraft_profile::span("import", "step.place_form");
        if let Ok(form) = solidcraft_smlib::Brep::from_record_enclosing_first(moved.record(), true) {
            moved.smlib.keep(form, moved.smlib.releases());
        }
    }
    Ok(moved)
}

/// A solid item read with the STEP reader into its schema 4 record, then into SMLib as given,
/// and brought back as a body: the part SMLib made of the file. A solid the reader or SMLib
/// refuses fails with the reason ([`surface_part`] then imports what it can of it).
pub(super) fn smlib_part(ex: &Exchange, item: u64, units: Units) -> std::result::Result<(Part, Vec<Note>), Failure> {
    let _span = solidcraft_profile::span("import", "step.read_solid").arg("item", format_args!("#{item}"));
    let solid = solidcore_step::topology::read_solid_with(ex, item, units, &solidcraft_smlib::pcurves::SmlibImportTrims)
        .map_err(|msg| Failure { read: true, msg })?;
    drop(_span);
    let part = solid_part(&solid)?;
    Ok((part, solid.notes.into_iter().map(Note::Repaired).collect()))
}

/// The part SMLib makes of a solid (or sheet) record the reader made.
///
/// SMLib holds both sides of a sheet's faces and gives each back facing its surface's natural
/// normal, so a sheet whose file uses some faces the other way is given to SMLib with those faces
/// turned over (exactly, on the record) and they are turned back on SMLib's body: the body faces
/// as the file does, and each of its faces is known to be the record's face it was.
pub(super) fn solid_part(solid: &solidcore_step::topology::Solid) -> std::result::Result<Part, Failure> {
    record_part_with(&solid.brep, &solid.face_origin, solid.sheet, solid.enclosing_shell_first)
}

/// [`solid_part`] of a record given as plain data: the record, the file face each of its faces
/// is, and whether it is a sheet.
pub(super) fn record_part(record: &solidcore_record::brep::Brep, face_origin: &[u64], sheet: bool) -> std::result::Result<Part, Failure> {
    record_part_with(record, face_origin, sheet, false)
}

/// [`record_part`] of a record whose regions list their enclosing shell first
/// (`enclosing_first`, [`solidcore_step::topology::Solid::enclosing_shell_first`]).
fn record_part_with(
    record: &solidcore_record::brep::Brep,
    face_origin: &[u64],
    sheet: bool,
    enclosing_first: bool,
) -> std::result::Result<Part, Failure> {
    let failed = |e: KernelError| Failure { read: false, msg: e.to_string().trim_start_matches("the operation failed: ").to_string() };
    let r = record;
    let mut reversed = vec![false; r.faces.len()];
    if sheet {
        for s in &r.shells {
            if let solidcore_record::brep::Shell::Faces { faces, .. } = s {
                for f in faces.iter().filter(|f| !f.forward) {
                    if let Some(slot) = reversed.get_mut(f.face as usize) {
                        *slot = true;
                    }
                }
            }
        }
    }
    let (body, of_record, split_edges) = if reversed.iter().any(|r| *r) {
        let turn = |body: &Body, by: &dyn Fn(usize) -> bool| -> crate::Result<(Body, Vec<usize>)> {
            let picked: Vec<(usize, bool)> = (0..body.face_count()).map(|f| (f, by(f))).collect();
            let turned = crate::surfaces::taken(body, body.record(), &picked)?;
            let from = kept_faces(&turned).ok_or_else(|| KernelError::Failed("a face turned over from no one face".into()))?;
            Ok((turned, from))
        };
        let as_read = Body::from_record(r.clone()).map_err(failed)?;
        // `natural`'s face j is the record's `to_record[j]`; SMLib's body's face k is `natural`'s
        // `of_natural[k]`; the body turned back's face i is SMLib's `back[i]`.
        let (natural, to_record) = turn(&as_read, &|f| reversed.get(f).copied().unwrap_or(false)).map_err(failed)?;
        // SMLib names a face it refuses by its index in the record it was given, `natural`'s.
        let natural_origin: Vec<u64> = to_record.iter().map(|f| face_origin.get(*f).copied()).collect::<Option<_>>().unwrap_or_default();
        let (smlib, of_natural, split) =
            smlib_body(natural.record(), false).map_err(|f| Failure { msg: name_record_face(&f.msg, &natural_origin), ..f })?;
        let record_of = |k: usize| of_natural.get(k).and_then(|j| to_record.get(*j)).copied();
        let (back, from) = turn(&smlib, &|k| record_of(k).and_then(|f| reversed.get(f)).copied().unwrap_or(false)).map_err(failed)?;
        let of_record = from.iter().map(|k| record_of(*k)).collect::<Option<Vec<usize>>>().ok_or_else(renumbered)?;
        (back.without_history(), of_record, split)
    } else {
        let (body, of_record, split) = smlib_body(r, enclosing_first).map_err(|f| Failure { msg: name_record_face(&f.msg, face_origin), ..f })?;
        (body, of_record, split)
    };
    // The file's faces are the record's, however many faces SMLib's body has.
    let file_faces = face_origin.len();
    let face_origin = of_record.iter().map(|f| face_origin.get(*f).copied()).collect::<Option<Vec<u64>>>().ok_or_else(renumbered)?;
    Ok(Part { body, closed: !sheet, file_faces, face_origin, refused: None, split_edges })
}

fn renumbered() -> Failure {
    Failure { read: false, msg: "not supported yet: SMLib renumbered the solid's faces".into() }
}

/// The numbering probe and the body use the same canonical export. If the probe fails,
/// the reader still tries to build the body once, checking its faces individually as before.
/// The flag says whether the first export succeeded and can supply the numbering.
pub(super) fn export_for_step<T, E: std::fmt::Display>(mut export: impl FnMut() -> Result<T, E>) -> Result<(T, bool), E> {
    match export() {
        Ok(value) => Ok((value, true)),
        Err(e) => {
            log::debug!(target: "smlib", "no order for an operand: {e}");
            export().map(|value| (value, false))
        }
    }
}

/// The body SMLib makes of `record` as given, and the record's face each of its faces is.
fn smlib_body(record: &solidcore_record::brep::Brep, enclosing_first: bool) -> std::result::Result<(Body, Vec<usize>, usize), Failure> {
    let failed = |e: KernelError| Failure { read: false, msg: e.to_string().trim_start_matches("the operation failed: ").to_string() };
    let span = solidcraft_profile::span("kernel", "smlib_record_ordered");
    let brep = crate::native::smlib_record_with(record, enclosing_first).map_err(failed)?;
    let ((canonical, body_order, prepared, exported), first) =
        export_for_step(|| brep.to_native_prepared()).map_err(|e| failed(KernelError::Failed(e.to_string())))?;
    let numbering = if first { crate::native::numbering_from_export(record, &canonical, &body_order) } else { None };
    drop(span);
    let body = Body::from_smlib_record(canonical).map_err(failed)?;
    if let Some(prepared) = prepared {
        // Kept as the body's SMLib form, as its first use would make it.
        body.smlib.keep(prepared, body.smlib.releases());
    }
    // SMLib's face i is the record's `record_faces` face and the body's `body_order` face (an
    // empty order is the same one).
    // SMLib's export may number the edges and vertices otherwise than the record (a surface model
    // whose open shell uses faces against their surfaces beside closed shells: SMLib walks those
    // faces as their surfaces face). An import still lists SMLib's faces in the record's order;
    // that is taken where each face is checked to be the record's face it would be.
    let record_faces: &[usize] = match numbering {
        Some(crate::native::Numbering::Canonical) => &body_order.faces,
        Some(crate::native::Numbering::Smlib) => &[],
        None if faces_in_record_order(record, body.record(), &body_order.faces) => &[],
        None => return Err(renumbered()),
    };
    let at = |order: &[usize], i: usize| if order.is_empty() { Some(i) } else { order.get(i).copied() };
    let faces = brep.counts().map_err(|e| failed(KernelError::Failed(format!("SMLib: {e}"))))?[0];
    let mut of_record = vec![usize::MAX; body.face_count()];
    for i in 0..faces {
        match (at(&body_order.faces, i).and_then(|b| of_record.get_mut(b)), at(record_faces, i).filter(|r| *r < record.faces.len())) {
            (Some(slot), Some(r)) => *slot = r,
            _ => return Err(renumbered()),
        }
    }
    if of_record.contains(&usize::MAX) {
        return Err(renumbered());
    }
    Ok((body, of_record, exported.split_edges))
}

/// Whether SMLib's face `i` of a body made from `record` (the body's face `body_order[i]`, or `i`
/// for an empty order) is the record's face `i`, face by face: the same kind of surface, the same
/// loops of the same lengths, each loop through the same corners (within the vertices' and the
/// records' tolerances, whichever way and from wherever SMLib walks it).
fn faces_in_record_order(record: &solidcore_record::brep::Brep, body: &solidcore_record::brep::Brep, body_order: &[usize]) -> bool {
    use solidcore_record::brep::{Brep, Loop};
    if record.faces.len() != body.faces.len() || !(body_order.is_empty() || body_order.len() == body.faces.len()) {
        return false;
    }
    // Each loop's corners: the start of each of its edges as the loop walks them, with its tolerance.
    let corners = |b: &Brep, l: &Loop| -> Option<Vec<([f64; 3], f64)>> {
        let vertex = |v: u32| b.vertices.get(usize::try_from(v).ok()?).map(|x| (x.point, x.tolerance));
        match l {
            Loop::Vertex { vertex: v } => Some(vec![vertex(*v)?]),
            Loop::Edges { edges } => edges
                .iter()
                .map(|e| {
                    let edge = b.edges.get(usize::try_from(e.edge).ok()?)?;
                    vertex(if e.forward { edge.vertices[0] } else { edge.vertices[1] })
                })
                .collect(),
        }
    };
    let slack = record.tolerance + body.tolerance;
    (0..record.faces.len()).all(|i| {
        let at = if body_order.is_empty() { Some(i) } else { body_order.get(i).copied() };
        let (Some(a), Some(b)) = (record.faces.get(i), at.and_then(|k| body.faces.get(k))) else { return false };
        if std::mem::discriminant(&a.surface) != std::mem::discriminant(&b.surface) || a.loops.len() != b.loops.len() {
            return false;
        }
        a.loops.iter().zip(&b.loops).all(|(x, y)| {
            let (Some(p), Some(q)) = (corners(record, x), corners(body, y)) else { return false };
            p.len() == q.len()
                && p.iter().all(|(u, tu)| q.iter().any(|(w, tw)| (0..3).map(|k| (u[k] - w[k]).det_powi(2)).sum::<f64>().sqrt() <= tu + tw + slack))
        })
    })
}

/// The face of its one operand each face of `body` is, from its history.
fn kept_faces(body: &Body) -> Option<Vec<usize>> {
    let h = body.history()?;
    let from: Vec<usize> = h
        .faces
        .iter()
        .map(|f| match f.origins.as_slice() {
            [crate::history::FaceOrigin::Face { operand: 0, face }] => Some(*face),
            _ => None,
        })
        .collect::<Option<_>>()?;
    (from.len() == body.face_count()).then_some(from)
}

/// Most reads of a refused solid without faces, each leaving out the face the refusal before names.
const MAX_LEFT_OUT_ROUNDS: usize = 8;

/// A solid the reader or SMLib refuses, imported as an open surface body of its exact faces, the
/// faces that make it refused left out and named in the notes; `refused` says why the solid was.
/// Each face is read on its own first ([`solidcore_step::topology::read_faces_with`]); then:
/// 1. the solid is read again without the faces that cannot be read alone and the face the
///    refusal names, as one sheet whose faces share their edges as the file has them, and made
///    by SMLib; a refusal of that naming another face of the solid leaves it out too (up to
///    [`MAX_LEFT_OUT_ROUNDS`] reads). A face is only ever left out where a refusal names it.
///    A shell the file leaves open is read this way with no face left out, when sewing its faces
///    (step 2) does not close it.
/// 2. Where a refusal names no face of the solid: the faces that read alone, stitched by SMLib
///    into one surface body (their edges sewn at ten times their tolerance).
///
/// Where SMLib cannot stitch them either, or there is no face to import, the solid stays refused
/// with the reason it was: a B-rep SMLib refuses is never kept as a mesh of its faces.
fn surface_part(ex: &Exchange, item: u64, units: Units, refused: Failure) -> std::result::Result<(Part, Vec<Note>), Failure> {
    let _span = solidcraft_profile::span("import", "step.refused_surfaces").arg("item", format_args!("#{item}"));
    let trims = &solidcraft_smlib::pcurves::SmlibImportTrims;
    let Ok(faces) = solidcore_step::topology::read_faces_with(ex, item, units, trims) else { return Err(refused) };
    let of_solid: std::collections::HashSet<u64> = faces.iter().map(|f| f.face).collect();
    // The faces left out, each with the refusal that names it, in the order they were found.
    let mut left_out: Vec<(u64, String)> = faces.iter().filter_map(|f| f.record.as_ref().err().map(|m| (f.face, m.clone()))).collect();
    // The faces that read alone, each a one-face surface body.
    let mut notes = Vec::new();
    let mut pieces = Vec::with_capacity(faces.len());
    for f in &faces {
        // A face the solid's shells use more than once (an outer shell and its voids written
        // with one face) is one piece, once.
        if pieces.iter().any(|(g, _)| *g == f.face) {
            notes.push(Note::LeftOut(format!("left out: face #{}: a further use of it by another shell of the solid", f.face)));
            continue;
        }
        match f.record.clone().map_err(KernelError::Failed).and_then(Body::from_record) {
            Ok(b) => pieces.push((f.face, b)),
            Err(e) => notes.push(Note::LeftOut(format!("left out: {}", e.to_string().trim_start_matches("the operation failed: ")))),
        }
    }
    let mut why = refused.msg.clone();
    let mut rounds = 0;
    loop {
        // The face the last refusal names, if it is one of the solid's still in, is left out too.
        let named = solidcore_step::topology::named_face(&why).filter(|f| of_solid.contains(f) && !left_out.iter().any(|(g, _)| g == f));
        match named {
            Some(f) => left_out.push((f, why.clone())),
            None if rounds > 0 => break,
            None => {}
        }
        // A shell the file leaves open (an edge only one face uses) is one sheet of all its faces,
        // which share the edges they do: read without leaving any out.
        let open_shell = rounds == 0 && left_out.is_empty() && refused.msg.contains("shell is not closed");
        // Its faces are sewn first, at ten times their tolerance: where that closes the shell it is
        // the solid, and only a shell the sewing leaves open is read as the sheet the file has.
        if open_shell
            && let Ok(part) = stitched_part(&pieces, faces.len(), &refused.msg)
            && part.closed
        {
            return Ok((part, notes));
        }
        if (left_out.is_empty() && !open_shell) || left_out.len() >= faces.len() || rounds >= MAX_LEFT_OUT_ROUNDS {
            break;
        }
        rounds += 1;
        let skip: std::collections::HashSet<u64> = left_out.iter().map(|(f, _)| *f).collect();
        let read = solidcraft_profile::scope("import", "step.read_without", || {
            if open_shell {
                solidcore_step::topology::read_solid_as_sheets(ex, item, units, trims)
            } else {
                solidcore_step::topology::read_solid_without(ex, item, units, trims, &skip)
            }
        });
        match read.map_err(|msg| Failure { read: true, msg }).and_then(|solid| {
            let part = solid_part(&solid)?;
            Ok((part, solid.notes.into_iter().map(Note::Repaired).collect::<Vec<_>>()))
        }) {
            Ok((mut part, mut notes)) => {
                part.file_faces = faces.len();
                part.refused = Some(refused.msg);
                notes.extend(left_out.iter().map(|(_, m)| Note::LeftOut(format!("left out: {m}"))));
                return Ok((part, notes));
            }
            Err(e) => {
                log::debug!(target: "step", "item #{item}: read without {} faces, refused: {}", skip.len(), e.msg);
                why = e.msg;
            }
        }
    }
    // A solid of one face that cannot be made has nothing else to give: the refusal says it is the
    // only face, which face, and why (an edge's distance from the surface, a vertex's from its
    // curve), never only that the import failed.
    let distinct: std::collections::HashSet<u64> = faces.iter().map(|f| f.face).collect();
    if pieces.is_empty()
        && distinct.len() == 1
        && let Some(f) = faces.first()
    {
        let why = left_out.iter().find(|(g, _)| *g == f.face).map_or(refused.msg.as_str(), |(_, m)| m.as_str());
        let why = why.split_once("first: ").map_or(why, |(_, rest)| rest);
        return Err(Failure { msg: format!("the solid's only face, #{}, cannot be made: {why}", f.face), ..refused });
    }
    // Where SMLib cannot stitch them either, the solid is refused with the reason it was.
    let part = stitched_part(&pieces, faces.len(), &refused.msg).map_err(|e| {
        log::debug!(target: "step", "item #{item}: its faces not stitched ({e})");
        refused
    })?;
    Ok((part, notes))
}

/// A refusal of SMLib's that names a face of the record it was given by its index there
/// ("flat arrays: face 12: …"), with that face named as the file's entity too ("face #1167"), so
/// the face can be left out and the import say which it was.
pub(super) fn name_record_face(msg: &str, face_origin: &[u64]) -> String {
    let Some(at) = msg.find("flat arrays: face ") else { return msg.to_string() };
    let Some(rest) = msg.get(at + "flat arrays: face ".len()..) else { return msg.to_string() };
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    match digits.parse::<usize>().ok().and_then(|i| face_origin.get(i)) {
        Some(step) => format!("face #{step}: {msg}"),
        None => msg.to_string(),
    }
}

/// The one-face surface bodies `pieces` (each with its file face) stitched by SMLib into one
/// surface body, where their edges coincide within ten times the pieces' tolerance.
fn stitched_part(pieces: &[(u64, Body)], file_faces: usize, refused: &str) -> crate::Result<Part> {
    if pieces.is_empty() {
        return Err(KernelError::Failed("no face read".into()));
    }
    // One face read alone is the sheet: nothing to stitch it to.
    if let [(face, body)] = pieces {
        return Ok(Part {
            body: body.clone(),
            closed: false,
            file_faces,
            face_origin: vec![*face],
            refused: Some(refused.to_string()),
            split_edges: 0,
        });
    }
    let tol = 10.0 * pieces.iter().map(|(_, b)| b.tolerance()).fold(0.0, f64::max);
    let bodies: Vec<&Body> = pieces.iter().map(|(_, b)| b).collect();
    let body = crate::surfaces::stitch(&bodies, tol)?;
    // Each stitched face is the one face of the piece it was sewn from.
    let history = body.history().ok_or_else(|| KernelError::Failed("the stitch kept no history".into()))?;
    let face_origin = history
        .faces
        .iter()
        .map(|f| match f.origins.as_slice() {
            [crate::history::FaceOrigin::Face { operand, .. }] => pieces.get(*operand).map(|(face, _)| *face),
            _ => None,
        })
        .collect::<Option<Vec<u64>>>()
        .filter(|o| o.len() == body.face_count())
        .ok_or_else(|| KernelError::Failed("a stitched face from no one face".into()))?;
    let closed = !body.is_surface();
    Ok(Part { body, closed, file_faces, face_origin, refused: Some(refused.to_string()), split_edges: 0 })
}

/// Distinct parts each thread weighing an assembly's parts on its first fill is given at least.
const PARTS_PER_WEIGHING_THREAD: usize = 64;

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct QueuedJob {
    weight: u64,
    order: usize,
    item: u64,
    job: Job,
    check_before_publish: bool,
    reply: std::sync::mpsc::Sender<Prepared>,
}

/// A source operation can outlive the scoped conversion workers. Until conversion ends the
/// worker that handed it off yields its lane to it. The ordinary heal takes over the join.
#[cfg(not(target_arch = "wasm32"))]
struct EarlyHeal {
    source: Arc<Part>,
    placement: M4,
    placed: Body,
    failed: crate::CheckFailure,
    own: crate::CheckFailure,
    stop: solidcraft_smlib::stop::Stop,
    thread: Option<std::thread::JoinHandle<Option<Healed>>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for EarlyHeal {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.stop.stop();
            let _ = thread.join();
        }
    }
}

/// One import only. The map identifies an attempt, never the result's applicability.
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct EarlyHeals {
    pending: Mutex<std::collections::HashMap<u64, EarlyHeal>>,
    limit: usize,
    parent: Option<solidcraft_smlib::stop::Stop>,
    held: Option<bool>,
    #[cfg(test)]
    pub(super) used: std::sync::atomic::AtomicUsize,
}

#[cfg(not(target_arch = "wasm32"))]
fn stopped() -> bool {
    crate::watch::cancelled() || solidcraft_smlib::stop::current().is_some_and(|s| s.is_stopped())
}

#[cfg(not(target_arch = "wasm32"))]
impl EarlyHeals {
    const POLL: std::time::Duration = std::time::Duration::from_millis(10);

    fn new(workers: usize) -> Self {
        Self {
            pending: Mutex::default(),
            limit: (workers / 2).clamp(1, 8),
            parent: solidcraft_smlib::stop::current(),
            held: crate::tolerance_heal::held_current(),
            #[cfg(test)]
            used: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub(super) fn running(&self) -> usize {
        self.pending.lock().map_or(0, |tasks| tasks.values().filter(|t| t.thread.as_ref().is_some_and(|h| !h.is_finished())).count())
    }

    fn start(&self, item: u64, placement: M4, placed: &Body, source: &Arc<Part>, failed: crate::CheckFailure) {
        if stopped() || self.pending.lock().is_ok_and(|tasks| tasks.contains_key(&item)) {
            return;
        }
        // A failed non-identity placement says nothing about the source. Use the source
        // record's own complete check, just as checks::heal_item does.
        let own = if placement == IDENTITY {
            failed.clone()
        } else {
            let _span = solidcraft_profile::span("import", "step.own_check_ahead");
            let Ok(crate::validation::Checked::Failed(own)) =
                crate::guard("STEP early source check", || crate::validation::failing_check(&source.body))
            else {
                return;
            };
            own
        };
        if stopped() {
            return;
        }
        let Ok(mut tasks) = self.pending.lock() else { return };
        if tasks.contains_key(&item)
            || tasks.len() >= super::MAX_WINDOW
            || tasks.values().filter(|t| t.thread.as_ref().is_some_and(|h| !h.is_finished())).count() >= self.limit
        {
            return;
        }
        let stop = solidcraft_smlib::stop::Stop::new();
        let (parent, token, held) = (self.parent.clone(), stop.clone(), self.held);
        let (part, failure) = (source.clone(), own.clone());
        let scope = crate::validation::current();
        let watch = crate::watch::current();
        let trace = solidcraft_smlib::trace::current();
        let run = move || {
            let work = || {
                if stopped() {
                    return None;
                }
                let _span = solidcraft_profile::span("import", "step.heal_ahead").arg("item", format_args!("#{item}"));
                let healed = crate::guard("STEP early heal", || Ok(heal_part(&part, item, Some(&failure), true))).ok()?;
                if !crate::validation::settled(&part.body) || !matches!(healed, Healed::Kept(..) | Healed::NotKept) {
                    return None;
                }
                Some(healed)
            };
            crate::tolerance_heal::within_held(held, || {
                crate::watch::scoped(watch, || {
                    solidcraft_smlib::trace::scoped(trace, || {
                        solidcraft_smlib::stop::scoped(parent, || token.within(|| crate::validation::within(scope, work)))
                    })
                })
            })
        };
        let Ok(thread) = crate::par::kernel_thread("step-early-heal").spawn(run) else { return };
        tasks.insert(item, EarlyHeal { source: source.clone(), placement, placed: placed.clone(), failed, own, stop, thread: Some(thread) });
        drop(tasks);
        // A normal queue shutdown stops this worker's token, not this import's heal.
        // The import's own stop token remains linked to the helper for its whole lifetime.
        while !stopped()
            && self.pending.lock().is_ok_and(|tasks| tasks.get(&item).and_then(|t| t.thread.as_ref()).is_some_and(|thread| !thread.is_finished()))
        {
            std::thread::sleep(Self::POLL);
        }
    }

    pub(super) fn take(
        &self,
        item: u64,
        jobs: &[super::checks::Job],
        outcomes: &[super::checks::Outcome],
        of: &[usize],
        own: &crate::CheckFailure,
    ) -> Option<Healed> {
        let mut attempt = self.pending.lock().ok()?.remove(&item)?;
        let first = jobs.get(*of.first()?)?;
        if stopped() || first.item != item || !Arc::ptr_eq(&first.source, &attempt.source) || *own != attempt.own {
            return None;
        }
        let same = of.iter().any(|&k| {
            let Some(job) = jobs.get(k) else { return false };
            job.item == item
                && Arc::ptr_eq(&job.source, &attempt.source)
                && same_placement(&job.m, &attempt.placement)
                && Arc::ptr_eq(&job.body.known, &attempt.placed.known)
                && matches!(outcomes.get(k), Some(super::checks::Outcome::NeedsRepair(f)) if *f == attempt.failed)
        });
        if !same {
            return None;
        }
        let joined = {
            let _span = solidcraft_profile::span("import", "step.heal_ahead_wait");
            while !attempt.thread.as_ref()?.is_finished() {
                if stopped() {
                    return None;
                }
                std::thread::sleep(Self::POLL);
            }
            attempt.thread.take()?.join().ok()??
        };
        if stopped() || attempt.stop.is_stopped() {
            return None;
        }
        let _span = solidcraft_profile::span("import", "step.heal_ahead_used");
        #[cfg(test)]
        self.used.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(joined)
    }

    #[cfg(test)]
    pub(super) fn pending_len(&self) -> usize {
        self.pending.lock().unwrap().len()
    }

    pub(super) fn discard_remaining(&self) {
        let mut tasks = self.pending.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let unused = std::mem::take(&mut *tasks);
        drop(tasks);
        for task in unused.values() {
            task.stop.stop();
        }
        drop(unused);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for EarlyHeals {
    fn drop(&mut self) {
        self.discard_remaining();
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct EarlySource {
    earlier: Arc<EarlyHeals>,
    item: u64,
    placement: M4,
    part: Arc<Part>,
    before_publish: bool,
}

#[cfg(not(target_arch = "wasm32"))]
fn same_placement(a: &M4, b: &M4) -> bool {
    a.iter().flatten().zip(b.iter().flatten()).all(|(a, b)| a.is_finite() && a.to_bits() == b.to_bits())
}

/// Only suppress a second speculative offer for the very same first placement. Weak
/// references must not extend the lifetime of a part or of its cached check.
#[cfg(not(target_arch = "wasm32"))]
struct Offered {
    part: std::sync::Weak<Part>,
    known: std::sync::Weak<Mutex<crate::validation::Known>>,
    placement: M4,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct EarlyCheck {
    body: Body,
    #[cfg(not(target_arch = "wasm32"))]
    source: Option<EarlySource>,
}

#[derive(Default)]
struct SharedQueue {
    queued: Vec<QueuedJob>,
    // Handles share the prepared record, form and complete check with the eventual reader.
    checks: Vec<(u64, EarlyCheck)>,
    #[cfg(not(target_arch = "wasm32"))]
    offered: std::collections::HashMap<u64, Offered>,
    #[cfg(not(target_arch = "wasm32"))]
    early: Option<Arc<EarlyHeals>>,
    closed: bool,
}

impl SharedQueue {
    fn offer_check(&mut self, weight: u64, job: &super::checks::Job) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(mark) = self.offered.remove(&job.item)
            && mark.part.ptr_eq(&Arc::downgrade(&job.source))
            && mark.known.ptr_eq(&Arc::downgrade(&job.body.known))
            && same_placement(&mark.placement, &job.m)
        {
            return;
        }
        self.offer(weight, &job.body, job.item, &job.m, &job.source, false);
    }

    // A long earlier item may delay ordered publication for minutes. Offer the completed
    // first placement to the existing idle workers before waking the reader. This function
    // only retains handles under the queue lock. SMLib refusal and validation run outside.
    #[cfg(not(target_arch = "wasm32"))]
    #[inline(never)]
    fn offer_prepared(&mut self, queued: &QueuedJob, made: &Made) -> bool {
        if self.closed
            || self.early.is_none()
            || !queued.check_before_publish
            || self.offered.len() >= 2 * super::MAX_WINDOW
            || self.offered.contains_key(&queued.item)
            || !matches!(&queued.job.source, Source::Item { item, .. } if *item == queued.item)
            || made.read.is_none()
            || made.part.refused.is_some()
            || made.body.is_mesh()
        {
            return false;
        }
        let m = &queued.job.placement;
        if !self.offer(queued.weight, &made.body, queued.item, m, &made.part, true) {
            return false;
        }
        self.offered.insert(queued.item, Offered { part: Arc::downgrade(&made.part), known: Arc::downgrade(&made.body.known), placement: *m });
        true
    }

    // Keep at most one window of handles and favour expensive checks. Dropped candidates
    // take the normal path once the conversion is complete, as do checks that never started.
    fn offer(&mut self, weight: u64, body: &Body, item: u64, placement: &M4, part: &Arc<Part>, before_publish: bool) -> bool {
        #[cfg(target_arch = "wasm32")]
        let _ = (item, placement, part, before_publish);
        let make = || EarlyCheck {
            body: body.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            source: self.early.as_ref().map(|early| EarlySource {
                earlier: early.clone(),
                item,
                placement: *placement,
                part: part.clone(),
                before_publish,
            }),
        };
        if self.checks.len() < super::MAX_WINDOW {
            self.checks.push((weight, make()));
        } else if let Some(lightest) = self.checks.iter_mut().min_by_key(|entry| entry.0)
            && weight > lightest.0
        {
            *lightest = (weight, make());
        } else {
            return false;
        }
        true
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn idle_check(&mut self) -> Option<EarlyCheck> {
        if self.closed || !self.queued.is_empty() {
            return None;
        }
        let best = self.checks.iter().enumerate().max_by_key(|(_, entry)| entry.0)?.0;
        Some(self.checks.swap_remove(best).1)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn pop_heaviest(&mut self) -> Option<QueuedJob> {
        let best = self
            .queued
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.weight.cmp(&b.weight).then_with(|| b.order.cmp(&a.order)))
            .map(|(idx, _)| idx)?;
        Some(self.queued.swap_remove(best))
    }

    fn steal(&mut self, item: u64) -> bool {
        let Some(pos) = self.queued.iter().position(|q| q.item == item) else { return false };
        self.queued.swap_remove(pos);
        true
    }
}

/// Completed jobs as well as running ones take a slot. A slow early part can hold up
/// publication, but cannot make the reader keep the rest of a whole assembly in memory.
/// Workers pull the heaviest queued part first so a slow part written late in the file starts
/// alongside the rest instead of running alone at the end (#25383).
pub(super) struct Queue {
    shared: Arc<(Mutex<SharedQueue>, Condvar)>,
    pending: std::collections::HashMap<u64, std::sync::mpsc::Receiver<Prepared>>,
    submitted: std::collections::HashSet<u64>,
    /// Conversion weight and first occurrence in the remaining plan, before weight sorting.
    weights: std::collections::HashMap<u64, (u64, usize)>,
    /// First published check job not offered to idle workers, or none for a shared read.
    next_check: Option<usize>,
    seeded: bool,
    workers: usize,
    next: usize,
    /// For the distinct-solid fixture: peak jobs submitted but not yet published as bodies.
    #[cfg(test)]
    pub(super) peak_ahead: usize,
    /// For scheduler tests: the order in which worker threads popped queued items.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) dispatched: Arc<Mutex<Vec<u64>>>,
}

impl Queue {
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn test_queue(workers: usize, first: usize) -> Self {
        Self {
            shared: Arc::new((Mutex::new(SharedQueue::default()), Condvar::new())),
            pending: Default::default(),
            submitted: Default::default(),
            weights: Default::default(),
            next_check: None,
            seeded: false,
            workers,
            next: first,
            peak_ahead: 0,
            dispatched: Arc::new(Mutex::new(Vec::new())),
        }
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn pending_contains(&self, item: u64) -> bool {
        self.pending.contains_key(&item)
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn pending_len(&self) -> usize {
        self.pending.len()
    }

    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn run_idle_check_for_test(&self) -> bool {
        let Some(body) = self.shared.0.lock().ok().and_then(|mut queue| queue.idle_check()) else { return false };
        precheck(&body);
        true
    }

    /// Finish one queued conversion with the reader deliberately paused before publication.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn complete_for_test(&self, ex: &Exchange) -> bool {
        let Some(queued) = self.shared.0.lock().ok().and_then(|mut q| q.pop_heaviest()) else { return false };
        let made = guarded_prepare(ex, &queued.job);
        offer_completed(&self.shared, &queued, &made);
        queued.reply.send(made).is_ok()
    }

    /// Full native reads only. Leave custom rigor and retry scopes untouched.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn check_ahead(&mut self, heal: bool) -> Option<Arc<EarlyHeals>> {
        if self.workers <= 1 || crate::rigor::rigor() != crate::rigor::Rigor::Certified || crate::rigor::retry_follows() {
            return None;
        }
        self.next_check = Some(0);
        let mut queue = self.shared.0.lock().ok()?;
        queue.early = heal.then(|| Arc::new(EarlyHeals::new(self.workers)));
        queue.early.clone()
    }

    fn enqueue_plan_index(&mut self, reader: &super::Reader, plan_idx: usize, batch: &mut Vec<QueuedJob>) {
        let Some(p) = reader.plan.get(plan_idx) else { return };
        if !self.submitted.insert(p.item) || reader.oriented.contains_key(&p.item) || reader.unreadable.contains_key(&p.item) {
            return;
        }
        let entry = self.weights.get(&p.item);
        let weight = entry.map_or_else(|| item_weight(&reader.ex, p.item), |&(weight, _)| weight);
        let placement = reader.batches.get(p.batch).map_or(IDENTITY, |b| b.m);
        let check_before_publish = self.next_check.is_some()
            && reader.check_parts
            && entry.is_some_and(|&(_, first)| first == plan_idx)
            && reader.batches.get(p.batch).is_some()
            && placement.iter().flatten().all(|x| x.is_finite())
            && !reader.modelling_checked.contains(&(p.item, super::check_class(&placement)));
        let job = Job { source: Source::Item { item: p.item, units: p.units }, placement, check_mesh: true };
        let (send, receive) = std::sync::mpsc::channel();
        self.pending.insert(p.item, receive);
        batch.push(QueuedJob { weight, order: plan_idx, item: p.item, job, check_before_publish, reply: send });
    }

    pub fn fill(&mut self, reader: &super::Reader) {
        let limit = 2 * super::MAX_WINDOW - 1;
        let mut batch = Vec::new();
        // On the first fill, compute weights for the remaining distinct items and seed up to
        // `workers` heaviest parts from anywhere in the assembly so slow tail parts start right
        // away without exceeding the two-window memory bound (#25383).
        if !self.seeded {
            // The threads `map_on_threads` starts run under this thread's stop token and watch.
            let stopped = || crate::watch::cancelled() || solidcraft_smlib::stop::current().is_some_and(|stop| stop.is_stopped());
            if stopped() {
                return;
            }
            let mut seen = std::collections::HashSet::new();
            let distinct: Vec<(usize, u64)> = reader
                .plan
                .iter()
                .enumerate()
                .skip(self.next)
                .filter(|(_, p)| {
                    seen.insert(p.item)
                        && !self.submitted.contains(&p.item)
                        && !reader.oriented.contains_key(&p.item)
                        && !reader.unreadable.contains_key(&p.item)
                })
                .map(|(idx, p)| (idx, p.item))
                .collect();
            // The workers are idle until the first batch is queued: weigh the parts on up to as
            // many threads as there are workers rather than one after another on the reader, with
            // enough parts for each thread to be worth starting.
            let ex: &Exchange = &reader.ex;
            let threads = self.workers.min(distinct.len() / PARTS_PER_WEIGHING_THREAD).max(1);
            let weighed = crate::par::map_on_threads(&distinct, threads, |&(_, item)| (!stopped()).then(|| item_weight(ex, item)));
            let mut heavy: Vec<(usize, u64, u64)> = Vec::new();
            for (&(idx, item), weight) in distinct.iter().zip(weighed) {
                // `Some(None)`: the read was stopped before this part was weighed. `None`: its
                // weighing panicked under the threads' guard, so it is weighed again here, where
                // the panic reaches the reader as it did when every part was weighed here.
                let weight = match weight {
                    Some(Some(weight)) => weight,
                    Some(None) => return,
                    None => item_weight(ex, item),
                };
                self.weights.insert(item, (weight, idx));
                heavy.push((idx, item, weight));
            }
            self.seeded = true;
            heavy.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
            // Seed up to `workers` heaviest items while reserving at least a prefix slice inside
            // the two-window pending limit so file-order publication keeps moving on high-core
            // machines too.
            let heavy_budget = self.workers.min(limit.saturating_sub(super::MAX_WINDOW / 2).max(1));
            for (plan_idx, _, _) in heavy.into_iter().take(heavy_budget) {
                if self.pending.len() >= limit {
                    break;
                }
                self.enqueue_plan_index(reader, plan_idx, &mut batch);
            }
        }
        // Leave a slot for the instance being published, including a copy prepared by the reader.
        while self.pending.len() < limit {
            let plan_idx = self.next;
            if plan_idx >= reader.plan.len() {
                break;
            }
            self.next += 1;
            self.enqueue_plan_index(reader, plan_idx, &mut batch);
        }
        let checks = self.next_check.and_then(|start| reader.check_jobs.get(start..)).unwrap_or_default();
        if !batch.is_empty() || !checks.is_empty() {
            let (lock, cvar) = &*self.shared;
            if let Ok(mut shared) = lock.lock()
                && !shared.closed
            {
                shared.queued.extend(batch);
                for job in checks {
                    shared.offer_check(self.weights.get(&job.item).map_or(0, |&(weight, _)| weight), job);
                }
                if self.next_check.is_some() {
                    self.next_check = Some(reader.check_jobs.len());
                }
                cvar.notify_all();
            }
        }
        #[cfg(test)]
        {
            self.peak_ahead = self.peak_ahead.max(self.submitted.len().saturating_sub(reader.bodies.len()));
        }
    }

    pub fn take(&mut self, ex: &Exchange, job: &Job) -> Prepared {
        if let Source::Item { item, .. } = &job.source
            && let Some(reply) = self.pending.remove(item)
        {
            // If no worker has started this item yet (e.g. workers are busy on heavier tail
            // parts), steal it from the queue and prepare it here rather than waiting behind them.
            let stolen = self.shared.0.lock().ok().is_some_and(|mut shared| shared.steal(*item));
            if !stolen && let Ok(made) = reply.recv() {
                return made;
            }
        }
        guarded_prepare(ex, job)
    }
}

fn guarded_prepare(ex: &Exchange, job: &Job) -> Prepared {
    crate::guard("STEP body worker", || Ok(prepare(ex, job)))
        .unwrap_or_else(|_| Err(Failure { read: false, msg: "STEP body worker panicked".into() }))
}

// A long failed instance check can be followed by another equally long check of
// the source. Only a settled source result is reusable. Never infer it from the instance.
#[cfg(not(target_arch = "wasm32"))]
fn source_check_eligible(prepared: bool, distinct: bool, faces: usize, workers: usize, counted: bool) -> bool {
    prepared && distinct && (192..=1024).contains(&faces) && workers >= 12 && !counted
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn step_early_source_check_avoids_identity_small_and_budgeted_work() {
    assert!(source_check_eligible(true, true, 192, 12, false));
    assert!(!source_check_eligible(false, true, 192, 12, false));
    assert!(!source_check_eligible(true, false, 192, 12, false));
    assert!(!source_check_eligible(true, true, 191, 12, false));
    assert!(!source_check_eligible(true, true, 1025, 12, false));
    assert!(!source_check_eligible(true, true, 192, 11, false));
    assert!(!source_check_eligible(true, true, 192, 12, true));
}

#[cfg(not(target_arch = "wasm32"))]
fn check_placement(candidate: &EarlyCheck) -> crate::Result<crate::validation::Checked> {
    use solidcraft_smlib::stop;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::sync::mpsc;
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    let check = || crate::guard("STEP early check", || crate::validation::failing_check(&candidate.body));
    let Some(source) = &candidate.source else { return check() };
    if !source_check_eligible(
        source.before_publish,
        source.placement != IDENTITY && !Arc::ptr_eq(&candidate.body.known, &source.part.body.known),
        source.part.face_origin.len(),
        source.earlier.limit * 2, // At most half the available workers are allowed to heal.
        stop::token().is_some_and(|t| t.polls().is_some()),
    ) || stopped() || source.part.body.known.lock().is_ok_and(|known| known.check.is_some()) {
        return check();
    }
    let scope = crate::validation::current();
    let watch = crate::watch::current();
    let trace = solidcraft_smlib::trace::current();
    let parent = stop::current();
    let held = crate::tolerance_heal::held_current();
    std::thread::scope(|group| {
        struct Cancel(stop::Stop);
        impl Drop for Cancel {
            fn drop(&mut self) { self.0.stop(); }
        }
        let cancel = Cancel(stop::Stop::new());
        let token = cancel.0.clone();
        let (signal, ready) = mpsc::channel::<()>();
        let child = crate::par::kernel_thread("step-long-source").spawn_scoped(group, move || {
            // Short checks wake the timer without touching any geometry. Limit extra kernel
            // work across concurrent readers. If this attempt does not complete, start()
            // still uses failing_check on the source by the original path.
            if !matches!(ready.recv_timeout(std::time::Duration::from_secs(2)), Err(mpsc::RecvTimeoutError::Timeout))
                || ACTIVE.fetch_update(Relaxed, Relaxed, |n| (n < 2).then_some(n + 1)).is_err()
            {
                return;
            }
            struct Slot;
            impl Drop for Slot {
                fn drop(&mut self) { ACTIVE.fetch_sub(1, Relaxed); }
            }
            let _slot = Slot;
            let work = || {
                if stopped() || source.part.body.known.lock().is_ok_and(|known| known.check.is_some()) {
                    return;
                }
                let _span = solidcraft_profile::span("import", "step.long_source_check");
                let _ = crate::guard("STEP parallel source check", || crate::validation::failing_check(&source.part.body));
            };
            crate::tolerance_heal::within_held(held, || crate::watch::scoped(watch, || {
                solidcraft_smlib::trace::scoped(trace, || stop::scoped(parent, || {
                    token.within(|| crate::validation::within(scope, work))
                }))
            }));
        });
        let result = check();
        drop(signal);
        if let Ok(child) = child {
            if !matches!(&result, Ok(crate::validation::Checked::Failed(_))) || stopped() {
                cancel.0.stop();
            }
            let _ = child.join();
        }
        result
    })
}

/// Warm exactly the placed body's complete check. Only a completed SMLib report is kept
/// in Body::known, shared with checks::Job. A panic, stop or kernel error leaves the check
/// to the ordinary run, which still owns all progress, job counts, healing and warnings.
#[cfg(not(target_arch = "wasm32"))]
fn precheck(candidate: &EarlyCheck) {
    if crate::watch::cancelled() || solidcraft_smlib::stop::current().is_some_and(|s| s.is_stopped()) {
        return;
    }
    let result = solidcraft_profile::scope("import", "step.check_ahead", || {
        let _ready = candidate
            .source
            .as_ref()
            .filter(|s| s.before_publish)
            .map(|source| solidcraft_profile::span("import", "step.check_prepared").arg("item", format_args!("#{}", source.item)));
        // failing_check rejects a mesh or a refused SMLib form before checking. The reader
        // still owns that refusal and all warning order, class counts and final placement tests.
        check_placement(candidate)
    });
    if let Ok(crate::validation::Checked::Failed(failure)) = result
        && let Some(source) = &candidate.source
    {
        source.earlier.start(source.item, source.placement, &candidate.body, &source.part, failure);
    }
}

/// Register before sending the reply so the reader cannot race this offer. No kernel work,
/// polling or waiting for a check takes place while holding the queue lock.
#[cfg(not(target_arch = "wasm32"))]
fn offer_completed(shared: &(Mutex<SharedQueue>, Condvar), queued: &QueuedJob, made: &Prepared) {
    if queued.check_before_publish
        && let Ok(body) = made
        && !stopped()
        && let Ok(mut pending) = shared.0.lock()
        && pending.offer_prepared(queued, body)
        && pending.queued.is_empty()
    {
        shared.1.notify_all();
    }
}

/// A pool scoped to one complete desktop read. File order is imposed by the receiving reader.
/// Closing the queue ends every worker. Cancelled reads discard queued jobs without running them.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn with_queue(ex: &Exchange, count: usize, first: usize, read: impl FnOnce(Option<&mut Queue>)) {
    let shared = Arc::new((Mutex::new(SharedQueue::default()), Condvar::new()));
    let validation = crate::validation::current();
    let traced = solidcraft_smlib::trace::current();
    let parent = solidcraft_smlib::stop::current();
    let stop = solidcraft_smlib::stop::Stop::new();
    let watch = crate::watch::current();
    #[cfg(test)]
    let dispatched = Arc::new(Mutex::new(Vec::new()));
    let run_jobs = |can_check: bool| {
        'worker: loop {
            // Release the lock before preparing the body, so every worker can take a job.
            let next = {
                let (lock, cvar) = &*shared;
                let Ok(mut guard) = lock.lock() else { break };
                loop {
                    if let Some(job) = guard.pop_heaviest() {
                        break Some(job);
                    }
                    if guard.closed {
                        break None;
                    }
                    if can_check && let Some(body) = guard.idle_check() {
                        drop(guard);
                        precheck(&body);
                        continue 'worker;
                    }
                    match cvar.wait(guard) {
                        Ok(next_guard) => guard = next_guard,
                        Err(_) => break None,
                    }
                }
            };
            let Some(queued) = next else { break };
            #[cfg(test)]
            if let Ok(mut log) = dispatched.lock() {
                log.push(queued.item);
            }
            let made = if stop.is_stopped() || crate::watch::cancelled() || parent.as_ref().is_some_and(|p| p.is_stopped()) {
                Err(Failure { read: true, msg: "STEP import cancelled".into() })
            } else {
                guarded_prepare(ex, &queued.job)
            };
            offer_completed(&shared, &queued, &made);
            let _ = queued.reply.send(made);
        }
    };
    let work = |can_check| {
        crate::watch::scoped(watch.clone(), || {
            solidcraft_smlib::trace::scoped(traced.clone(), || {
                solidcraft_smlib::stop::scoped(parent.clone(), || {
                    stop.within(|| crate::validation::within(validation.clone(), || run_jobs(can_check)))
                })
            })
        })
    };
    std::thread::scope(|scope| {
        struct ShutdownGuard<'a> {
            shared: &'a (Mutex<SharedQueue>, Condvar),
            stop: &'a solidcraft_smlib::stop::Stop,
        }
        impl Drop for ShutdownGuard<'_> {
            fn drop(&mut self) {
                if let Ok(mut guard) = self.shared.0.lock() {
                    guard.closed = true;
                    guard.queued.clear();
                    guard.checks.clear();
                    self.shared.1.notify_all();
                }
                self.stop.stop();
            }
        }
        // Always reserve at least one conversion worker, even when some spawns fail.
        let lanes = count.min(workers());
        let mut started = 0;
        for _ in 0..lanes {
            let can_check = started >= (lanes / 4).max(1);
            if crate::par::kernel_thread("solidcraft-step").spawn_scoped(scope, move || work(can_check)).is_ok() {
                started += 1;
            }
        }
        if started == 0 {
            read(None);
        } else {
            let _shutdown = ShutdownGuard { shared: &shared, stop: &stop };
            let mut queue = Queue {
                shared: shared.clone(),
                pending: Default::default(),
                submitted: Default::default(),
                weights: Default::default(),
                next_check: None,
                seeded: false,
                workers: started,
                next: first,
                #[cfg(test)]
                peak_ahead: 0,
                #[cfg(test)]
                dispatched: dispatched.clone(),
            };
            read(Some(&mut queue));
        }
    });
}

/// Prepare `jobs`, the results in the jobs' order. Solids still to read and orient (the slow
/// part) are shared out between up to `workers` threads, heaviest parts first, each taking the
/// next job when it is done with one, so one large late part does not run alone at the tail
/// (#25383).
pub(super) fn bodies(ex: &Exchange, jobs: &[Job], workers: usize) -> Vec<Prepared> {
    let to_orient = jobs.iter().filter(|j| matches!(j.source, Source::Item { .. })).count();
    if to_orient > 1 && workers > 1 {
        let weights: Vec<u64> = jobs.iter().map(|job| job_weight(ex, job)).collect();
        let mut order: Vec<usize> = (0..jobs.len()).collect();
        order.sort_by(|&a, &b| weights[b].cmp(&weights[a]).then_with(|| a.cmp(&b)));
        let prepared = crate::par::map_on_threads(&order, workers.min(to_orient), |&idx| {
            jobs.get(idx).map_or_else(|| Err(Failure { read: false, msg: "missing STEP job".into() }), |job| prepare(ex, job))
        });
        let mut out: Vec<Option<Prepared>> = (0..jobs.len()).map(|_| None).collect();
        for (&idx, res) in order.iter().zip(prepared) {
            if let Some(slot) = out.get_mut(idx) {
                *slot = Some(res.unwrap_or_else(|| Err(Failure { read: false, msg: "STEP body worker panicked".into() })));
            }
        }
        return out.into_iter().map(|r| r.unwrap_or_else(|| Err(Failure { read: false, msg: "missing STEP result".into() }))).collect();
    }
    jobs.iter().map(|job| prepare(ex, job)).collect()
}
