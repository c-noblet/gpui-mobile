# 09: Text input in Kotlin

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Typing works as before, with the decisions made in Rust.

**Blocked by:** 08

**Status:** ready-for-agent

- [x] Composition, commit, deletion, Enter, Done and session rules live in Rust and have host tests
- [x] Kotlin only answers the input connection
- [ ] Checked before and after with the Samsung keyboard and Gboard: suggestions, accents, a composing keyboard, Backspace on empty, selection, passwords, terminal, Shift+Enter, Done
- [ ] TalkBack and the accessibility tree still work

## Answer

The rules are in `src/android/ime.rs` and `keyboard.rs` (`editor_settings`), with host tests (`cargo test`, 99 passed). `ime_jni.rs` is the JNI layer, `GpuiInputActivity.kt` forwards each call and applies the answer.

The `Editable` the keyboard reads is unchanged: a composition buffer, emptied at each commit, never a copy of GPUI's text.

Not proven: no phone or emulator run, so the keyboard and TalkBack criteria stay open.
