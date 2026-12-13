//! Help ▸ Home screen, also shown at startup: start a graph from a template, listed as the New graph window lists them,
//! open a package or a recent one, and find the tutorials, documentation and community

use craft_ui::choice::Checkbox;
use craft_ui::contract::{ActivateOn, Bind, Props as _, Show as _, ShowContainer as _};
use craft_ui::dialog::Dialog;
use craft_ui::display::{Shade, Text};
use craft_ui::layout_components::Stack;
use craft_ui::runtime::commands::CommandRef;
use craft_ui::shell::{RecentFile, RecentSort, RecentView, StartAction, StartLayout, StartLink, StartPlace, StartScreen};
use craft_ui::style::TypeRole;
use egui::Ui;

use crate::MaterialCraftApp;
use crate::i18n::tr;
use crate::template_browser::{BrowserView, Chosen};
use crate::template_card::TemplateCard;

/// The height of Home's template browser, in points: one row of cards, scrolling for more, so the recent packages and
/// Show at startup stay in view below it
const TEMPLATES_HEIGHT: f32 = 190.0;

/// The links down the left side, under their headings: (heading, [(label, Help menu id)])
const LINKS: [(&str, &[(&str, &str)]); 2] = [
    ("Learn", &[("Tutorials", "ui.help.tutorials"), ("Documentation", "ui.help.docs"), ("What's new", "ui.help.news")]),
    ("Community", &[("Community (Discord)", "ui.help.discord"), ("Report a bug", "ui.help.bug"), ("All Craft apps", "ui.help.apps")]),
];

