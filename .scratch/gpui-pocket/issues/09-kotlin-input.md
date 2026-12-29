# 09: Text input in Kotlin

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Typing works as before, with the decisions made in Rust.

**Blocked by:** 08

**Status:** ready-for-agent

- [ ] Composition, commit, deletion, Enter, Done and session rules live in Rust and have host tests
- [ ] Kotlin only answers the input connection
- [ ] Checked before and after with the Samsung keyboard and Gboard: suggestions, accents, a composing keyboard, Backspace on empty, selection, passwords, terminal, Shift+Enter, Done
- [ ] TalkBack and the accessibility tree still work
