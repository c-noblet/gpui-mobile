# 27: Readings, formulas and diagrams in Markdown

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** A lesson shows Japanese readings above the characters, mathematical formulas, and Mermaid diagrams, instead of their source.

**Blocked by:** 15

**Blocks:** 20

**Status:** ready-for-agent

- [ ] Readings: `{{base|reading}}` draws the reading above, wraps between groups, and is selected and spoken once. Available as an element of its own, for jp-audio
- [ ] Formulas: inline and block, light and dark, readable at 200 %, with a spoken text. What the engine cannot draw shows its source
- [ ] Mermaid: the engine is chosen after a trial, in Rust, with no web view and no JavaScript. The kinds of diagram it draws are listed, the others show as code
- [ ] The size each one adds to an APK is given. Formulas and Mermaid are cargo features, off by default
- [ ] Hostile input neither blocks nor crashes the app
- [ ] The owner sees pictures before each is called done
