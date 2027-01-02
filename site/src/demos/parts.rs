//! Which components there are, and where they are found.

use super::{Demo, actions, button, data_colors, desktop, dropdown, forms, look, messages, palette, showing, structure, table, text_input};

/// A component, or a few that belong together.
pub struct Part {
    pub name: &'static str,
    pub group: &'static str,
    pub about: &'static str,
    /// The pages of the documentation it has.
    pub reference: &'static [&'static str],
    /// Draws it with the options it starts with.
    pub demo: fn() -> Box<dyn Demo>,
    /// Draws it with every kind of option.
    #[cfg(test)]
    pub all: fn() -> Vec<Box<dyn Demo>>,
}

pub const GROUPS: [&str; 5] = ["Forms", "Actions", "Choosing and showing", "Waiting and messages", "Structure"];

macro_rules! parts {
    ($($group:expr => { $($name:literal, $demo:ty, [$($reference:literal),*], $about:literal;)* })*) => {
        [$($(Part {
            name: $name,
            group: $group,
            about: $about,
            reference: &[$($reference),*],
            demo: || Box::new(<$demo>::default()),
            #[cfg(test)]
            all: || <$demo>::all().into_iter().map(|demo| Box::new(demo) as Box<dyn Demo>).collect(),
        }),*),*]
    };
}

pub const PARTS: [Part; 37] = parts! {
    GROUPS[0] => {
        "Checkbox", forms::CheckboxDemo, ["struct.Checkbox"], "A box to tick, for a choice that takes effect with others, such as when a form is sent.";
        "Dropdown", dropdown::DropdownDemo, ["struct.Dropdown"], "A field that opens a list to choose one or several from.";
        "Form field", forms::FormFieldDemo, ["struct.FormField"], "A name above any component, and help or what is wrong below it.";
        "Number input", forms::NumberInputDemo, ["struct.NumberInput"], "A field for a number, to type in, to drag, or to change with its buttons or the arrow keys.";
        "Radio", forms::RadioDemo, ["struct.Radio"], "One of a few options that are all in sight.";
        "Range slider", forms::RangeSliderDemo, ["struct.RangeSlider"], "A range of values, with a handle at each end of it.";
        "Slider", forms::SliderDemo, ["struct.Slider"], "A value picked along a line.";
        "Switch", forms::SwitchDemo, ["struct.Switch"], "For a setting that takes effect at once.";
        "Text input", text_input::TextInputDemo, ["struct.TextInput"], "A field for text, on one line or several, with suggestions, or for a password.";
    }
    GROUPS[1] => {
        "Actions", palette::ActionsDemo, ["struct.Actions", "struct.Action"], "What a window can do, declared once for its keys, its menus and a palette to search.";
        "Button", button::ButtonDemo, ["struct.Button", "enum.ButtonKind"], "Starts an action, or stays pressed while something is on.";
        "Copy button", actions::CopyButtonDemo, ["struct.CopyButton"], "Puts text on the clipboard, and shows a tick for a moment once it did.";
        "Icon", actions::IconDemo, ["struct.Icon"], "A character, an image or a drawing of yours, beside the text of a component.";
        "Menu", actions::MenuDemo, ["struct.Menu", "struct.MenuItem", "struct.MenuBar"], "A list of actions behind a button, in a bar, or on the secondary button of the mouse.";
        "Popover", actions::PopoverDemo, ["fn.popover"], "Any components, beside the button that opens them.";
        "Tooltip", actions::TooltipDemo, ["fn.tooltip"], "Explains something while the pointer rests on it.";
    }
    GROUPS[2] => {
        "Badge", showing::BadgeDemo, ["struct.Badge"], "A word or a number that stands out.";
        "Card", showing::CardDemo, ["struct.Card"], "A box with an optional title. Its theme also applies to what is inside.";
        "Data colours", data_colors::DataColorsDemo, ["struct.DataColors", "fn.contrast"], "Colours that suit the theme, to tell categories or the lines of a chart apart, or to show amounts.";
        "Empty state", showing::EmptyStateDemo, ["struct.EmptyState"], "Says that there is nothing yet, and what to do about it.";
        "Highlight", showing::HighlightDemo, ["struct.Highlight"], "Text with parts of it marked, such as what a search found.";
        "List", showing::ListDemo, ["struct.List", "struct.Moved"], "Picks one of many, such as the pages of an app, or several. The rows can be put in another order.";
        "Table", table::TableDemo, ["struct.Table", "struct.TableRow", "struct.Column"], "Rows and columns under headings that stay in place, for any number of rows.";
        "Tabs", showing::TabsDemo, ["struct.Tabs", "struct.Moved"], "Switches between pages or views, or between files that the user opens, closes and puts in order.";
    }
    GROUPS[3] => {
        "Banner", messages::BannerDemo, ["struct.Banner"], "A message that stays in the page for as long as it holds.";
        "Dialog", messages::DialogDemo, ["struct.Dialog", "enum.Answer"], "A question or a message in front of the window, which waits until it is answered.";
        "Notice", messages::NoticeDemo, ["fn.notify", "struct.Notice", "struct.Notices"], "A message in the corner of the window for a few seconds.";
        "Progress", messages::ProgressDemo, ["struct.Progress"], "How far something is, as a bar or a ring.";
        "Spinner", messages::SpinnerDemo, ["struct.Spinner"], "Shows that something is being done.";
        "Status dot", messages::StatusDotDemo, ["struct.StatusDot", "enum.Status"], "A small light that shows the state something is in, with or without a text.";
    }
    GROUPS[4] => {
        "Collapsible", structure::CollapsibleDemo, ["struct.Collapsible"], "A section that folds away under its title.";
        "File picker", desktop::FilePickerDemo, ["struct.FilePicker"], "A dialog to choose files and folders with, in the theme of the app.";
        "Grid", structure::GridDemo, ["struct.Grid"], "Cells of the same width, in as many columns as fit.";
        "Section", look::SectionDemo, ["fn.theme_scope"], "A part of the app with a theme of its own. What it does not name keeps following the app.";
        "Split", structure::SplitDemo, ["struct.Split"], "Two parts with an edge between them that can be dragged.";
        "Title bar", desktop::TitleBarDemo, ["struct.TitleBar", "enum.WindowButton"], "A title bar in the theme of the app, in place of the system's.";
        "Window", structure::WindowDemo, ["struct.Page", "struct.Sidebar", "struct.StatusBar", "struct.MenuBar"], "The bars and sidebars along the edges of a window, and the page between them.";
    }
};
