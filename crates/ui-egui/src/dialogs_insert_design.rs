//! Insert Design's options: once a design is picked (from the file picker or the designs open in
//! other tabs), the panel on the right asks how a linked design that has components of its own
//! comes in. With placement enabled a click places its origin. OK keeps the parent origin (#5526, #11593).
//! Both options start off. The design then comes in as one linked component, which is what `component.insert_design`
//! does when it is not told. A script, the control channel or MCP calls the command with its own
//! `structure` and `flexible` and never meets this panel.

use cad_values::Vec3;
use serde_json::json;
use solidcraft_engine::doc::{Mat, apply_point, mat_inverse};
use solidcraft_engine::geom::prelude::*;

use crate::dialogs::tool_body::ToolBody;
use crate::dialogs::{Dialog, Kind};
use crate::tool_form::Field;
use crate::viewport::Proj;
use crate::{SolveApp, file_load};

#[derive(Clone, Debug, PartialEq)]
struct Placement {
    parent: u64,
    revision: u64,
    translate: [f64; 3],
}

/// The design being inserted and how it comes in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InsertDesign {
    pub path: String,
    /// The status line once it is in (a design open here with unsaved changes says which file).
    pub note: Option<String>,
    /// Keep the linked design's own components as components inside the linked one.
    pub keep: bool,
    /// The new occurrence is flexible: the design's joints come too. Needs `keep`.
    pub flexible: bool,
    tab: u64,
    session: u64,
    by_click: bool,
    placement: Option<Placement>,
}

/// Open the panel for the design at `path`, both options off.
pub fn open(app: &mut SolveApp, path: &str, note: Option<String>) {
    let form = InsertDesign {
        path: path.into(),
        note,
        tab: app.docs.active_tab(),
        session: app.session.uid,
        by_click: app.preferences.insert_design_by_click,
        ..Default::default()
    };
    app.dialog = Some(Dialog::new(Kind::InsertDesign(form), Vec::new()));
}

pub fn title() -> &'static str {
    "INSERT DESIGN"
}

pub fn rows(host: &mut impl ToolBody, f: &mut InsertDesign) {
    let name = std::path::Path::new(&f.path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| f.path.clone());
    let keep = f.keep;
    host.show([
        Field::value("file", tr!("ui.file"), &name).with_help(&f.path),
        Field::toggle("keep_components", tr!("insert_design.keep_components"), &mut f.keep).target("dialog:insert_design:keep"),
        Field::toggle("flexible", tr!("insert_design.flexible"), &mut f.flexible)
            .enabled(keep)
            .with_help(tr!("insert_design.flexible_help"))
            .target("dialog:insert_design:flexible"),
    ]);
    if f.by_click {
        host.show([Field::hint("placement", tr!("insert_design.place_hint"))]);
    }
}

/// Use a screen-parallel plane through the active occurrence's origin. Insert Design takes
/// millimetres in the parent frame, even for a rotated or repeatedly placed subassembly.
fn translation(proj: &Proj, at: egui::Pos2, frame: &Mat) -> Option<[f64; 3]> {
    if !at.is_finite() || !proj.rect.is_positive() || !proj.rect.contains(at) {
        return None;
    }
    let origin = apply_point(frame, Vec3::ZERO);
    // A perspective view cannot place a point on a plane behind the eye.
    if !proj.to_screen(origin)?.is_finite() {
        return None;
    }
    let world = crate::gizmo::on_plane(proj, at, origin, proj.cam.back())?;
    let local = apply_point(&mat_inverse(frame)?, world);
    (local.is_finite() && local.len() < 1e9).then_some([local.x, local.y, local.z])
}

/// Only a completed click reaches here. The usual dialog confirmation handles Esc, Cancel
/// and closing the panel. Hovering never starts a file operation or changes the design.
pub(crate) fn click(app: &mut SolveApp, proj: &Proj, at: egui::Pos2) -> bool {
    let Some(d) = app.dialog.as_mut() else { return false };
    let Kind::InsertDesign(f) = &mut d.kind else { return false };
    if !f.by_click {
        return false;
    }
    if f.tab != app.docs.current_tab() || f.session != app.session.uid {
        app.set_status(tr!(app, "insert_design.place_target_changed").to_string(), true);
        return true;
    }
    if d.confirm || app.applying.is_some() {
        return true;
    }
    let Some(translate) = translation(proj, at, &app.session.active_component_frame()) else {
        app.set_status(tr!(app, "insert_design.place_unavailable").to_string(), true);
        return true;
    };
    f.placement = Some(Placement { parent: app.session.active_component, revision: app.session.revision, translate });
    crate::dialogs::confirm(app);
    true
}

/// Submit one Insert Design request. The picker and file worker both keep the placement.
pub fn run(app: &mut SolveApp, f: &InsertDesign) -> Result<(), String> {
    if f.tab != app.docs.current_tab() || f.session != app.session.uid || f.placement.as_ref().is_some_and(|p| p.revision != app.session.revision) {
        return Err(tr!(app, "insert_design.place_target_changed").to_string());
    }
    let options = crate::linked_source::insert_design_options(f.keep, f.flexible);
    let mut request = app.insert_design_request(&f.path, f.note.clone(), &options);
    if let Some(p) = &f.placement {
        request.options.insert("parent".into(), json!(p.parent));
        request.options.insert("translate".into(), json!(p.translate));
        // Keep the destination fixed through the configuration picker and background load.
        request.configuration_document = Some(app.session.doc.clone());
    } else {
        // As before, OK remembers the choice for pasting an occurrence. A view click waits
        // until the insertion succeeds, since the configuration prompt can still be cancelled.
        app.insert_design_keeps_components = f.keep;
    }
    let _ = file_load::begin_request(app, request);
    Ok(())
}
