use std::hash::{Hash, Hasher};

use materialcraft_engine::core::GraphKind;
use materialcraft_engine::samples::TemplateCategory;

use crate::template_card::{TemplateCard, listed};

/// What the toolbar edits: the category shown, list or grid, and the kinds of graph the filter lets through
pub(crate) struct BrowserView<'a> {
    /// `None` shows every category
    pub category: &'a mut Option<TemplateCategory>,
    pub list: &'a mut bool,
    pub shows_material: &'a mut bool,
    pub shows_function: &'a mut bool,
}

impl BrowserView<'_> {
    /// The cards the view lists, in their categories' order
    pub(crate) fn cards(&self) -> Vec<TemplateCard> {
        let (material, function) = (*self.shows_material, *self.shows_function);
        listed(*self.category, |kind| if kind == GraphKind::Function { function } else { material })
    }

    /// A number that changes with what the view lists, so the lead starts over when the cards change
    pub(super) fn stamp(&self, count: usize) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (self.category.map(TemplateCategory::id), *self.list, *self.shows_material, *self.shows_function, count).hash(&mut hasher);
        hasher.finish()
    }
}
