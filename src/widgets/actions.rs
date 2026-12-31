//! What an app can do, declared once for its keys, its menus and a list to search.

use super::{MenuItem, palette};
use crate::theme::usable;
use egui::{Context, Event, InputState, Key, KeyboardShortcut, Modifiers, Popup, Response, Ui, os::OperatingSystem};

/// Something the app can do, for [`Actions`]. `T` is how your app tells it from the others.
#[derive(Debug, Clone)]
#[must_use = "it does nothing outside `Actions`"]
pub struct Action<T> {
    pub(super) id: T,
    pub(super) label: String,
    pub(super) group: String,
    pub(super) keys: Vec<KeyboardShortcut>,
    pub(super) enabled: bool,
    pub(super) checked: Option<bool>,
    pub(super) danger: bool,
}

impl<T> Action<T> {
    /// An action with this text.
    pub fn new(id: T, label: impl Into<String>) -> Self {
        Self { id, label: label.into(), group: String::new(), keys: vec![], enabled: true, checked: None, danger: false }
    }
    /// What it belongs to, such as the menu it is in. The palette shows it before the text, and finds the action by it too.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }
    /// The keys that do it. Call it again for more of them: the first are the ones shown.
    ///
    /// Letters are those printed on the keys, whatever the layout, and `Modifiers::COMMAND` is Cmd on a Mac and Ctrl elsewhere.
    /// While the user types in a field, the keys that type and edit there go to the field: those without Ctrl, Cmd or Alt,
    /// function keys aside, the ones that move in the text, and Ctrl with A, Y, Z, Backspace or Delete.
    /// Any other component that has the keyboard keeps Enter, Space, Tab and the keys that move, and an open menu all keys without
    /// Ctrl, Cmd or Alt.
    ///
    /// Ctrl+C, Ctrl+X and Ctrl+V are shown but do nothing here, as egui turns them into `Event::Copy`, `Cut` and `Paste`.
    pub fn keys(mut self, modifiers: Modifiers, key: Key) -> Self {
        self.keys.push(KeyboardShortcut::new(modifiers, key));
        self
    }
    /// Whether it can be done now. If not, it is shown greyed out and its keys do nothing.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// Makes it something that is on or off, with a tick while on.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }
    /// Marks an action that destroys something.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// The keys as they are shown, or nothing.
    pub(super) fn shown_keys(&self, ctx: &Context) -> String {
        self.keys.first().map_or(String::new(), |keys| ctx.format_shortcut(keys))
    }
}

/// Everything a window can do, declared once: the keys work, menus show them, and a palette lets the user find an action by
/// typing. Whichever way one is asked for, [`show`](Self::show) returns it.
///
/// ```
/// # struct App { changed: bool, sidebar: bool }
/// # impl App {
/// # fn save(&mut self) {}
/// # fn draw(&mut self, ui: &mut egui::Ui) {
/// use egui::{Key, Modifiers};
/// use viewr::{Action, Actions, Menu};
///
/// #[derive(Clone, PartialEq)]
/// enum Do { Save, Sidebar }
///
/// // Before the rest of the window, so that the keys come here first.
/// let mut actions = Actions::new(ui, [
///     Action::new(Do::Save, "Save").group("File").keys(Modifiers::COMMAND, Key::S).enabled(self.changed),
///     Action::new(Do::Sidebar, "Show sidebar").group("View").keys(Modifiers::COMMAND, Key::B).checked(self.sidebar),
/// ])
/// .palette(Modifiers::COMMAND, Key::K);
///
/// Menu::new("File").show(ui, |ui| actions.item(ui, Do::Save));
///
/// // After it: the one place that does the work.
/// match actions.show(ui) {
///     Some(Do::Save) => self.save(),
///     Some(Do::Sidebar) => self.sidebar = !self.sidebar,
///     None => {}
/// }
/// # }
/// # }
/// ```
///
/// Keys do nothing while a [`Dialog`](crate::Dialog) is open. Ctrl+Shift+S is not Ctrl+S: other keys than those declared do
/// nothing. Shift only does not matter for digits and signs, as many keyboards need it to type them.
///
/// Without [`palette`](Self::palette) or [`open`](Self::open) there is no palette. A window has one, so declare its actions in one
/// `Actions`.
#[derive(Debug, Clone)]
#[must_use = "what was asked for is lost without `show`"]
pub struct Actions<T> {
    ctx: Context,
    pub(super) all: Vec<Action<T>>,
    asked: Option<T>,
    /// Whether keys count now.
    listens: bool,
    pub(super) hint: String,
    pub(super) nothing: String,
    pub(super) width: Option<f32>,
}

impl<T: Clone + PartialEq> Actions<T> {
    /// The actions there are in this frame, and whether the keys of one were pressed. An action that is left out is in no menu and
    /// not in the palette either.
    pub fn new(ui: &Ui, actions: impl IntoIterator<Item = Action<T>>) -> Self {
        let all: Vec<_> = actions.into_iter().collect();
        let listens = ui.is_enabled() && ui.memory(|m| m.top_modal_layer().is_none());
        let mut asked = None;
        if listens {
            let place = Place::of(ui.ctx());
            ui.input_mut(|i| {
                take(i, |pressed, key, _| {
                    let found = all.iter().flat_map(|action| action.keys.iter().map(move |keys| (action, keys)));
                    let found = found.filter(|(_, keys)| fits(pressed, key, keys) && !place.wants(pressed, key));
                    // Those that name Shift come first, then what can be done.
                    let Some((action, _)) = found.min_by_key(|(action, keys)| (!keys.modifiers.shift, !action.enabled)) else {
                        return false;
                    };
                    if action.enabled && asked.is_none() {
                        asked = Some(action.id.clone());
                    }
                    true
                });
            });
        }
        let (hint, nothing) = ("Search actions".into(), "Nothing found".into());
        Self { ctx: ui.ctx().clone(), all, asked, listens, hint, nothing, width: None }
    }

