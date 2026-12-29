# gpui-pocket, an independent project

**Status:** ready-for-agent

Decisions: ADR 0003, 0004 and 0005. Vocabulary: `GLOSSARY.md`.

## Problem Statement

My fork of gpui-mobile already lives its own life, but it carries the name, the badge, the licence choice and the structure of another project. It mixes the layer my apps need with 19,000 lines of components, it holds 5,250 lines of Java I do not want to maintain, and every Package is on by default although almost none was ever tried.

## Solution

Two projects of my own: Pocket for the system layer, Pocket UI for the components. No Java, little Kotlin, honest labels on what was tried. Both are stabilised first. My apps then move to them, rewritten if needed, and confirm the API before 0.1.

## User Stories

1. As the owner, I want my own name on the project, so that nobody confuses it with the Origin Project.
2. As the owner, I want the history and the authors kept, so that credit stays visible.
3. As the owner, I want the system layer apart from the components, so that an app takes only what it needs.
4. As the owner, I want no Java and as little Kotlin as possible, so that I maintain Rust.
5. As the owner, I want my apps to keep building during the work, so that they can go on.
6. As the owner, I want one migration per app, so that phone checks happen once.
7. As the owner, I want to add a blocking fix for an app during the work.
8. As a developer of an app, I want to turn on only the Packages I use.
9. As a developer of an app, I want to know which Packages and Components were proven on a phone.
10. As a developer of jp-audio, I want Material Components usable by touch and by TalkBack.
11. As a Cap user, I want lessons rendered from Markdown without waiting for another library.
12. As a visitor, I want the README to say who the project serves, what is tested and what is not promised.
13. As a visitor, I want to report a security problem in private.
14. As a user of any app, I want text input, Back and accessibility to work as before the conversion.
15. As the owner, I want a reminder of what to read in the Origin Project each month.

## Implementation Decisions

- **Names.** Repositories `gpui-pocket` and `gpui-pocket-ui`, crates of the same names, Android package `io.github.c_noblet.gpui_pocket`. Nothing on crates.io: both crates are marked unpublishable, and the publish workflow goes.
- **GitHub.** The repository is renamed, then leaves the fork network. The owner confirms each of the two steps at that moment. Issues and pull requests are closed to others until 0.1, private vulnerability reports are open.
- **Pocket UI.** Its repository is extracted with the history of its files. It depends on Pocket through the Main Line, as an app does. The element that shows a native Android or iOS view stays in Pocket.
- **Catalogue.** Every Component an app could plausibly need, those missing today included (ticket 24). Duplicates go: hero card and surface become Card.
- **Text field.** Cap's field is brought into Pocket UI under Apache-2.0, by its author. The three existing ones go.
- **Icons.** A Component takes an SVG and a spoken label. Pocket UI ships only the few it draws itself, from Material Symbols (Apache-2.0). No emoji.
- **Markdown.** A Component of Pocket UI: headings, lists, emphasis, code, links and tables, selectable text. Links go through the system with the existing list of allowed schemes. No gpui-kit.
- **Examples.** Pocket's shows one plain screen per system feature and per Package. Pocket UI's is the gallery.
- **Packages.** Off by default. A table in the README gives the label of each, with the Android version and the date.
- **Kotlin.** Each JVM class is justified by an Android requirement. Logic moves to Rust. The app compiles the Kotlin files from the checkout cargo uses, as it does with Java today.
- **Class names.** They change with the rename, before the conversion.
- **Licence.** Apache-2.0 alone. The GPL and AGPL texts go. A NOTICE file credits the Origin Project and its contributors. The Chromium licence stays with the vendored code.
- **Order of the apps.** Caddie migrates first, once both projects are finished. What it teaches is fixed in the projects before the next app.
- **Priority.** Pocket and Pocket UI come before the apps. The API is not held back to spare an app a change.
- **Apps during the work.** They stay on the last commit before the rename. A blocking fix goes on a temporary branch from that commit and is also made on the Main Line. The branch is deleted after the last migration.
- **gpui.** It stays at 0.3.0 for the whole effort.

## Testing Decisions

- A good test checks what the app or its user sees.
- Each conversion is compared before and after on a phone with the same steps, written first.
- Text input is checked on both keyboards at hand: Samsung on Android 8, Gboard on Android 11.
- A Package that needs an account, a paid service or private data stays Unverified.
- Host tests cover the logic moved to Rust.
- The `android` module's unit tests run on a phone or an emulator.
- iOS is compiled in CI, no more.

## Out of Scope

- crates.io, an announcement.
- A new `gpui` version.
- Making Glass Ready: it stays Draft. All of Material, shared and Markdown become Ready.
- Java inside the apps themselves.
- iOS features and iOS checks on a device.
- Trying gpui-kit in Cap: dropped in favour of Pocket UI.
