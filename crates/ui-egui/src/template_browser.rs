//! The templates a new graph can start from, as the New graph window and Home list them: a category list, a filter
//! menu and a grid or list switch over the cards, grouped under their categories' headings

use std::borrow::Cow;

use craft_behavior::{IconId, Selection, SelectionChange, keyed};
use craft_theme::variant::Tone;
use craft_ui::buttons::IconButton;
use craft_ui::contract::{ActivateOn, Bind, CollectionEvent, Entry, Props as _, SelectMode, Show as _, ShowCollection as _, ShowContainer as _, Trigger};
use craft_ui::display::Text;
use craft_ui::list::{List, ListRow, ThumbAspect, ThumbSize};
use craft_ui::menu::{Menu, MenuItem};
use craft_ui::pickers::Select;
use craft_ui::primitives::{ContentPainterCx, Thumbnails};
use craft_ui::runtime::env::Env;
use craft_ui::shell::ThumbKey;
use craft_ui::style::{RuleKind, StyleCx, TypeRole};
use craft_ui::tile_grid::{BadgeKind, BadgeSlot, CardMark, Tile, TileBadge, TileGrid, TileGridOutput, TileGroup};
use egui::{Align, Layout, Rect, Stroke, Ui, pos2};
use materialcraft_engine::samples::TemplateCategory;

use crate::i18n::tr;
use crate::template_card::{TemplateCard, category_label};

mod browser_view;
mod chosen;

pub(crate) use browser_view::BrowserView;
pub(crate) use chosen::Chosen;

/// The Category list at the start, then the filter menu and the grid and list switches at the end
pub(crate) fn toolbar(ui: &mut Ui, view: &mut BrowserView<'_>, salt: &str) {
    ui.horizontal(|ui| {
        Text::new(tr("Category")).show(ui);
        let mut entries = vec![Entry::new(None, tr("All templates"))];
        entries.extend(TemplateCategory::ALL.into_iter().map(|category| Entry::new(Some(category), tr(category_label(category)))));
        let _ = Select::new(tr("Category"), Bind::bound(&mut *view.category), &entries).id_salt((salt, "category")).show(ui);

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Right to left: the list switch is at the end edge, the filter before the grid switch
            for (as_list, icon, label) in [(true, "list", tr("List")), (false, "layout_grid", tr("Cards"))] {
                let on = *view.list == as_list;
                if IconButton::new(IconId::new(icon)).label(label).tooltip(label).selected(on).show(ui).clicked() {
                    *view.list = as_list;
                }
            }
            filter_menu(ui, view);
        });
    });
}

/// The funnel and its menu: which kinds of graph the templates may make
fn filter_menu(ui: &mut Ui, view: &mut BrowserView<'_>) {
    let filtered = !*view.shows_material || !*view.shows_function;
    let funnel = IconButton::new(IconId::new("funnel")).label(tr("Filter templates")).tooltip(tr("Filter templates")).selected(filtered).show(ui).response;
    let _ = Menu::new(tr("Filter templates")).opened_by(&funnel, Trigger::Press).show(ui, |ui, _| {
        let material = *view.shows_material;
        if MenuItem::new(tr("Material graph templates")).check(material).show(ui).ran {
            *view.shows_material = !material;
        }
        let function = *view.shows_function;
        if MenuItem::new(tr("Function graph templates")).check(function).show(ui).ran {
            *view.shows_function = !function;
        }
    });
}

