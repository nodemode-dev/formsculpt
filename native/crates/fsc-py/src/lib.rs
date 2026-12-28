use std::sync::Mutex;

use fsc_commands::Session;
use pyo3::exceptions::{PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use serde_json::{json, Value};

type MapFiles<'py> = (String, Vec<(String, Bound<'py, PyBytes>)>);
type SmoothBuffers<'py> = (Bound<'py, PyBytes>, Bound<'py, PyBytes>, Bound<'py, PyBytes>, u64, Bound<'py, PyBytes>);
type MeshBuffers<'py> =(Bound<'py, PyBytes>, Bound<'py, PyBytes>, Bound<'py, PyBytes>, Bound<'py, PyBytes>, u64, Bound<'py, PyBytes>);

#[pyclass]
struct Engine {
    session: Mutex<Session>,
}

#[pymethods]
impl Engine {
    #[new]
    fn new() -> Self {
        Engine { session: Mutex::new(Session::default()) }
    }

    /// Engine work runs with the interpreter lock released (`detach`), so the service's event loop keeps reading and
    /// writing its sockets meanwhile; the session's own mutex still keeps one call at a time.
    fn dispatch(&self, py: Python<'_>, name: &str, args: &str) -> PyResult<String> {
        let parsed: Value = if args.trim().is_empty() { json!({}) } else { serde_json::from_str(args).map_err(|e| PyValueError::new_err(format!("arguments are not JSON: {e}")))? };
        py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            let reply = match fsc_commands::dispatch(&mut session, name, &parsed) {
                Ok(result) => json!({"ok": true, "result": result}),
                Err(err) => json!({"ok": false, "error": err}),
            };
            Ok(reply.to_string())
        })
    }

    fn save_bytes<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            fsc_commands::save_data(&session).map_err(|e| PyValueError::new_err(e.message))
        })?;
        Ok(PyBytes::new(py, &bytes))
    }

    fn open_bytes(&self, py: Python<'_>, data: &[u8]) -> PyResult<String> {
        let data = data.to_vec();
        py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            Ok(reply(fsc_commands::open_data(&mut session, data)))
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (file_name, data, name=None, scale=1.0, up_axis="y", merge=false))]
    fn import_bytes(&self, py: Python<'_>, file_name: &str, data: &[u8], name: Option<&str>, scale: f32, up_axis: &str, merge: bool) -> PyResult<String> {
        let ex = exchange(scale, up_axis, false, merge)?;
        py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            Ok(reply(fsc_commands::import_data_with(&mut session, file_name, data, name, &ex)))
        })
    }

    #[pyo3(signature = (file_name, ids=None, scale=1.0, up_axis="y", triangulate=false))]
    fn export_bytes<'py>(&self, py: Python<'py>, file_name: &str, ids: Option<Vec<u32>>, scale: f32, up_axis: &str, triangulate: bool) -> PyResult<Bound<'py, PyBytes>> {
        let ex = exchange(scale, up_axis, triangulate, false)?;
        let bytes = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            let ids = ids.unwrap_or_else(|| session.scene.objects.iter().filter(|o| o.visible).map(|o| o.id).collect());
            if let Some(missing) = ids.iter().find(|&&id| session.scene.get(id).is_none()) {
                return Err(PyKeyError::new_err(format!("no object {missing}")));
            }
            fsc_commands::export_data_with(&session, file_name, &ids, &ex).map_err(|e| PyValueError::new_err(e.message))
        })?;
        Ok(PyBytes::new(py, &bytes))
    }

    fn maps<'py>(&self, py: Python<'py>, id: u32) -> PyResult<Option<MapFiles<'py>>> {
        let found = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            let object = session.scene.get(id).ok_or_else(|| PyKeyError::new_err(format!("no object {id}")))?;
            Ok::<_, PyErr>(object.maps.as_ref().map(|m| (object.name.clone(), m.clone())))
        })?;
        Ok(found.map(|(name, m)| {
            let mut files = vec![
                ("color.png".to_string(), PyBytes::new(py, &m.color_png)),
                ("roughness_metal.png".to_string(), PyBytes::new(py, &m.mr_png)),
                ("normal.png".to_string(), PyBytes::new(py, &m.normal_png)),
                ("displacement.exr".to_string(), PyBytes::new(py, &m.displacement_exr)),
            ];
            if !m.emissive_png.is_empty() {
                files.push(("emissive.png".to_string(), PyBytes::new(py, &m.emissive_png)));
            }
            (name, files)
        }))
    }

    /// Face groups (u32 per triangle) and the hidden flags drawn by (u8 per triangle); each empty when there are none.
    fn faces<'py>(&self, py: Python<'py>, id: u32) -> PyResult<(Bound<'py, PyBytes>, Bound<'py, PyBytes>)> {
        let (groups, hidden) = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            let object = session.scene.get(id).ok_or_else(|| PyKeyError::new_err(format!("no object {id}")))?;
            Ok::<_, PyErr>((object.mesh.groups_bytes(), fsc_commands::live::hidden_bytes(object)))
        })?;
        Ok((PyBytes::new(py, &groups), PyBytes::new(py, &hidden)))
    }

    fn mesh<'py>(&self, py: Python<'py>, id: u32) -> PyResult<MeshBuffers<'py>> {
        let (positions, normals, indices, mask, revision, paint) = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            let object = session.scene.get(id).ok_or_else(|| PyKeyError::new_err(format!("no object {id}")))?;
            Ok::<_, PyErr>((object.mesh.positions_bytes(), object.mesh.normals_bytes(), object.mesh.indices_bytes(), object.mask_bytes(), object.revision, object.mesh.paint_bytes()))
        })?;
        Ok((PyBytes::new(py, &positions), PyBytes::new(py, &normals), PyBytes::new(py, &indices), PyBytes::new(py, &mask), revision, PyBytes::new(py, &paint)))
    }

    /// Dynamic subdivision: the object's mesh Loop-subdivided `levels` times (1 to 3) for display only, the sculpted mesh
    /// unchanged (fsc_topo::smooth_preview). Returns positions, normals, indices, revision and paint (empty if none).
    fn mesh_smooth<'py>(&self, py: Python<'py>, id: u32, levels: u32) -> PyResult<SmoothBuffers<'py>> {
        let (positions, normals, indices, revision, paint) = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            let object = session.scene.get(id).ok_or_else(|| PyKeyError::new_err(format!("no object {id}")))?;
            let mesh = fsc_topo::smooth_preview(&object.mesh, levels);
            Ok::<_, PyErr>((mesh.positions_bytes(), mesh.normals_bytes(), mesh.indices_bytes(), object.revision, mesh.paint_bytes()))
        })?;
        Ok((PyBytes::new(py, &positions), PyBytes::new(py, &normals), PyBytes::new(py, &indices), revision, PyBytes::new(py, &paint)))
    }

    /// The live boolean preview of two objects as an FSCM payload (fsc_commands::live::boolean_payload).
    fn boolean_preview<'py>(&self, py: Python<'py>, a: u32, b: u32, op: &str) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            fsc_commands::live::boolean_payload(&session, a, b, op).map_err(|e| if e.code == "not_found" { PyKeyError::new_err(e.message) } else { PyValueError::new_err(e.message) })
        })?;
        Ok(PyBytes::new(py, &bytes))
    }

    /// A triplanar's solid as its masks stand, as an FSCM payload (fsc_commands::live::triplanar_payload).
    fn triplanar_preview<'py>(&self, py: Python<'py>, id: u32, resolution: u32) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = py.detach(|| {
            let session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            fsc_commands::live::triplanar_payload(&session, id, resolution).map_err(|e| if e.code == "not_found" { PyKeyError::new_err(e.message) } else { PyValueError::new_err(e.message) })
        })?;
        Ok(PyBytes::new(py, &bytes))
    }

    // Live strokes go through fsc_commands::live, which the browser build (fsc-wasm) shares.
    fn stroke_begin(&self, py: Python<'_>, id: u32, settings: &str) -> PyResult<()> {
        let parsed: Value = serde_json::from_str(settings).map_err(|e| PyValueError::new_err(format!("settings are not JSON: {e}")))?;
        py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            fsc_commands::live::stroke_begin(&mut session, id, &parsed).map_err(|e| if e.code == "not_found" { PyKeyError::new_err(e.message) } else { PyValueError::new_err(e.message) })
        })
    }

    #[pyo3(signature = (origin, dir, pressure, tilt=0.0))]
    fn stroke_sample<'py>(&self, py: Python<'py>, origin: [f32; 3], dir: [f32; 3], pressure: f32, tilt: f32) -> PyResult<(bool, Bound<'py, PyBytes>, bool)> {
        let (hit, update, topology) = py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            fsc_commands::live::stroke_sample(&mut session, origin, dir, pressure, tilt).map_err(|e| PyValueError::new_err(e.message))
        })?;
        Ok((hit, PyBytes::new(py, &update), topology))
    }

    /// Several samples queued at once, as one call: each sample's hit, then one update covering all of them (the FSCU
    /// update, or the FSCT delta when any changed the topology) and whether the topology changed
    /// (fsc_commands::live::stroke_samples).
    fn stroke_samples<'py>(&self, py: Python<'py>, samples: Vec<([f32; 3], [f32; 3], f32, f32)>) -> PyResult<(Vec<bool>, Bound<'py, PyBytes>, bool)> {
        let (hits, update, topology) = py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            fsc_commands::live::stroke_samples(&mut session, &samples).map_err(|e| PyValueError::new_err(e.message))
        })?;
        Ok((hits, PyBytes::new(py, &update), topology))
    }

    fn stroke_end(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| {
            let mut session = self.session.lock().map_err(|_| PyValueError::new_err("engine session poisoned"))?;
            Ok(fsc_commands::live::stroke_end(&mut session).to_string())
        })
    }
}

fn reply(result: Result<Value, fsc_commands::CommandError>) -> String {
    match result {
        Ok(result) => json!({"ok": true, "result": result}),
        Err(err) => json!({"ok": false, "error": err}),
    }
    .to_string()
}

/// Import and export options from the service's query parameters, refused the way the commands refuse them.
fn exchange(scale: f32, up_axis: &str, triangulate: bool, merge: bool) -> PyResult<fsc_commands::Exchange> {
    if !(scale > 0.0 && scale <= 100_000.0) {
        return Err(PyValueError::new_err("scale must be above 0 and at most 100000"));
    }
    let z_up = match up_axis {
        "y" => false,
        "z" => true,
        other => return Err(PyValueError::new_err(format!("up_axis is y or z, not {other}"))),
    };
    Ok(fsc_commands::Exchange { scale, z_up, triangulate, merge })
}

#[pyfunction]
fn catalogue() -> String {
    fsc_commands::catalogue().to_string()
}

#[pyfunction]
fn version() -> &'static str {
    fsc_core::engine_version()
}

#[pymodule]
fn fsc_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Engine>()?;
    m.add_function(wrap_pyfunction!(catalogue, m)?)?;
    m.add_function(wrap_pyfunction!(version, m)?)?;
    Ok(())
}
