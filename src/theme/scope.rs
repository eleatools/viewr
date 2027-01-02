//! Finding the theme that applies, and setting it for the app, a section or one component.

use super::{Palette, Style, Theme, fonts};
use egui::{Color32, Context, Id, ThemePreference, Ui, UiBuilder, UiStackInfo};
use std::sync::Arc;

const TAG: &str = "viewr.theme";

/// What the app asked for, and the theme being drawn with.
#[derive(Clone, Default)]
struct Installed {
    wanted: Option<Wanted>,
    /// Whether `wanted` has yet to take effect.
    fresh: bool,
    current: Option<Arc<Theme>>,
}

/// The theme of the app, or one for when the system is light and one for when it is dark.
#[derive(Clone)]
enum Wanted {
    Always(Arc<Theme>),
    System { light: Arc<Theme>, dark: Arc<Theme> },
}

/// Changes the theme between frames, so that no frame is drawn half in one theme and half in another, and the fonts are
/// loaded before they are used.
struct Switch;

impl egui::Plugin for Switch {
    fn debug_name(&self) -> &'static str {
        "viewr theme"
    }
    fn setup(&mut self, ctx: &Context) {
        fonts::add(ctx);
    }
    // Before the pass rather than at its beginning, when egui has already copied its style for the frame.
    fn input_hook(&mut self, ctx: &Context, input: &mut egui::RawInput) {
        let system = input.system_theme.unwrap_or_else(|| ctx.options(|o| o.fallback_theme));
        let changed = ctx.data_mut(|d| {
            let installed = d.get_temp_mut_or_default::<Installed>(Id::unique(TAG));
            let (theme, preference) = match installed.wanted.as_ref()? {
                Wanted::Always(theme) if theme.palette.dark => (theme, ThemePreference::Dark),
                Wanted::Always(theme) => (theme, ThemePreference::Light),
                Wanted::System { light, .. } if system == egui::Theme::Light => (light, ThemePreference::System),
                Wanted::System { dark, .. } => (dark, ThemePreference::System),
            };
            let theme = theme.clone();
            let same = installed.current.as_ref().is_some_and(|current| Arc::ptr_eq(current, &theme));
            if same && !installed.fresh {
                return None;
            }
            (installed.current, installed.fresh) = (Some(theme.clone()), false);
            Some((theme, preference))
        });
        if let Some((theme, preference)) = changed {
            // It is also what the window's own title bar follows.
            ctx.set_theme(preference);
            ctx.all_styles_mut(|s| theme.apply(s));
        }
    }
}

fn want(ctx: &Context, wanted: Wanted) {
    ctx.add_plugin(Switch);
    ctx.data_mut(|d| {
        let installed = d.get_temp_mut_or_default::<Installed>(Id::unique(TAG));
        (installed.wanted, installed.fresh) = (Some(wanted), true);
    });
    ctx.request_repaint();
}

/// Sets the theme of the app, from the next frame on. Call it at start, and again whenever the theme changes, such as from
/// your settings. It needs nothing but egui's context, so it works in any egui program.
///
/// For a light and a dark theme that change with the system, use [`follow_system`].
///
/// egui's `set_fonts` takes away the fonts it is not given, also those of the theme. An app that uses it does so before this, or adds
/// its font with [`Fonts::load`](crate::Fonts::load) instead.
pub fn install(ctx: &Context, theme: Theme) {
    want(ctx, Wanted::Always(Arc::new(theme.sound())));
}

/// Sets two themes for the app in place of one: `light` while the user's system is light, and `dark` while it is dark. The app
/// changes along with the system.
///
/// ```
/// use viewr::{Palette, Style, Theme};
///
/// enum Look { System, Light, Dark }
///
/// // At start, and again when the user chooses another in your settings.
/// fn set_look(ctx: &egui::Context, look: Look) {
///     let light = Theme::new(Style::SOFT, Palette::TEAL_LIGHT);
///     let dark = Theme::new(Style::SOFT, Palette::TEAL_DARK);
///     match look {
///         Look::System => viewr::follow_system(ctx, light, dark),
///         Look::Light => viewr::install(ctx, light),
///         Look::Dark => viewr::install(ctx, dark),
///     }
/// }
/// ```
///
/// Windows, macOS and browsers tell which it is. Where the system does not, as with eframe on a Linux desktop, the app is dark,
/// unless egui's option `fallback_theme` says light.
pub fn follow_system(ctx: &Context, light: Theme, dark: Theme) {
    let [light, dark] = [light, dark].map(|theme| Arc::new(theme.sound()));
    want(ctx, Wanted::System { light, dark });
}

