# 27: Readings, formulas and diagrams in Markdown

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** A lesson shows Japanese readings above the characters, mathematical formulas, and Mermaid diagrams, instead of their source.

**Blocked by:** 15

**Blocks:** 20

**Status:** resolved

- [x] Readings: `{{base|reading}}` draws the reading above, wraps between groups, and is selected and spoken once. Available as an element of its own, for jp-audio
- [x] Formulas: inline and block, light and dark, readable at 200 %, with a spoken text. What the engine cannot draw shows its source
- [x] Mermaid: the engine is chosen after a trial, in Rust, with no web view and no JavaScript. The kinds of diagram it draws are listed, the others show as code
- [x] The size each one adds to an APK is given. Formulas and Mermaid are cargo features, off by default
- [x] Hostile input neither blocks nor crashes the app
- [x] The owner sees pictures before each is called done

## Answer

Merged in gpui-pocket-ui on 29 December 2026, accepted by the owner on pictures. Formulas: RaTeX, +2.5 MB. Mermaid: merman, +11.9 MB and three MPL-2.0 crates, accepted as an option. A mindmap and the kinds not listed show as code. No full screen on tap. Not seen on a phone yet: this is part of the gallery check of ticket 15.
