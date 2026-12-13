//! The graphs a new material graph can start from, and what each one is for

use crate::{EngineError, Result};
use materialcraft_core::{ComponentUsage, Graph, NodeId, Value};

mod template;
mod template_category;

pub use template::Template;
pub use template_category::TemplateCategory;

/// Every material template, grouped by category
pub const TEMPLATES: &[Template] = &[
    Template::square("pbr", "Material outputs", TemplateCategory::Material),
    Template::square("atomics", "Atomic sample", TemplateCategory::Sample),
    Template::square("filter", "Image filter", TemplateCategory::Filter),
    Template::square("baked_filter", "Image filter with baked maps", TemplateCategory::Filter),
    Template::square("generator", "Pattern generator", TemplateCategory::Filter),
    Template { id: "environment", label: "Environment panorama", category: TemplateCategory::Environment, width_per_height: 2 },
    Template::square("scan", "Scan to material", TemplateCategory::Scan),
    Template::square("empty", "Empty", TemplateCategory::Empty),
];

/// The template with id `id`
pub fn find(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.id == id)
}

/// The graph of template `id`, named `name`, `2^size_log2` pixels wide; a panorama is half as high
pub fn template(id: &str, name: &str, size_log2: u32) -> Result<Graph> {
    let found = find(id).ok_or_else(|| EngineError::Other(format!("unknown template `{id}`")))?;
    let mut graph = match id {
        "atomics" => crate::atomic_sample()?.graphs.into_iter().next().ok_or_else(|| EngineError::Other("atomic sample has no graph".into()))?,
        _ => Graph::new(name),
    };

    graph.name = name.to_string();
    graph.size = [size_log2, size_log2.saturating_sub(found.width_per_height.max(1).ilog2())];
    match id {
        "pbr" => material_outputs(&mut graph)?,
        "filter" => image_filter(&mut graph, false)?,
        "baked_filter" => image_filter(&mut graph, true)?,
        "generator" => generator(&mut graph)?,
        "environment" => environment(&mut graph)?,
        "scan" => scan(&mut graph)?,
        _ => {}
    }
    Ok(graph)
}

/// The column the inputs and sources stand in, and the column of the outputs
const SOURCE_X: f32 = 0.0;
const OUTPUT_X: f32 = 220.0;
/// The distance between the rows of nodes
const ROW: f32 = 180.0;

/// Base color, normal, roughness, metallic, height and ambient occlusion outputs, each fed by a uniform color
fn material_outputs(graph: &mut Graph) -> Result<()> {
    for (index, (identifier, color)) in [
        ("basecolor", [0.5, 0.5, 0.5, 1.0]),
        ("normal", [0.5, 0.5, 1.0, 1.0]),
        ("roughness", [0.5, 0.5, 0.5, 1.0]),
        ("metallic", [0.0, 0.0, 0.0, 1.0]),
        ("height", [0.0, 0.0, 0.0, 1.0]),
        ("ambientocclusion", [1.0; 4]),
    ]
    .into_iter()
    .enumerate()
    {
        let row = index as f32 * ROW;
        let source = uniform(graph, [SOURCE_X, row], index <= 1, color)?;
        let output = output(graph, [OUTPUT_X, row], identifier, index as u32)?;
        graph.connect(source, "output", output, "input")?;
    }
    Ok(())
}

/// An image input wired to an image output; with `baked`, the maps baked from a mesh are inputs too, ready to wire
fn image_filter(graph: &mut Graph, baked: bool) -> Result<()> {
    let source = input(graph, "input_color", [SOURCE_X, 0.0], "input", [0.5, 0.5, 0.5, 1.0])?;
    let result = output(graph, [OUTPUT_X, 0.0], "output", ComponentUsage::ANY_INDEX)?;
    graph.connect(source, "output", result, "input")?;
    if baked {
        let maps = [
            ("input_color", "normal", [0.5, 0.5, 1.0, 1.0]),
            ("input_grayscale", "ambient_occlusion", [1.0; 4]),
            ("input_grayscale", "curvature", [0.5, 0.5, 0.5, 1.0]),
            ("input_color", "position", [0.5, 0.5, 0.5, 1.0]),
            ("input_color", "world_normal", [0.5, 0.5, 1.0, 1.0]),
            ("input_grayscale", "thickness", [0.0, 0.0, 0.0, 1.0]),
        ];
        for (index, (def, identifier, default)) in maps.into_iter().enumerate() {
            input(graph, def, [SOURCE_X, (index + 1) as f32 * ROW], identifier, default)?;
        }
    }
    Ok(())
}

