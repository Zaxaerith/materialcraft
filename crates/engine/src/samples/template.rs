use super::TemplateCategory;

/// A template a new material graph can start from
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Template {
    /// The `file.new` template id
    pub id: &'static str,
    pub label: &'static str,
    pub category: TemplateCategory,
    /// The default height is the width divided by this: 2 for a panorama, 1 for a square
    pub width_per_height: u32,
}

impl Template {
    pub(super) const fn square(id: &'static str, label: &'static str, category: TemplateCategory) -> Self {
        Template { id, label, category, width_per_height: 1 }
    }

    /// The default height for a graph `width` pixels wide, at least one pixel
    pub fn height_for(&self, width: u64) -> u64 {
        (width / u64::from(self.width_per_height.max(1))).max(1)
    }
}
