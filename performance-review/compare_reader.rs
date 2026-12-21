// Compare two builds on the same local STEP, without retaining the input.
use solidcraft_kernel_solidcore::{StepImport,encode_native_body,step_import,forget_recent_step_imports};
use solidcore_record::step::p21;
use sha2::{Sha256,Digest};
use std::{env,fs,time::Instant};
fn import_fingerprint(imp: &StepImport) -> serde_json::Value {
    use sha2::Digest as _;
    // Which bodies show one shared display (numbered as first seen), and where each places it.
    let mut shares: Vec<usize> = Vec::new();
    let bodies: Vec<serde_json::Value> = imp
        .bodies
        .iter()
        .map(|b| {
            let share = b.body.display_share().map(|(share, t)| {
                let n = shares.iter().position(|id| *id == share.id()).unwrap_or_else(|| {
                    shares.push(share.id());
                    shares.len() - 1
                });
                let original = format!("{:x}", sha2::Sha256::digest(encode_native_body(share.original()).unwrap()));
                serde_json::json!([n, t.iter().flatten().map(|v| v.to_bits()).collect::<Vec<_>>(), original])
            });
            serde_json::json!({
                "share": share, "material": format!("{:?}",b.material),
                "brep": format!("{:x}", sha2::Sha256::digest(encode_native_body(&b.body).unwrap())),
                "source_item": b.source_item, "face_origin": b.face_origin, "name": b.name,
                "common_face_name": b.common_face_name, "color": b.color, "path": b.path, "instance": b.instance,
                "closed": b.closed, "file_faces": b.file_faces, "refused": b.refused, "hidden": b.hidden, "layer": b.layer,
                "faces": b.body.face_count(),
            })
        })
        .collect();
    serde_json::json!({
        "bodies": bodies, "tree": imp.tree, "warnings": imp.warnings, "report": imp.report,
        "schema": imp.schema, "system": imp.system, "preprocessor": imp.preprocessor, "description": imp.description,
    })
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let text=fs::read_to_string(&args[1]).expect("input");
    let count: usize=args[3].parse().unwrap();
    let warm: usize=args[4].parse().unwrap();
    let mut stamp=String::new();
    let mut samples=vec![];
    for i in 0..warm+count {
        forget_recent_step_imports();
        let start=Instant::now();
        if args[2]=="parse" {
            let exchange=p21::parse(std::hint::black_box(&text)).unwrap();
            let dt=start.elapsed().as_micros();
            if i>=warm {samples.push(dt);}
            if i+1==warm+count {stamp=format!("{}",exchange.entities.len());}
        } else {
            let imp=step_import(std::hint::black_box(&text)).unwrap();
            let dt=start.elapsed().as_micros();
            if i>=warm {samples.push(dt);}
            if i+1==warm+count {
                let bytes=serde_json::to_vec(&import_fingerprint(&imp)).unwrap();
                stamp=format!("{} {} {} {:x}",imp.bodies.len(),imp.bodies.iter().map(|b|b.body.face_count()).sum::<usize>(),imp.warnings.len(),Sha256::digest(bytes));
            }
        }
    }
    println!("{} {} {:?}",text.len(),stamp,samples);
}
