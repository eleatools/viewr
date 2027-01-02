# Changelog

What changes for apps that use viewr, the newest version first. Versions follow [Semantic Versioning](https://semver.org): before 1.0, a new second number (0.1 to 0.2) can need changes in your app, and a new third number does not.

## 0.2.8 (2027-01-02)

Apps made for 0.2.7 need no changes.

- **Colours for data:** `DataColors` gives colours that suit the theme, to tell categories or the lines of a chart apart, or to show amounts.
- **Components of your own:** `Overrides` gives one a style, a palette and an accent of its own, as viewr's have them, and `Theme::small_font` is the font of small text.
- **Contrast:** `contrast` tells how well two colours can be told apart, such as a text and the colour of the cell behind it.

## 0.2.7 (2027-01-01)

Apps made for 0.2.6 need no changes.

- **Scrolling:** a press on the scroll bar of a `Table`, `Dropdown`, `Dialog` or `popover` just as its contents disappear no longer stops the app.

## 0.2.6 (2027-01-01)

Apps made for 0.2.5 need no changes.

- **Status:** `StatusDot` is a small light in the colour of a status, with or without a text, that can glow or pulse.
- **Picking several:** `List::many` and `Dropdown::many` let the user pick any number of options, each with a tick.
- **Suggestions:** `TextInput::suggestions` opens a list of texts to choose from under a field that takes any other text too.
- **Dialogs:** Enter accepts a dialog also when it closes a list in it without choosing from it.

## 0.2.5 (2027-01-01)

Apps made for 0.2.4 need no changes.

- **Tables:** `TableRow::name` names a row for screen readers when its first cell is not a text.
- **Searching:** the palette of `Actions`, a `Dropdown` that can be searched and the `FilePicker` mark what was typed in what they found, and `List::highlight` marks parts of the text of a row.

## 0.2.4 (2026-12-31)

Apps made for 0.2.3 need no changes.

- **Text:** `Highlight` marks parts of a text, such as what a search found.
- **Text from outside:** on one line, a dot shows each character that would not be seen or would turn the text around, so that no file or message passes for another. `visible_text` does the same for text that you draw yourself. Very long text no longer slows a frame down.
- **Tables:** with `key`, an open menu and a field in a cell stay with their item when rows come, go or are sorted.
- **Components of your own:** `Theme::row` draws what is behind a row, `Theme::ring` is the line around what has the keyboard, `Theme::scaled` makes a length grow with the text, and `Status::symbol` draws the symbol of a status.

## 0.2.3 (2026-12-31)

Apps made for 0.2.2 need no changes.

- **Actions:** `Actions` declares what a window can do once: keys do it, menus show it with its keys and tick, and a palette lets the user find it by typing. Its width is the size `palette_width`.
- **Themes:** `follow_system` takes a light and a dark theme, and changes between them along with the system, on Windows, macOS and the web.
- **Tabs:** `close` puts a cross on them, `mark` a dot on some, such as files that are not saved, and `scroll` keeps them on one line.
- **Order:** with `reorder`, the rows of a `List` and `Tabs` can be dragged to another place, or moved with Alt and the arrow keys. A `Moved` tells your app what to change.

## 0.2.2 (2026-12-30)

Apps made for 0.2.1 need no changes.

- **Tables:** `reveal` scrolls to a row, such as one that was found, and the `id` in the response lets your app add keys of its own.
- **Components of your own:** `Theme::surface` draws a body with the corners of the style, and `Status::color` gives the colour of a status.

## 0.2.1 (2026-12-30)

Apps made for 0.2.0 need no changes.

- **Buttons:** `CopyButton` puts text on the clipboard, and shows that it did.
- **Notices:** a bar inside a part of the window no longer moves them.
- **Site:** [every component to try in a browser](https://eleatools.github.io/viewr/), with its options and the code to copy.

## 0.2.0 (2026-12-29)

Apps made for 0.1 need no changes.

- **Forms:** `FormField` puts a name, help and errors around a component, and `NumberInput` is a field for numbers. `TextInput` can have several lines, a unit, and buttons that empty it or show a password. `Checkbox` can be half ticked.
- **Waiting:** `Spinner`, and `Progress` as a ring or without a known end. A `Button` can be busy.
- **Messages:** `Banner` stays in the page, `Badge` marks a word or a number, and `EmptyState` says what to do where there is nothing yet. A `Notice` can have an action, such as Undo.
- **Choosing:** `List`, and `RangeSlider` with two handles. A `Dropdown` can be searched, and a `Table` can have several rows selected.
- **Buttons:** an `Icon` beside the text or in place of it, and buttons that stay pressed.
- **Structure:** `Collapsible`, `Split` with an edge that can be dragged, `popover`, and a pattern of lines or dots behind a `Page`.
- **Screen readers:** they are told which row of a `List` or `Table` the keyboard is on, of how many, and what is wrong in a field, numbers are said without needless digits, and a `Slider` can have a `name`.
- **Themes:** the sizes `ring`, `popover_width` and `pattern`, and `pattern_strength` in a style.

## 0.1.0 (2026-12-29)

The first version, for egui 0.38 and Rust 1.96 or newer.

- **Components:** buttons, text fields, dropdowns, check boxes, radio buttons, switches, sliders, tabs, tables, menus, cards, grids, progress bars, dialogs, notices and tooltips.
- **Parts of a window:** a menu bar, a status bar, sidebars, a page, and a title bar to use in place of the system's.
- **Themes:** five styles, eight palettes, two densities and adjustable sizes, for the app, a section or one component. A style of your own starts from a built-in one, and a palette from three colours.
- **Fonts:** IBM Plex and Atkinson Hyperlegible with the `fonts` feature, which is on by default, or any font file.
- **File picker:** a dialog to choose files and folders, with the `file-picker` feature.
