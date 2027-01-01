//! Checks across themes and components, drawn without a window. Here is what they share.

// A text with one part marked takes a list of one range.
#![allow(clippy::single_range_in_vec_init)]

mod actions;
mod controls;
mod dialogs;
mod forms;
mod highlight;
mod lists;
mod options;
mod own;
mod reorder;
mod robust;
mod states;
mod structure;
mod table;
mod themes;
mod window;

use crate::{
    theme::contrast,
    widgets::{badge_colors, button_colors, held_colors},
    *,
};
use egui::{
    Color32, Context, Event, EventFilter, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Ui, epaint::ClippedShape, pos2, vec2,
};

fn frame(ctx: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> Vec<ClippedShape> {
    let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0))), events, ..Default::default() };
    let mut out = ctx.run_ui(input, draw);
    out.textures_delta.clear();
    out.shapes
}

fn with(theme: Theme) -> Context {
    let ctx = Context::default();
    install(&ctx, theme);
    ctx
}

fn button(at: Pos2, pressed: bool) -> Vec<Event> {
    vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]
}

fn key(key: Key) -> Vec<Event> {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }).into()
}

/// How many shapes with cut corners were drawn, which only the technical style has.
fn cuts(shapes: &[ClippedShape]) -> usize {
    fn walk(s: &Shape) -> usize {
        match s {
            Shape::Vec(v) => v.iter().map(walk).sum(),
            Shape::Path(p) if p.closed => 1,
            _ => 0,
        }
    }
    shapes.iter().map(|s| walk(&s.shape)).sum()
}

/// One of every component.
fn everything(ui: &mut Ui) {
    let (mut text, mut on, mut n, mut choice) = (String::from("text"), true, 3, 2);
    TitleBar::new("Title").show(ui, |ui| Menu::new("Bar").show(ui, |_| ()));
    MenuBar::new().docked().show(ui, |ui| Menu::new("Docked").show(ui, |_| ()));
    StatusBar::new().show(ui, |ui| ui.label("Status"));
    Sidebar::left("everything").show(ui, |ui| ui.label("Sidebar"));
    Grid::new().show(ui, |grid| (0..3).for_each(|_| _ = grid.cell(|ui| Card::new("Cell").show(ui, |ui| ui.label("Text")))));
    Card::new("Title").show(ui, |ui| {
        for kind in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Quiet, ButtonKind::Danger] {
            Button::new("Button").kind(kind).show(ui);
        }
        TextInput::new(&mut text).hint("Hint").error(Some("Wrong")).show(ui);
        Dropdown::new(&mut choice, &[1, 2, 3], |n| n.to_string()).show(ui);
        Checkbox::new(&mut on, "Checkbox").show(ui);
        Switch::new(&mut on, "Switch").show(ui);
        Radio::new(&mut choice, 2, "Radio").show(ui);
        Tabs::new(&mut choice, &[1, 2, 3], |n| n.to_string()).show(ui);
        MenuBar::new().show(ui, |ui| Menu::new("Menu").show(ui, |ui| MenuItem::new("Item").show(ui)));
        Slider::new(&mut n, 0..=10).show(ui);
        Progress::new(0.5).show(ui);
        let columns = [Column::new("Column"), Column::new("Number").right()];
        let mut sort = Some(Sort { column: 0, descending: false });
        Table::new(&columns).sort(&mut sort).select(&mut Some(1)).show(ui, 3, |row| {
            row.text("Text");
            row.cell(|ui| ui.label("Label"));
        });
        everything_more(ui);
    });
    // Last, as they take all the room that is left.
    Page::new().show(ui, |ui| ui.label("Page"));
    for pattern in [Pattern::Grid, Pattern::Dots] {
        Page::new().pattern(pattern).show(ui, |ui| ui.label("Pattern"));
    }
    let dialog = Dialog::new("Dialog").status(Status::Info).text("Text").detail("Detail").cancel("Cancel").other("Other");
    dialog.show_with(ui, |ui| {
        TextInput::new(&mut text).autofocus().show(ui);
    });
    let keys = |action: Action<usize>| action.keys(Modifiers::COMMAND, Key::S).keys(Modifiers::NONE, Key::Delete);
    let actions =
        [Action::new(0, "Action").group("Group").checked(true), Action::new(1, "Danger").danger(), Action::new(2, "Off").enabled(false)];
    let mut actions = Actions::new(ui, actions.map(keys)).palette(Modifiers::NONE, Key::F1);
    (0..4).for_each(|id| _ = actions.item(ui, id));
    actions.show(ui);
    for status in [Status::Info, Status::Ok, Status::Warn, Status::Error] {
        notify(ui.ctx(), status, "Notice");
    }
    Notice::new(Status::Ok, "Notice with an action").action("everything", "Undo").send(ui.ctx());
    show_notices(ui);
}

