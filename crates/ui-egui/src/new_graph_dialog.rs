//! File ▸ New ▸ Graph: the templates by category on the left, under a category list, a filter menu and a grid or list
//! switch; the graph's name, size and the package it goes in on the right; Create and Cancel at the foot

use craft_behavior::IconId;
use craft_ui::buttons::IconButton;
use craft_ui::contract::{ActivateOn, Bind, Entry, FieldLayout, LeastWidth, Props as _, Show as _, ShowContainer as _, Sizing};
use craft_ui::dialog::Dialog;
use craft_ui::display::{Shade, Text};
use craft_ui::form::Field;
use craft_ui::layout_components::Row;
use craft_ui::pickers::Select;
use craft_ui::runtime::env::Env;
use craft_ui::sections::{DialogRole, FooterButton};
use craft_ui::style::TypeRole;
use craft_ui::text::{TextField, link_toggle};
use egui::{Align, Layout, Ui, vec2};
use materialcraft_engine::core::GraphKind;
use serde_json::json;

use crate::MaterialCraftApp;
use crate::i18n::tr;
use crate::template_browser::{BrowserView, Chosen};
use crate::template_card::{FUNCTION_TEMPLATE, TemplateCard};

/// The sides a new graph can have, in pixels
const SIDES: [u32; 6] = [256, 512, 1024, 2048, 4096, 8192];
/// The window's size when it first opens, in points: room for four template cards to a row beside the settings
const WINDOW_SIZE: egui::Vec2 = vec2(1000.0, 680.0);
/// The foot's buttons by the index they are given to the window
const CREATE_BUTTON: usize = 0;

/// Open the window for a kind of graph, aimed at the active package (or a new one when none is open)
pub(crate) fn open(app: &mut MaterialCraftApp, kind: GraphKind) {
    app.ui.new_graph_kind = kind;
    if kind == GraphKind::Function {
        app.ui.new_graph_template = FUNCTION_TEMPLATE.into();
    } else if app.ui.new_graph_template == FUNCTION_TEMPLATE {
        app.ui.new_graph_template = "pbr".into();
    }
    show_chosen_card(app);
    // A panorama opens at its proportions; a square template keeps the size the window was left at
    if let Some(template) = materialcraft_engine::samples::find(&app.ui.new_graph_template).filter(|template| template.width_per_height > 1) {
        app.ui.new_graph_linked = false;
        fit_height(app, template.width_per_height);
    }
    app.ui.new_graph_package = app.session.has_package().then_some(app.session.document_id);
    app.ui.windows.new_graph = true;
}

/// Widen the category and the filter until they list the chosen template's card
fn show_chosen_card(app: &mut MaterialCraftApp) {
    let Some(card) = crate::template_card::find(&app.ui.new_graph_template) else { return };

    if app.ui.new_graph_category.is_some_and(|category| category != card.category) {
        app.ui.new_graph_category = None;
    }
    match card.kind {
        GraphKind::Material => app.ui.new_graph_shows_material = true,
        GraphKind::Function => app.ui.new_graph_shows_function = true,
    }
}

/// Pick a card: its kind decides the graph's kind, and a panorama's height follows its width
fn choose(app: &mut MaterialCraftApp, card: &TemplateCard) {
    let ratio = |id: &str| materialcraft_engine::samples::find(id).map_or(1, |template| template.width_per_height.max(1));
    let (before, after) = (ratio(&app.ui.new_graph_template), ratio(card.id));
    app.ui.new_graph_kind = card.kind;
    app.ui.new_graph_template = card.id.to_string();
    if before != after {
        app.ui.new_graph_linked = after == 1;
        fit_height(app, after);
    }
}

/// Make the height the width divided by `width_per_height`, widening a graph too narrow to keep that ratio
fn fit_height(app: &mut MaterialCraftApp, width_per_height: u32) {
    app.ui.new_graph_size = app.ui.new_graph_size.max(SIDES[0] * width_per_height).min(SIDES[SIDES.len() - 1]);
    app.ui.new_graph_height = (app.ui.new_graph_size / width_per_height).max(SIDES[0]);
}

