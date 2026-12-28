# viewr

Ready-made components for [egui](https://github.com/emilk/egui), in several styles that can be mixed in one app.

```rust
// Once, at start: the theme of the whole app.
viewr::install(ctx, Theme::new(Style::SOFT, Palette::TEAL_DARK));

// In every frame: components find the theme by themselves.
Card::new("Project").show(ui, |ui| {
    TextInput::new(&mut name).hint("Name").show(ui);
    if Button::new("Save").primary().show(ui).clicked() { /* … */ }
});
```

## Themes

A theme is a style, a palette, a density, fonts and sizes. Every style works with every palette, comfortable or compact.

- **Styles:** Soft, Plain, Technical, Outline and Raised, or your own made from one of them.
- **Palettes:** Mono, Teal, Field and Brick, each dark and light, or your own from three colours.
- **Fonts:** IBM Plex, Inter with JetBrains Mono, egui's, or your own.
- **Sizes:** how wide a dialog or a sidebar is, how high a list gets, and so on, each with a default you can change.

A theme applies to the app, to a section, or to one component, and the nearest one wins:

```rust
theme_scope(ui, |t| t.style(Style::TECHNICAL), |ui| { /* a section */ });
Button::new("Publish").accent(green).show(ui);
```

Whatever a section or component does not name keeps following the app, so your users can still change it.

## Components

`Button` `TextInput` `Dropdown` `Checkbox` `Radio` `Switch` `Slider` `Tabs` `Table` `Menu` `MenuBar` `Card` `Grid` `Progress` `Dialog`, the parts of a window with `Page` `Sidebar` `StatusBar`, a `TitleBar` of your own in place of the system's, short notices with `notify`, and a tooltip on any of them

egui's own widgets take the theme's colours, corners, spacing and fonts.

## Try it

    cargo run --example gallery

viewr needs only egui, so it works in any program on egui 0.38. It builds with Rust 1.96 or newer. The `fonts` feature, on by default, bundles the typefaces (1.7 MB).

## Licences

viewr is under the [MIT](LICENSE-MIT) or the [Apache 2.0](LICENSE-APACHE) licence, whichever you prefer. The bundled fonts are under the SIL Open Font License; the licence files are in `assets/fonts`.