/// Home as a tool window over the start screen: it leaves the app usable behind it, and closes on every action it runs
pub(crate) fn show(app: &mut MaterialCraftApp, ui: &mut Ui) {
    let pictures = app.thumbs.templates(ui.ctx());
    // The links run the Help menu's commands, so Home and the menu open a page the one way automation also reaches.
    // "Learn" leads the rail's links and "Community" its footer; the rail shows no group headings
    let [(_, learn), (_, community)] = LINKS;
    let link_rows = |rows: &[(&'static str, &'static str)]| -> Vec<StartLink> {
        rows.iter().map(|&(label, id)| StartLink::command(tr(label), None, CommandRef::new(id))).collect()
    };
    let (links, footer_links) = (link_rows(learn), link_rows(community));
    // Production lists no recent packages in the browser, where a path cannot be opened again.
    #[cfg(not(target_arch = "wasm32"))]
    let recent: Vec<RecentFile> = app.ui.recent.iter().map(|path| RecentFile::new(path, file_name(path))).collect();
    #[cfg(target_arch = "wasm32")]
    let recent: Vec<RecentFile> = Vec::new();
    let version = format!("{} {}", tr("Version"), materialcraft_engine::VERSION);
    let ui_state = &mut app.ui;
    let show_home = &mut ui_state.prefs.show_home;
    // The same browser as the New graph window's, over the same choices: a click on a card opens that window on it
    let mut browser = BrowserView {
        category: &mut ui_state.new_graph_category,
        list: &mut ui_state.new_graph_list,
        shows_material: &mut ui_state.new_graph_shows_material,
        shows_function: &mut ui_state.new_graph_shows_function,
    };
    let mut chosen = None;

    let mut open = ui_state.windows.home;
    // Production's fixed Home size, kept inside the window; the rail and the page scroll on their own
    let shown = Dialog::new(tr("Home"))
        .id_salt("home")
        .modeless()
        .resizable(true)
        .overlay(|overlay| overlay.body_scroll(false).size(egui::vec2(1018.0, 670.0)))
        .opened(Bind::bound(&mut open))
        .show(ui, |ui, _| {
            // Production shows the list newest first and saves neither choice.
            let (mut view, mut sort) = (RecentView::List, RecentSort::Opened);
            StartScreen::new(Bind::bound(&mut view), Bind::bound(&mut sort), &recent)
                .home_layout(tr("Welcome to MaterialCraft"), &footer_links)
                .layout(StartLayout::Greeting)
                .new_label(tr("New graph..."))
                .open_label(tr("Open package..."))
                .links(&links)
                .recent_title(tr("Recent packages"))
                .max_recent(recent.len())
                .section(StartPlace::BeforeRecent, |ui, _| {
                    Text::new(tr(
                        "Build tileable materials from noises, patterns and filters, see them live in 2D and 3D, and export the maps for any engine.",
                    ))
                    .shade(Shade::Muted)
                    .show(ui);
                    Text::new(version.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                    Text::new(tr("Start from a template")).role(TypeRole::BodyStrong).show(ui);
                    crate::template_browser::toolbar(ui, &mut browser, "home");
                    // The page scrolls, so the grid gets a room of its own to scroll in
                    let _ = Stack::new().room_height(TEMPLATES_HEIGHT).show(ui, |ui, _| {
                        // The body runs twice in a pass; keep an activation either run reports
                        if let Some(Chosen::Activated(card)) = crate::template_browser::cards(ui, &browser, &pictures, None, ActivateOn::Click, false) {
                            chosen = Some(card);
                        }
                    });
                })
                .section(StartPlace::AfterSections, |ui, _| {
                    let _ = Checkbox::new(Bind::bound(&mut *show_home)).label(tr("Show at startup")).show(ui);
                })
                .show(ui)
                .actions
        });
    app.ui.windows.home = open;

    // The body may run twice in a pass; the last run's actions are the pass's.
    for action in shown.inner.unwrap_or_default() {
        run_action(app, ui.ctx(), action);
    }
    if let Some(card) = chosen
        && !crate::native_dialogs::pending(app)
    {
        begin_with(app, &card);
    }
}

/// Run what the user did on the start screen. A recent package or a template waits while a file dialog is open, and
/// Home stays open then; the start screen reads no command state, so its cards look enabled.
fn run_action(app: &mut MaterialCraftApp, ctx: &egui::Context, action: StartAction) {
    let waits = crate::native_dialogs::pending(app);
    match action {
        StartAction::New => {
            app.ui.windows.home = false;
            crate::new_graph_dialog::open(app, materialcraft_engine::core::GraphKind::Material);
        }
        StartAction::Open => {
            app.ui.windows.home = false;
            crate::menus::invoke(app, ctx, "file.open");
        }
        #[cfg(not(target_arch = "wasm32"))]
        StartAction::OpenRecent(path) if !waits => {
            crate::windows::open_path(app, &path.to_string_lossy());
            app.ui.windows.home = false;
        }
        // The props Home sets offer no other action (no remove, pinned folders or templates: Home lists its own).
        _ => {}
    }
}

/// A card opens the New graph window with its template chosen
fn begin_with(app: &mut MaterialCraftApp, card: &TemplateCard) {
    app.ui.windows.home = false;
    app.ui.new_graph_template = card.id.to_string();
    crate::new_graph_dialog::open(app, card.kind);
}

/// The name a recent package is listed by: its file name, else the whole path
#[cfg(not(target_arch = "wasm32"))]
fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(|| path.to_owned(), |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use crate::{MaterialCraftApp, UiState};

    fn home(recent: &[&str]) -> Harness<'static, MaterialCraftApp> {
        let mut app = MaterialCraftApp::headless(materialcraft_engine::sample_session(), UiState::default());
        app.ui.recent = recent.iter().map(|path| (*path).to_owned()).collect();
        app.ui.windows.home = true;
        let mut harness = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
            MaterialCraftApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
            app
        });
        harness.run_steps(6);
        harness
    }

    /// A template card on Home opens the New graph window with that template chosen
    #[test]
    fn a_template_card_opens_the_new_graph_window_on_it() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::By;
        let mut harness = home(&[]);

        harness.get(By::new().role(Role::ListItem).label_contains("Atomic sample")).click();
        harness.run_steps(4);

        let app = harness.state();
        assert!(app.ui.windows.new_graph && !app.ui.windows.home, "Home gives way to the New graph window");
        assert_eq!(app.ui.new_graph_template, "atomics");
    }

    /// Home lists each recent package by its file name, inside the window, with Show at startup below.
    #[test]
    fn recent_packages_and_show_at_startup_are_in_view() {
        let harness = home(&["/tmp/a.sbs", "/projects/Materials/brick wall variations final.sbs"]);
        let window = harness.query_all_by_label("Home").map(|node| node.rect()).max_by(|a, b| a.area().total_cmp(&b.area())).expect("the Home window");
        for name in ["a.sbs", "brick wall variations final.sbs", "Show at startup"] {
            let found = harness.query_all_by_label_contains(name).next().unwrap_or_else(|| panic!("{name} is listed"));
            let rect = found.rect();
            assert!(rect.height() > 1.0 && window.contains_rect(rect), "{name} shows inside the window: {rect:?}");
        }
    }
}