    /// Opens the palette with these keys: a list of all actions in front of the window, to search by typing. The up and down keys
    /// choose, Enter does it, and Escape, the same keys or a click beside it close the list.
    pub fn palette(self, modifiers: Modifiers, key: Key) -> Self {
        let keys = KeyboardShortcut::new(modifiers, key);
        let (ctx, open) = (&self.ctx, palette::is_open(&self.ctx));
        if self.listens || open {
            let place = Place::of(ctx);
            let mut pressed_now = false;
            ctx.input_mut(|i| {
                take(i, |pressed, key, repeat| {
                    let ours = fits(pressed, key, &keys) && !place.wants(pressed, key);
                    // Held down, they would open and close it all the time.
                    pressed_now |= ours && !repeat;
                    ours
                });
            });
            match (pressed_now, open) {
                (true, true) => palette::close(ctx),
                (true, false) => palette::open(ctx),
                _ => {}
            }
        }
        self
    }
    /// The text in the empty field of the palette.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
    /// What the palette says when no action has the text that was typed.
    pub fn nothing(mut self, text: impl Into<String>) -> Self {
        self.nothing = text.into();
        self
    }
    /// The width of the palette in points, instead of the theme's. A window that is narrower than this makes it narrower.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Opens the palette, such as from a button.
    pub fn open(&self, ui: &Ui) {
        palette::open(ui.ctx());
    }

    /// Draws an action as a [`MenuItem`], with its text, keys and tick. Returns nothing when it is not among the actions.
    pub fn item(&mut self, ui: &mut Ui, id: T) -> Option<Response> {
        let action = self.all.iter().find(|action| action.id == id)?;
        let mut item = MenuItem::new(&action.label).shortcut(action.shown_keys(ui.ctx()));
        if let Some(on) = action.checked {
            item = item.checked(on);
        }
        if action.danger {
            item = item.danger();
        }
        let r = ui.add_enabled(action.enabled, item);
        if r.clicked() {
            self.asked = Some(id);
        }
        Some(r)
    }

    /// Draws the palette while it is open, in the theme around `ui`. Returns the action to do, whether it was asked for with its
    /// keys, in a menu or in the palette.
    pub fn show(self, ui: &Ui) -> Option<T> {
        let picked = palette::show(ui, &self).map(|at| self.all[at].id.clone());
        picked.or(self.asked)
    }
}

/// Offers every key that was pressed, and whether it is only held down, and keeps those that are taken from everything else.
fn take(i: &mut InputState, mut takes: impl FnMut(Modifiers, Key, bool) -> bool) {
    i.events.retain(|event| match event {
        Event::Key { key, pressed: true, repeat, modifiers, .. } => !takes(*modifiers, *key, *repeat),
        _ => true,
    });
}

/// Whether these are the keys that were pressed.
fn fits(mut pressed: Modifiers, key: Key, keys: &KeyboardShortcut) -> bool {
    // On an AZERTY keyboard digits are typed with Shift, on others some of the signs are.
    let sign = (Key::Colon..=Key::Num9).contains(&key);
    pressed.shift &= keys.modifiers.shift || !sign;
    key == keys.logical_key && pressed.matches_exact(keys.modifiers)
}

/// What has the keyboard, and so comes before the actions for some keys.
#[derive(Clone, Copy)]
struct Place {
    field: bool,
    focus: bool,
    menu: bool,
    os: OperatingSystem,
}

impl Place {
    fn of(ctx: &Context) -> Self {
        let focus = ctx.memory(|m| m.focused().is_some());
        Self { field: ctx.text_edit_focused(), focus, menu: Popup::is_any_open(ctx), os: ctx.os() }
    }

    /// Whether it uses this key itself.
    fn wants(self, m: Modifiers, key: Key) -> bool {
        let command = m.command || m.ctrl || m.mac_cmd;
        let moves = (Key::ArrowDown..=Key::ArrowUp).contains(&key) || (Key::Home..=Key::PageDown).contains(&key);
        if self.field {
            // Option on a Mac, and AltGr on Windows, which comes as Ctrl with Alt, type signs too.
            let types = match self.os {
                OperatingSystem::Mac => !command,
                OperatingSystem::Windows => command == m.alt,
                _ => !command && !m.alt,
            };
            let edits = matches!(key, Key::Space | Key::Backspace | Key::Delete) || (command && matches!(key, Key::A | Key::Y | Key::Z));
            return moves || edits || (types && !(Key::F1..=Key::F35).contains(&key));
        }
        let plain = !command && !m.alt;
        plain && (self.menu || (self.focus && (moves || matches!(key, Key::Enter | Key::Space | Key::Tab))))
    }
}