/// The cards the view lists, `selected` shown selected; `activate` says which click activates a card. With `headings`
/// each category's cards stand in rows under its heading; without, the cards run on in one grid (Home, where one row
/// of cards is all the room there is)
pub(crate) fn cards(
    ui: &mut Ui,
    view: &BrowserView<'_>,
    pictures: &Thumbnails<ThumbKey>,
    selected: Option<&str>,
    activate: ActivateOn,
    headings: bool,
) -> Option<Chosen> {
    let cards = view.cards();
    let source = keyed(&cards, |card: &TemplateCard| card.id.to_owned()).with_text(|card| Cow::Borrowed(tr(card.label)));
    let selection = selected.filter(|id| cards.iter().any(|card| card.id == *id)).map_or_else(Selection::default, |id| Selection::single(id.to_owned()));
    let stamp = view.stamp(cards.len());
    let empty = tr("No templates match the filter");
    let paint = |card: &TemplateCard| {
        let (id, glyph) = (card.id, card.glyph());
        move |cx: &ContentPainterCx<'_>, rect: Rect| match glyph {
            Some(glyph) => glyph.paint(cx, rect),
            None => {
                let _ = pictures.paint_cell(cx, rect, &crate::thumbs::TemplateSource, &ThumbKey::Template(id.to_owned()), None);
            }
        }
    };

    if *view.list {
        let shown = List::<String>::new(tr("Templates"))
            .select(SelectMode::Single)
            .selection(Bind::given(selection))
            .activate(activate)
            .rows_stamp(stamp)
            .empty(empty)
            .show_items(ui, &source, &mut |id, _| {
                let Some(card) = cards.iter().find(|card| card.id == *id) else { return ListRow::new("") };
                ListRow::new(tr(card.label)).detail(tr(card.description)).thumb(ThumbSize::Small, paint(card))
            });
        chosen(shown.events, &cards)
    } else {
        let groups = if headings { groups(&cards) } else { Vec::new() };
        let shown = TileGrid::<String>::new(tr("Templates"))
            .card()
            .card_mark(CardMark::Card)
            .aspect(1.0)
            .detail_line()
            .groups(&groups)
            .select(SelectMode::Single)
            .selection(Bind::given(selection))
            .activate(activate)
            .rows_stamp(stamp)
            .empty(empty)
            .show_items(ui, &source, &mut |id, _| {
                let Some(card) = cards.iter().find(|card| card.id == *id) else { return Tile::new("") };
                // The info mark carries the description, as its tooltip and in the card's accessible name
                let info = TileBadge::new(BadgeSlot::EndTop, BadgeKind::Glyph(IconId::new("info")), Tone::Neutral, Some(tr(card.description).into()));
                Tile::new(tr(card.label)).detail(tr(card.kind_label())).thumb(ThumbAspect::SQUARE, paint(card)).badge(info)
            });
        heading_rules(ui, &shown, &groups);
        chosen(shown.response.events, &cards)
    }
}

/// A divider from the end of each heading's title to the grid's far edge, so every category reads as a titled section
fn heading_rules(ui: &Ui, shown: &TileGridOutput<String>, groups: &[TileGroup<String>]) {
    let env = Env::of(ui);
    let style = StyleCx::of_env(ui.ctx(), &env);
    let control = style.control();
    let rule = style.rule(RuleKind::Divider);
    let stroke = Stroke::new(rule.width.points(ui.ctx().pixels_per_point()), rule.color);
    let grid = &shown.response.response;
    let painter = ui.ctx().layer_painter(grid.layer_id).with_clip_rect(grid.rect);
    for (index, rect) in &shown.headers {
        let Some(group) = groups.get(*index) else { continue };

        // A heading row sets its title in the body face after the control's start padding
        let title_end = control.pad_x + style.text_width(TypeRole::Body, &group.title) + control.gap;
        let y = painter.round_to_pixel_center(rect.center().y);
        let (from, to) = if env.direction.is_rtl() { (rect.left(), rect.right() - title_end) } else { (rect.left() + title_end, rect.right()) };
        if from < to {
            painter.line_segment([pos2(from, y), pos2(to, y)], stroke);
        }
    }
}

/// A heading over each category's run of cards; its key is no card's id
fn groups(cards: &[TemplateCard]) -> Vec<TileGroup<String>> {
    let mut groups = Vec::new();
    let mut start = 0;
    for category in TemplateCategory::ALL {
        let count = cards.iter().filter(|card| card.category == category).count();
        if count > 0 {
            groups.push(TileGroup::new(format!("category:{}", category.id()), start, count, tr(category_label(category))));
            start += count;
        }
    }
    groups
}

/// The card the events of this pass pick; an activation wins over a selection
fn chosen<E>(events: Vec<CollectionEvent<String, E>>, cards: &[TemplateCard]) -> Option<Chosen> {
    let card = |id: &str| cards.iter().find(|card| card.id == id).copied();
    let mut picked = None;
    for event in events {
        match event {
            CollectionEvent::Activate(id) => {
                if let Some(card) = card(&id) {
                    return Some(Chosen::Activated(card));
                }
            }
            CollectionEvent::Selection { change: SelectionChange::Set(ids), .. } => {
                picked = ids.last().and_then(|id| card(id)).map(Chosen::Picked).or(picked);
            }
            CollectionEvent::Picked { key, .. } => picked = card(&key).map(Chosen::Picked).or(picked),
            _ => {}
        }
    }
    picked
}
