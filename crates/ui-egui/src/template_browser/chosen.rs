use crate::template_card::TemplateCard;

/// A card the user picked this pass
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// Selected by a click or the arrow keys
    Picked(TemplateCard),
    /// Enter, or the activation click (a double click in the New graph window, a click on Home)
    Activated(TemplateCard),
}
