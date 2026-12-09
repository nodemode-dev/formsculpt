//! The sculpting benchmark: one fixed scene and sequence, timed per step, the median of several runs, as JSON. The
//! browser engine runs the same sequence through frontend/e2e/wasm_bench.mjs, so the two can be compared step by step.
//! `./formsculpt bench perf [small|full] [runs]` runs both and prints them side by side.
//!
//! Scenes: full is a detail 6 sphere subdivided twice (1,310,720 triangles), small subdivided once (327,680).

use std::time::Instant;

use fsc_commands::{dispatch, live, Session};
use serde_json::{json, Value};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// One run of the sequence: each step's milliseconds, in order.
fn run(levels: usize) -> Vec<(&'static str, f64)> {
    let mut s = Session::default();
    let mut out = Vec::new();
    let t = |name: &'static str, out: &mut Vec<(&'static str, f64)>, f: &mut dyn FnMut()| {
        let at = Instant::now();
        f();
        out.push((name, at.elapsed().as_secs_f64() * 1e3));
    };
    let mut id = 0;
    t("sphere", &mut out, &mut || id = dispatch(&mut s, "add_primitive", &json!({"kind": "sphere", "detail": 6})).unwrap()["object"]["id"].as_u64().unwrap() as u32);
    for _ in 0..levels {
        t("subdivide", &mut out, &mut || {
            dispatch(&mut s, "subdivide", &json!({})).unwrap();
        });
    }
    for (brush, name) in [("draw", "stroke draw"), ("clay", "stroke clay"), ("smooth", "stroke smooth")] {
        t(name, &mut out, &mut || {
            live::stroke_begin(&mut s, id, &json!({"brush": brush, "radius": 0.25, "strength": 0.5})).unwrap();
            for i in 0..60 {
                live::stroke_sample(&mut s, [-0.6 + i as f32 * 0.02, 0.1, 5.0], [0.0, 0.0, -1.0], 1.0, 0.0).unwrap();
            }
            live::stroke_end(&mut s);
        });
    }
    t("dyntopo pen down", &mut out, &mut || {
        live::stroke_begin(&mut s, id, &json!({"brush": "draw", "radius": 0.25, "strength": 0.5, "dyntopo": 0.5})).unwrap();
    });
    t("dyntopo stroke", &mut out, &mut || {
        for i in 0..30 {
            live::stroke_sample(&mut s, [-0.6 + i as f32 * 0.04, -0.2, 5.0], [0.0, 0.0, -1.0], 1.0, 0.0).unwrap();
        }
    });
    t("dyntopo pen up", &mut out, &mut || {
        live::stroke_end(&mut s);
    });
    t("mesh payload", &mut out, &mut || {
        live::mesh_payload(&s, id, 0).unwrap();
    });
    t("view 512", &mut out, &mut || {
        dispatch(&mut s, "get_view", &json!({"width": 512, "height": 512})).unwrap();
    });
    t("remesh 128", &mut out, &mut || {
        dispatch(&mut s, "remesh_voxel", &json!({"resolution": 128})).unwrap();
    });
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let levels = if args.get(1).map(String::as_str) == Some("small") { 1 } else { 2 };
    let runs: usize = args.get(2).and_then(|r| r.parse().ok()).unwrap_or(3).max(1);
    let all: Vec<Vec<(&str, f64)>> = (0..runs).map(|_| run(levels)).collect();
    let steps: Vec<Value> = (0..all[0].len())
        .map(|k| json!({"step": all[0][k].0, "ms": (median(all.iter().map(|r| r[k].1).collect()) * 10.0).round() / 10.0}))
        .collect();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!("{}", json!({"engine": "native", "version": fsc_core::engine_version(), "scene": if levels == 1 { "small" } else { "full" }, "runs": runs, "threads": threads, "steps": steps}));
}
