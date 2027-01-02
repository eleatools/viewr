# viewr

[![Version on crates.io](https://img.shields.io/crates/v/viewr)](https://crates.io/crates/viewr) [![Documentation](https://img.shields.io/docsrs/viewr)](https://docs.rs/viewr)

viewr (pronounced "viewer") is a set of ready-made components for [egui](https://github.com/emilk/egui), the Rust GUI library: forms, tables, menus, dialogs and window parts, in five styles you can mix in one app.

**[Try every component in your browser](https://eleatools.github.io/viewr/)**: change its options and its theme, and copy the code.

| | |
|---|---|
| [![A project window with a form and a table, in the Soft style and the Teal dark palette](assets/screenshots/soft.png)](assets/screenshots/soft.png) | [![The same window in the Plain style and the Mono light palette](assets/screenshots/plain.png)](assets/screenshots/plain.png) |
| [![The same window in the Outline style and the Brick light palette](assets/screenshots/outline.png)](assets/screenshots/outline.png) | [![The same window in the Technical style and the Field dark palette](assets/screenshots/technical.png)](assets/screenshots/technical.png) |

```rust
// Once, at start: the theme of the whole app.
viewr::install(ctx, Theme::new(Style::SOFT, Palette::TEAL_DARK));

// In every frame: components find the theme by themselves.
Card::new("Project").show(ui, |ui| {
    TextInput::new(&mut name).hint("Name").show(ui);
    if Button::new("Save").primary().show(ui).clicked() { /* … */ }
});
```

## Getting started

An app with a window needs viewr and [eframe](https://crates.io/crates/eframe), which opens the window:

```toml
[dependencies]
eframe = "0.38"
viewr = "0.2"
```

[`examples/hello.rs`](examples/hello.rs) is a whole app in some thirty lines, to start from.

Three things hold everywhere:

- `install` sets the theme, once at start and again whenever the user picks another.
- Components are drawn in every frame with `show`, and tell what happened: `.clicked()`, `.changed()`, or an answer from a `Dialog`. Your values stay in your own variables.
- The bars and sidebars come first, then the `Page` in what is left, then `show_notices`.

The window itself is eframe's, and so is the smallest size the user can give it: `with_min_inner_size`, as in [`examples/settings.rs`](examples/settings.rs).

## Themes

A theme is a style, a palette, a density, fonts and sizes. Every style works with every palette, comfortable or compact.

- **Styles:** Soft, Plain, Technical, Outline and Raised, or your own made from one of them.
- **Palettes:** Mono, Teal, Field and Brick, each dark and light, or your own from three colours.
- **Fonts:** IBM Plex, Atkinson Hyperlegible for readers with low vision, egui's, or any font file with `Fonts::load`.
- **Sizes:** how wide a dialog or a sidebar is, how high a list gets, and so on, each with a default you can change.

A theme applies to the app, to a section, or to one component, and the nearest one wins:

```rust
theme_scope(ui, |t| t.style(Style::TECHNICAL), |ui| { /* a section */ });
Button::new("Publish").accent(green).show(ui);
```

Whatever a section or component does not name keeps following the app, so your users can still change it.

With `follow_system`, the app has a light and a dark theme and changes between them along with the system, on Windows, macOS and the web.

## Components

[![Forms, progress, messages, lists, tables and sections, in the Soft style and the Mono light palette](assets/screenshots/components.png)](assets/screenshots/components.png)

- **Forms:** `TextInput` `NumberInput` `Dropdown` `Checkbox` `Radio` `Switch` `Slider` `RangeSlider`, each with a name, help and errors around it in a `FormField`; a `Dropdown` can be searched and can hold several choices, and a `TextInput` can suggest what to type
- **Actions:** `Button`, also with an icon, pressed or busy, `CopyButton` `Menu` `MenuBar`, and `Menu::context` for a menu on the secondary button; `Actions` declares what the window can do once, for its shortcuts, its menus and a palette to search
- **Choosing and showing:** `List` `Tabs` `Table` `Card` `Grid` `Badge` `EmptyState`, and `Highlight` for text with parts marked, such as what a search found; a `List` can hold several choices, and the user can drag the rows of a `List` and `Tabs` into another order, and close tabs
- **Waiting and messages:** `Progress` as a bar or a ring, `Spinner` `Banner` `Dialog`, a `StatusDot` that can glow or pulse, and short notices with `notify`, or with `Notice` for one that can be undone
- **Structure:** `Collapsible` `Split`, a `popover`, and a `tooltip` on anything
- **The window:** `Page` `Sidebar` `StatusBar`, and a `TitleBar` of your own in place of the system's
- **Files:** a `FilePicker`

Components of your own can look like the rest: the theme draws bodies, rows and the line around what has the keyboard, `Overrides` lets whoever uses one change its style, palette and accent, `DataColors` gives colours for categories and amounts that suit the theme, `contrast` tells whether a text is readable on a colour, and `visible_text` keeps text from outside from hiding anything.

viewr brings no icons: an `Icon` is a character, an image or a drawing of yours.

egui's own widgets take the theme's colours, corners, spacing and fonts.

## Examples

    cargo run --example gallery

| Example | What it shows |
|---|---|
| [`hello`](examples/hello.rs) | the smallest app |
| [`project`](examples/project.rs) | the window in the pictures above, in four looks |
| [`settings`](examples/settings.rs) | a form in pages, errors, and a question before changes are lost |
| [`files`](examples/files.rs) | a table to sort and select in, menus, and a status bar |
| [`themes`](examples/themes.rs) | a palette, a style and sizes of your own, for the app, a section or one component |
| [`picker`](examples/picker.rs) | choosing files, a folder and where to save; add `--features file-picker` |
| [`system_picker`](examples/system_picker.rs) | the file dialog of the system in place of viewr's, with the crate `rfd` |
| [`gallery`](examples/gallery.rs) | every component in every style |

## Where it runs

viewr needs only egui 0.38 and draws only through it, so it goes where egui goes: Windows, macOS, Linux, the web, and game engines whose egui integration uses that version. Two parts are for the desktop: the `TitleBar`, which stands in for that of a system window, and the `FilePicker`, which needs the files of a computer.

It builds with Rust 1.96 or newer.

## Features

The `fonts` feature, on by default, bundles the typefaces (0.8 MB). The `file-picker` feature, off by default, adds the `FilePicker`: it gives your app the paths that were chosen, and leaves reading and writing to it. The user can add a folder in it, which an app can switch off.

## Licences

viewr is under the [MIT](LICENSE-MIT) or the [Apache 2.0](LICENSE-APACHE) licence, whichever you prefer. The bundled fonts are under the SIL Open Font License; the licence files are in `assets/fonts`.
