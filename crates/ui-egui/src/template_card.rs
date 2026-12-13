//! The template cards of the New graph window and the home screen: a name, the kind of graph, the category it is
//! listed under, a description of what the template holds, and what its picture shows

use materialcraft_engine::core::GraphKind;
use materialcraft_engine::samples::TemplateCategory;

use crate::template_glyph::TemplateGlyph;

/// A template a new graph can start from
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TemplateCard {
    /// The `file.new` template id; function graphs have one template
    pub id: &'static str,
    pub label: &'static str,
    pub kind: GraphKind,
    pub category: TemplateCategory,
    pub description: &'static str,
}

/// The id the function graph card goes by
pub(crate) const FUNCTION_TEMPLATE: &str = "function";

/// Every card: the material templates the engine has, then the function graph with the empty graphs
pub(crate) fn cards() -> Vec<TemplateCard> {
    let material = materialcraft_engine::samples::TEMPLATES.iter().map(|template| TemplateCard {
        id: template.id,
        label: template.label,
        kind: GraphKind::Material,
        category: template.category,
        description: description(template.id),
    });
    let function = TemplateCard {
        id: FUNCTION_TEMPLATE,
        label: "Function graph",
        kind: GraphKind::Function,
        category: TemplateCategory::Empty,
        description: description(FUNCTION_TEMPLATE),
    };
    material.chain(std::iter::once(function)).collect()
}

/// The cards of `category` (every card when `None`) whose kind is shown, grouped in the categories' order
pub(crate) fn listed(category: Option<TemplateCategory>, shows: impl Fn(GraphKind) -> bool) -> Vec<TemplateCard> {
    let all = cards();
    TemplateCategory::ALL
        .into_iter()
        .filter(|group| category.is_none_or(|category| category == *group))
        .flat_map(|group| all.iter().filter(move |card| card.category == group).copied().collect::<Vec<_>>())
        .filter(|card| shows(card.kind))
        .collect()
}

/// The heading a category is listed under
pub(crate) fn category_label(category: TemplateCategory) -> &'static str {
    match category {
        TemplateCategory::Material => "Materials",
        TemplateCategory::Sample => "Samples",
        TemplateCategory::Filter => "Filters and generators",
        TemplateCategory::Environment => "Environment lighting",
        TemplateCategory::Scan => "Scan cleanup",
        TemplateCategory::Empty => "Empty graphs",
    }
}

/// What a template holds, in a sentence
fn description(id: &str) -> &'static str {
    match id {
        "empty" => "An empty material graph",
        "pbr" => "Base color, normal, roughness, metallic, height and ambient occlusion outputs with inputs already connected",
        "atomics" => "A small graph of atomic nodes working together",
        "filter" => "An image input wired to an image output: build an effect other graphs can use on their images",
        "baked_filter" => {
            "An image filter that also takes the maps baked from a mesh: normal, ambient occlusion, curvature, position, world-space normal and thickness"
        }
        "generator" => "No inputs and one grayscale output: build a pattern or a noise for other graphs to use",
        "environment" => "One color output in a panorama twice as wide as it is high, to build environment lighting in",
        "scan" => "Scanned color, normal and height inputs wired to a material's outputs, with a roughness to adjust",
        FUNCTION_TEMPLATE => "An empty function graph: a value computed from function nodes",
        _ => "",
    }
}

impl TemplateCard {
    /// The name the kind of graph goes by under the card's title
    pub fn kind_label(&self) -> &'static str {
        if self.kind == GraphKind::Function { "Function" } else { "Material" }
    }

    /// The drawn picture of a card whose graph makes no material; `None` shows the template rendered on a sphere
    pub fn glyph(&self) -> Option<TemplateGlyph> {
        match self.id {
            "filter" => Some(TemplateGlyph::Filter),
            "baked_filter" => Some(TemplateGlyph::BakedFilter),
            "generator" => Some(TemplateGlyph::Generator),
            "environment" => Some(TemplateGlyph::Panorama),
            FUNCTION_TEMPLATE => Some(TemplateGlyph::Function),
            _ => None,
        }
    }
}

/// The card of template `id`
pub(crate) fn find(id: &str) -> Option<TemplateCard> {
    cards().into_iter().find(|card| card.id == id)
}