fn everything_more(ui: &mut Ui) {
    let (mut text, mut on, mut n, mut high, mut choice) = (String::from("text"), true, 3, 7, 2);
    FormField::new("Field").help("Help").show(ui, |ui| TextInput::new(&mut text).reveal("Show").clear("Clear").unit("kg").show(ui));
    FormField::new("Wrong").error(Some("Wrong")).show(ui, |ui| NumberInput::new(&mut n).range(0..=9).unit("kg").buttons(true).show(ui));
    TextInput::new(&mut text).lines(3).clear("Clear").show(ui);
    Checkbox::new(&mut on, "Half").half(true).show(ui);
    Spinner::new().show(ui);
    for status in [None, Some(Status::Ok)] {
        StatusDot::new(status).text("Text").glow(true).pulse(true).show(ui);
    }
    Progress::endless().show(ui);
    Progress::endless().ring().show(ui);
    Progress::new(0.6).ring().text("60 %").show(ui);
    Button::new("Busy").icon("★").busy(true).show(ui);
    for pressed in [true, false] {
        Button::new("Icon").icon("★").only_icon().pressed(pressed).show(ui);
    }
    CopyButton::new("Text").show(ui);
    CopyButton::new("Text").label("Copy").show(ui);
    Badge::new("9").status(Status::Error).show(ui);
    Highlight::new("Marked text", [0..6]).show(ui);
    Highlight::new("Marked text ".repeat(20), [0..6]).truncate().show(ui);
    Banner::new(Status::Warn, "Banner").open(&mut on).action("Action").show(ui);
    EmptyState::new("Empty").text("Text").icon("★").action("Action").show(ui);
    List::new(&mut choice, &[1, 2, 3], |n| n.to_string()).icon(|_| "★").badge(|n| (*n > 1).then(|| Badge::new("9"))).show(ui);
    Dropdown::new(&mut choice, &[1, 2, 3], |n| n.to_string()).search("Search").show(ui);
    let mut several = vec![1, 3];
    List::many(&mut several, &[1, 2, 3], |n| n.to_string()).icon(|_| "★").show(ui);
    Dropdown::many(&mut several, &[1, 2, 3], |n| n.to_string()).hint("None").show(ui);
    Dropdown::many(&mut several, &[1, 2, 3], |n| n.to_string()).search("Search").show(ui);
    TextInput::new(&mut text).suggestions(&["text", "texts"]).show(ui);
    let (mut closed, mut moved) = (None, None);
    List::new(&mut choice, &[1, 2, 3], |n| n.to_string()).highlight(|_| vec![0..1]).reorder(&mut moved).show(ui);
    let tabs = Tabs::new(&mut choice, &[1, 2, 3], |n| "Tab".repeat(20 * n)).mark(|n| *n > 1);
    tabs.close(&mut closed).reorder(&mut moved).scroll().show(ui);
    RangeSlider::new(&mut n, &mut high, 0..=10).show(ui);
    let mut many = [1, 2].into();
    Table::new(&[Column::new("Many")]).id("many").select_many(&mut many).show(ui, 3, |row| row.text("Text"));
    Collapsible::new("Section").starts_open().show(ui, |ui| ui.label("Inside"));
    let r = Button::new("Popover").show(ui);
    popover(ui, &r, |ui| Dropdown::new(&mut choice, &[1, 2, 3], |n| n.to_string()).show(ui));
    for split in [Split::columns("beside"), Split::rows("above").fixed()] {
        split.height(80.0).show(ui, |split| (0..3).for_each(|_| _ = split.pane(|ui| ui.label("Pane"))));
    }
}

/// Each text drawn that has marks, with what is marked in it.
pub(crate) fn marks(shapes: &[ClippedShape]) -> Vec<(String, Vec<String>)> {
    let drawn = shapes.iter().filter_map(|s| if let Shape::Text(t) = &s.shape { Some(&t.galley.job) } else { None });
    let all = drawn.map(|job| {
        let marked = job.sections.iter().filter(|s| !s.format.underline.is_empty());
        (job.text.clone(), marked.map(|s| job.text[s.byte_range.start.0..s.byte_range.end.0].to_owned()).collect::<Vec<_>>())
    });
    all.filter(|(_, marked)| !marked.is_empty()).collect()
}

/// Every text drawn, with its place.
fn texts(shapes: &[ClippedShape]) -> Vec<(String, Rect)> {
    fn walk(s: &Shape, out: &mut Vec<(String, Rect)>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            Shape::Text(t) => out.push((t.galley.text().to_owned(), s.visual_bounding_rect())),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|s| walk(&s.shape, &mut out));
    out
}

fn place(shapes: &[ClippedShape], text: &str) -> Pos2 {
    texts(shapes).into_iter().find(|(t, _)| t == text).unwrap_or_else(|| panic!("no “{text}”")).1.center()
}

/// Draws a whole window a few times, and returns the texts of the last frame.
fn window(ctx: &Context, mut draw: impl FnMut(&mut Ui)) -> Vec<(String, Rect)> {
    let mut shapes = vec![];
    (0..40).for_each(|_| shapes = frame(ctx, vec![], &mut draw));
    texts(&shapes)
}

fn find(texts: &[(String, Rect)], text: &str) -> Option<Rect> {
    texts.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
}