/// The theme that applies here: that of the nearest section, or else the app's. Use its colours when drawing something of
/// your own.
///
/// Before the first [`install`] or [`follow_system`] has taken effect, this is the default theme with egui's fonts.
pub fn theme(ui: &Ui) -> Arc<Theme> {
    if let Some(t) = ui.stack().iter().find_map(|node| node.tags().get_downcast::<Arc<Theme>>(TAG)) {
        return t.clone();
    }
    let installed = ui.ctx().data(|d| d.get_temp::<Installed>(Id::unique(TAG)));
    installed.and_then(|i| i.current).unwrap_or_else(|| Arc::new(Theme::default().fonts(super::Fonts::EGUI)))
}

/// Draws `contents` as a section with a theme of its own. `change` is given the theme that applies here and returns the
/// section's, so whatever it leaves alone keeps following the app:
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// viewr::theme_scope(ui, |t| t.style(viewr::Style::TECHNICAL), |ui| {
///     viewr::Button::new("Run").show(ui);
/// });
/// # }
/// ```
///
/// The lists that viewr's components open belong to their section. A window or popup opened with egui starts from the app's
/// theme; pass the section's on by taking `theme(ui)` outside and calling `theme_scope` with it inside.
pub fn theme_scope<R>(ui: &mut Ui, change: impl FnOnce(Theme) -> Theme, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let t = Arc::new(change(Theme::clone(&theme(ui))).sound());
    let info = carry(UiStackInfo::default(), &t);
    ui.scope_builder(UiBuilder::new().ui_stack_info(info), |ui| {
        t.apply(ui.style_mut());
        contents(ui)
    })
    .inner
}

/// Marks a `Ui` with the theme of its contents.
pub(crate) fn carry(info: UiStackInfo, theme: &Arc<Theme>) -> UiStackInfo {
    info.with_tag_value(TAG, theme.clone())
}

/// What one component changes about the theme around it. Give a component of your own one of these, so that whoever uses it can change its
/// style, palette and accent, as with those of viewr:
///
/// ```
/// use viewr::{Overrides, egui};
///
/// #[derive(Default)]
/// struct Dot {
///     over: Overrides,
/// }
///
/// impl Dot {
///     fn accent(mut self, accent: egui::Color32) -> Self {
///         self.over.accent = Some(accent);
///         self
///     }
///     fn show(self, ui: &mut egui::Ui) -> egui::Response {
///         self.over.alone(ui, |ui, t| {
///             let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(t.scaled(12.0)), egui::Sense::hover());
///             ui.painter().circle_filled(rect.center(), rect.width() / 2.0, t.palette.accent);
///             response
///         })
///     }
/// }
/// ```
#[derive(Debug, Default, Clone)]
#[non_exhaustive]
pub struct Overrides {
    /// Another style.
    pub style: Option<Style>,
    /// Another palette.
    pub palette: Option<Palette>,
    /// Another accent, also in place of that of `palette`.
    pub accent: Option<Color32>,
    /// Drawn in the theme of the component.
    pub(crate) tooltip: Option<String>,
}

impl Overrides {
    /// The theme with these changes, or nothing when there are none.
    fn change(self, t: &Theme) -> Option<Theme> {
        let Self { style, palette, accent, .. } = self;
        if style.is_none() && palette.is_none() && accent.is_none() {
            return None;
        }
        let mut t = t.clone();
        t.style = style.unwrap_or(t.style);
        t.palette = palette.unwrap_or(t.palette);
        if let Some(accent) = accent {
            t = t.accent(accent);
        }
        Some(t.sound())
    }

    /// The theme around it with these changes.
    pub(crate) fn on(self, around: Arc<Theme>) -> Arc<Theme> {
        self.change(&around).map_or(around, Arc::new)
    }

    /// Draws a component that holds others, with the theme it has. When that differs from the one around it, the component becomes a
    /// section, so that what it holds finds its theme too.
    pub fn section<R>(self, ui: &mut Ui, draw: impl FnOnce(&mut Ui, &Arc<Theme>) -> R) -> R {
        let around = theme(ui);
        match self.change(&around) {
            None => draw(ui, &around),
            Some(t) => theme_scope(
                ui,
                |_| t,
                |ui| {
                    let t = theme(ui);
                    draw(ui, &t)
                },
            ),
        }
    }

    /// Draws a component that stands alone, with the theme it has. It is drawn right where it is, as a section would not move to the next
    /// line of a wrapped row.
    pub fn alone<R>(self, ui: &mut Ui, draw: impl FnOnce(&mut Ui, &Arc<Theme>) -> R) -> R {
        let around = theme(ui);
        let Some(t) = self.change(&around) else { return draw(ui, &around) };
        let (before, spacing) = (ui.style().clone(), ui.spacing().item_spacing);
        t.apply(ui.style_mut());
        // The distance to its neighbours is that of the place it stands in.
        ui.spacing_mut().item_spacing = spacing;
        let out = draw(ui, &Arc::new(t));
        ui.set_style(before);
        out
    }
}
