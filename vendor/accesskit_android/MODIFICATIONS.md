# Modified copy of `accesskit_android` 0.7.5

Copy of the crate published on crates.io (AccessKit commit `c88605b96d04431f9c3c792464a0f2f253480e94`, `platforms/android`), kept by `c-noblet/gpui-pocket`. Licence: MIT OR Apache-2.0, see `LICENSE-MIT` and `LICENSE-APACHE`. `adapter.rs`, `event.rs` and `node.rs` derive in part from Chromium or Flutter code under a BSD licence, see `LICENSE.chromium`.

## Changes

- `src/inject.rs`: `InMemoryDexClassLoader` gets the system class loader as its parent instead of `null`. With `null`, Android 8.0 cannot resolve `android.view.View$AccessibilityDelegate`, `InjectingAdapter::new` panics, and an app built with `panic = "abort"` dies at launch. AccessKit issue [#880](https://github.com/AccessKit/accesskit/issues/880).
- `src/event.rs`: a failed `requestSendAccessibilityEvent` clears the Java exception and drops the event. Android throws `IllegalStateException` (accessibility off) when the last client leaves between the check and the send, which `uiautomator dump` or switching TalkBack off can do, and the `unwrap` aborted the app.
- `src/event.rs`: the text change event computed `len - 1` of an empty text in `usize`, which panics in a debug build: typing into an empty field with TalkBack or `uiautomator` listening aborted the app. The indices are signed now, in `changed_counts`, with its tests.
- `src/inject.rs`: `update_if_active` and the drop run in a local reference frame. The thread that calls them never returns to Java, so each update left two references behind, until Android 8 aborted the app with `OutOfMemoryError: PushLocalFrame`.
- `src/node.rs`: a node's role description and headings reach Android, and `SpinButton`, `Group` and a header that can be pressed get a class. They were plain views without a role.
- `src/custom.rs` (new), `src/node.rs`, `src/adapter.rs`: a node that supports `Action::ShowContextMenu` is long clickable, and each entry of `custom_actions()` is an `AccessibilityAction` that sends `Action::CustomAction` back. Ids `0..=MAX_CUSTOM_ACTION_ID` map to `0x0A000000 | id`, clear of Android's own and of resource ids. The entry `LONG_CLICK_LABEL_ID` names the long press, for which AccessKit has no label.
- `LICENSE-MIT`, `LICENSE-APACHE` and `LICENSE.chromium` added from the AccessKit repository at the same commit, since the published crate has none.
- This file added. `Cargo.lock` left out.

`gpui-pocket` is not published (`publish = false`). `cargo publish` would replace the path dependency with the unpatched crate from crates.io. Apps take `gpui-pocket` as a git dependency and get the fix.

## When to remove this copy

Remove `vendor/accesskit_android` and depend on crates.io again once a released `accesskit_android` contains the fix for #880 and works with the `accesskit` version that our `gpui` depends on (0.24 with `gpui` 0.3.0). Then check the launch on an Android 8.0 phone.
