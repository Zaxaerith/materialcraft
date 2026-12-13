/// What a template's graph is for. The New graph window lists the templates under these, in this order
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TemplateCategory {
    /// A material with the standard outputs
    Material,
    /// A finished graph to learn from
    Sample,
    /// Changes one image or makes a new one
    Filter,
    /// Lighting for the 3D view: a panorama twice as wide as it is high
    Environment,
    /// Turns scanned maps into a material
    Scan,
    /// Nothing in it yet
    Empty,
}

impl TemplateCategory {
    /// Every category, in the order the templates are listed
    pub const ALL: [TemplateCategory; 6] = [Self::Material, Self::Sample, Self::Filter, Self::Environment, Self::Scan, Self::Empty];

    /// The id `graph.templates` reports
    pub fn id(self) -> &'static str {
        match self {
            Self::Material => "material",
            Self::Sample => "sample",
            Self::Filter => "filter",
            Self::Environment => "environment",
            Self::Scan => "scan",
            Self::Empty => "empty",
        }
    }
}
