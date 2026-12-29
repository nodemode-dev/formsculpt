use serde_json::{json, Value};

use crate::{CommandError, Session};

/// FormMaterials draws with Patina, a separate program that the engine service runs (backend/app/services/patina.py answers these commands
/// before the engine sees them), so the engine alone can only say so.
pub(crate) fn service(_: &mut Session, _: &Value) -> Result<Value, CommandError> {
    Err(CommandError::new("needs_service", "the engine service runs FormMaterials; start formsculpt's service"))
}

fn recipe() -> Value {
    json!({"type": "string", "maxLength": 120, "description": "Preset id from formmaterials_info's recipes, such as form/oak_plank_oiled, patina/red_brick_wall or yours/my-wall, or the draft/... that formmaterials_preview answered for your text."})
}

fn text() -> Value {
    json!({"type": "string", "maxLength": 400_000, "description": "A recipe you wrote or changed, in place of the text of material."})
}

pub(crate) fn info_schema() -> Value {
    json!({"type": "object", "properties": {
        "topic": {"type": "string", "enum": ["status", "recipes", "recipe", "guide", "nodes", "node", "shapes", "kinds"]},
        "name": {"type": "string", "maxLength": 120, "description": "Words to find presets by, the recipe id, the guide page (layers, materials or checks) or the node."}
    }, "required": ["topic"], "additionalProperties": false})
}

pub(crate) fn preview_schema() -> Value {
    json!({"type": "object", "properties": {
        "material": recipe(), "text": text(),
        "sheet": {"type": "boolean", "default": false, "description": "Every map beside the lit pictures."}
    }, "required": [], "additionalProperties": false})
}

pub(crate) fn apply_schema() -> Value {
    json!({"type": "object", "properties": {
        "id": {"type": "integer", "minimum": 1, "description": "Object id; the active object when omitted."},
        "material": recipe(), "text": text(),
        "name": {"type": "string", "maxLength": 80, "description": "With text or a draft: also keep it under this name among the person's own recipes."},
        "size": {"type": "integer", "enum": [512, 1024, 2048, 4096], "default": 1024, "description": "Width and height of the maps in pixels."},
        "tile": {"type": "number", "exclusiveMinimum": 0, "maximum": 100_000, "description": "How wide one picture is, in world units; the material's real width in a scene with a real size (set_real_size), else a third of the object's size."},
        "relief": {"type": "number", "minimum": -10, "maximum": 10, "default": 1, "description": "The height against the material's own: 1 as it is in reality, 2 twice as deep, negative inside out, 0 leaves the shape alone."},
        "paint": {"type": "boolean", "default": true, "description": "Also paint colour, roughness and metalness."}
    }, "required": [], "additionalProperties": false})
}

pub(crate) fn shape_schema() -> Value {
    json!({"type": "object", "properties": {
        "shape": {"type": "string", "maxLength": 60, "description": "A shape id from formmaterials_info's shapes."},
        "wear": {"type": "number", "minimum": 0, "maximum": 1, "default": 0, "description": "0 is new, 1 a wreck."}
    }, "required": ["shape"], "additionalProperties": false})
}