/// No inputs and one grayscale output, fed by a uniform gray to replace with a pattern
fn generator(graph: &mut Graph) -> Result<()> {
    let source = uniform(graph, [SOURCE_X, 0.0], false, [0.5, 0.5, 0.5, 1.0])?;
    let result = output(graph, [OUTPUT_X, 0.0], "output", ComponentUsage::ANY_INDEX)?;
    graph.connect(source, "output", result, "input")?;
    Ok(())
}

/// One color output for lighting, fed by a uniform sky color
fn environment(graph: &mut Graph) -> Result<()> {
    let sky = uniform(graph, [SOURCE_X, 0.0], true, [0.55, 0.65, 0.8, 1.0])?;
    let result = output(graph, [OUTPUT_X, 0.0], "environment", ComponentUsage::ANY_INDEX)?;
    graph.connect(sky, "output", result, "input")?;
    Ok(())
}

/// Scanned color, normal and height inputs wired to the material's outputs, with a uniform roughness
fn scan(graph: &mut Graph) -> Result<()> {
    let wired = [
        ("input_color", "scan_color", [0.5, 0.5, 0.5, 1.0], "basecolor", 0),
        ("input_color", "scan_normal", [0.5, 0.5, 1.0, 1.0], "normal", 1),
        ("input_grayscale", "scan_height", [0.5, 0.5, 0.5, 1.0], "height", 4),
    ];
    for (index, (def, identifier, default, out, usage)) in wired.into_iter().enumerate() {
        let row = index as f32 * ROW;
        let source = input(graph, def, [SOURCE_X, row], identifier, default)?;
        let result = output(graph, [OUTPUT_X, row], out, usage)?;
        graph.connect(source, "output", result, "input")?;
    }
    let row = wired.len() as f32 * ROW;
    let roughness = uniform(graph, [SOURCE_X, row], false, [0.5, 0.5, 0.5, 1.0])?;
    let result = output(graph, [OUTPUT_X, row], "roughness", 2)?;
    graph.connect(roughness, "output", result, "input")?;
    Ok(())
}

/// A uniform color node: a color, or a gray when `color_mode` is off
fn uniform(graph: &mut Graph, at: [f32; 2], color_mode: bool, color: [f32; 4]) -> Result<NodeId> {
    let id = graph.add_node("uniform", at);
    let node = graph.node_mut(id)?;
    node.params.insert("color_mode".into(), Value::Bool(color_mode));
    node.params.insert("color".into(), Value::Color(color));
    Ok(id)
}

/// A graph input of definition `def` (`input_color` or `input_grayscale`) named `identifier`
fn input(graph: &mut Graph, def: &str, at: [f32; 2], identifier: &str, default: [f32; 4]) -> Result<NodeId> {
    let id = graph.add_node(def, at);
    let node = graph.node_mut(id)?;
    node.params.insert("identifier".into(), Value::Text(identifier.into()));
    node.params.insert("default".into(), Value::Color(default));
    Ok(id)
}

/// A graph output named `identifier` with the component usage at `usage`
fn output(graph: &mut Graph, at: [f32; 2], identifier: &str, usage: u32) -> Result<NodeId> {
    let id = graph.add_node("output", at);
    let node = graph.node_mut(id)?;
    node.params.insert("identifier".into(), Value::Text(identifier.into()));
    node.params.insert("usage".into(), Value::Enum(usage));
    Ok(id)
}