/// The open packages a graph can go in, as `(id, label)` in the session's order
fn packages(app: &MaterialCraftApp) -> Vec<(u64, String)> {
    app.session
        .open_packages()
        .into_iter()
        .map(|(id, package, path, _)| {
            let label = match path {
                Some(path) => format!("{} — {path}", package.name),
                None => format!("{} (#{id})", package.name),
            };
            (id, label)
        })
        .collect()
}

/// The window over the `new_graph_*` fields of the app's state, which Home and the menus also set
pub(crate) fn show(app: &mut MaterialCraftApp, ui: &mut Ui) {
    let pictures = app.thumbs.templates(ui.ctx());
    let packages = packages(app);
    let title = if app.ui.new_graph_kind == GraphKind::Function { tr("New function graph") } else { tr("New graph") };
    let mut open = app.ui.windows.new_graph;
    // The body may run more than once in a pass: an activation any run reports counts
    let mut activated = false;
    // Create closes the window only once the graph is made
    let buttons = [FooterButton::new(tr("Create"), DialogRole::Accept).stays_open(true), FooterButton::new(tr("Cancel"), DialogRole::Cancel)];
    let shown = Dialog::new(title)
        .id_salt("new_graph")
        .resizable(true)
        .overlay(|overlay| overlay.body_scroll(false).size(WINDOW_SIZE))
        .opened(Bind::bound(&mut open))
        .buttons(buttons)
        .show(ui, |ui, _| activated |= body(app, ui, &pictures, &packages));
    app.ui.windows.new_graph = open;

    if open && (activated || shown.output.picked == Some(CREATE_BUTTON)) {
        let fits = app.ui.new_graph_package.is_none_or(|target| packages.iter().any(|(id, _)| *id == target));
        if !fits {
            app.toast(tr("The package chosen for the graph is no longer open"), true);
        } else if run(app) {
            app.ui.windows.new_graph = false;
        }
    }
}

/// The templates and the settings side by side; true when a card was activated to create the graph
fn body(app: &mut MaterialCraftApp, ui: &mut Ui, pictures: &craft_ui::primitives::Thumbnails<craft_ui::shell::ThumbKey>, packages: &[(u64, String)]) -> bool {
    let settings_width = LeastWidth::DockColumn.points(Env::of(ui).tokens.tokens());
    let gap = ui.spacing().item_spacing.x * 4.0;
    let mut activated = false;
    ui.horizontal_top(|ui| {
        let height = ui.available_height();
        let browser_width = (ui.available_width() - settings_width - gap).max(settings_width);
        ui.allocate_ui_with_layout(vec2(browser_width, height), Layout::top_down(Align::Min), |ui| {
            ui.set_width(browser_width);
            activated = templates(app, ui, pictures);
        });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(vec2(settings_width, height), Layout::top_down(Align::Min), |ui| {
            ui.set_width(settings_width);
            settings(app, ui, packages);
        });
    });
    activated
}

/// The template browser; a picked card is chosen, and true when it was activated
fn templates(app: &mut MaterialCraftApp, ui: &mut Ui, pictures: &craft_ui::primitives::Thumbnails<craft_ui::shell::ThumbKey>) -> bool {
    let selected = app.ui.new_graph_template.clone();
    let ui_state = &mut app.ui;
    let mut view = BrowserView {
        category: &mut ui_state.new_graph_category,
        list: &mut ui_state.new_graph_list,
        shows_material: &mut ui_state.new_graph_shows_material,
        shows_function: &mut ui_state.new_graph_shows_function,
    };
    crate::template_browser::toolbar(ui, &mut view, "new_graph");
    let chosen = crate::template_browser::cards(ui, &view, pictures, Some(&selected), ActivateOn::DoubleClick, true);
    match chosen {
        Some(Chosen::Picked(card)) => {
            choose(app, &card);
            false
        }
        Some(Chosen::Activated(card)) => {
            choose(app, &card);
            true
        }
        None => false,
    }
}

