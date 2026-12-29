//! Checks across themes and components, drawn without a window. Here is what they share.

mod controls;
mod dialogs;
mod lists;
mod robust;
mod table;
mod themes;
mod window;

use crate::{theme::contrast, widgets::button_colors, *};
use egui::{Color32, Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Ui, epaint::ClippedShape, pos2, vec2};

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
    Page::new().show(ui, |ui| ui.label("Page"));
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
    });
    let dialog = Dialog::new("Dialog").status(Status::Info).text("Text").detail("Detail").cancel("Cancel").other("Other");
    dialog.show_with(ui, |ui| {
        TextInput::new(&mut text).autofocus().show(ui);
    });
    for status in [Status::Info, Status::Ok, Status::Warn, Status::Error] {
        notify(ui.ctx(), status, "Notice");
    }
    show_notices(ui);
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
