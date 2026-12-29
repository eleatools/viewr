# Security

## Reporting a problem

Report it in private, with **Report a vulnerability** on the [Security page](https://github.com/eleatools/viewr/security) of the repository, rather than in a public issue. Fixes are made to the latest version.

## What viewr does and does not do

- It has no `unsafe` code of its own, opens no connection and starts no program. egui is its only direct dependency.
- It does not touch files, except with the `file-picker` feature, which is off by default. The picker lists folders and can add one when the user asks. It never opens, changes or deletes the files it lists.
- `TextInput::password` hides the text on the screen and from copying. Your app holds the text, and egui keeps what was typed in memory to undo it.

## What is up to your app

- **Fonts:** load only those you trust. A damaged one can stop the program.
- **Saving:** the picker asks before a file is replaced, but one can appear between the answer and your write. Where that matters, open it with `File::create_new`.
- **Long text:** all of it is laid out to be drawn. Shorten what comes from outside, as megabytes in one label hold up the window.