/// The graph's name with its help, its size (a material graph only) and the package it goes in
fn settings(app: &mut MaterialCraftApp, ui: &mut Ui, packages: &[(u64, String)]) {
    let help_id = egui::Id::unique("new_graph_name_help");
    let mut help = ui.ctx().data(|data| data.get_temp::<bool>(help_id)).unwrap_or(false);
    ui.horizontal(|ui| {
        Text::new(tr("Graph name")).role(TypeRole::BodyStrong).show(ui);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = tr("About graph names");
            if IconButton::new(IconId::new("question_mark")).label(label).tooltip(label).selected(help).show(ui).clicked() {
                help = !help;
            }
        });
    });
    ui.ctx().data_mut(|data| data.insert_temp(help_id, help));
    let placeholder = crate::template_card::find(&app.ui.new_graph_template).map_or("", |card| card.label);
    let _ = TextField::new(tr("Graph name"), Bind::bound(&mut app.ui.new_graph_name)).placeholder(tr(placeholder)).sizing(Sizing::FillWidth).show(ui);
    if help {
        Text::new(tr(
            "The name the graph is listed under in its package. A name the package already uses gets a number, and an empty name takes the template's. Names cannot contain slashes.",
        ))
        .shade(Shade::Muted)
        .show(ui);
    }

    if app.ui.new_graph_kind == GraphKind::Material {
        let sides: Vec<Entry<u32>> = SIDES.iter().map(|&side| Entry::new(side, format!("{side} px"))).collect();
        let size = (&mut app.ui.new_graph_size, &mut app.ui.new_graph_height, &mut app.ui.new_graph_linked);
        Field::new(tr("Size")).layout(FieldLayout::Above).id_salt("size").show(ui, |ui, _| {
            Row::new().show(ui, |ui, _| {
                let _ = Select::new(tr("Width"), Bind::bound(&mut *size.0), &sides).sizing(Sizing::FillWidth).show(ui);
                let _ = link_toggle(tr("Keep the width and height the same"), Bind::bound(&mut *size.2)).show(ui);
                if *size.2 {
                    *size.1 = *size.0;
                }
                let _ = Select::new(tr("Height"), Bind::bound(&mut *size.1), &sides).enabled(!*size.2).sizing(Sizing::FillWidth).show(ui);
            });
        });
    }

    let mut destinations = vec![Entry::new(None, tr("New package").to_owned())];
    destinations.extend(packages.iter().map(|(id, label)| Entry::new(Some(*id), label.clone())));
    Field::new(tr("Create graph in")).layout(FieldLayout::Above).id_salt("package").show(ui, |ui, _| {
        // A package closed while the window is open is no entry: the placeholder asks for another
        let _ = Select::new(tr("Create graph in"), Bind::bound(&mut app.ui.new_graph_package), &destinations)
            .placeholder(tr("Choose a package"))
            .sizing(Sizing::FillWidth)
            .show(ui);
    });
}

/// Create the graph. Returns true when it was created
fn run(app: &mut MaterialCraftApp) -> bool {
    let target = app.ui.new_graph_package;
    let kind = if app.ui.new_graph_kind == GraphKind::Function { "function" } else { "material" };
    let height = if app.ui.new_graph_linked { app.ui.new_graph_size } else { app.ui.new_graph_height };
    let mut parameters = json!({
        "kind": kind,
        "template": app.ui.new_graph_template,
        "size": app.ui.new_graph_size,
        "height": height,
        "document": target,
        "newPackage": target.is_none(),
    });
    // An empty name leaves the engine to name the graph after its template
    let name = app.ui.new_graph_name.trim();
    if !name.is_empty() {
        parameters["name"] = json!(name);
    }
    let created = app.run("file.new", parameters).is_some();
    if created {
        app.ui.frame_all = true;
    }
    created
}
