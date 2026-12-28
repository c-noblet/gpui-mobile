# Modified copy of `accesskit_android` 0.7.5

Copy of the crate published on crates.io (AccessKit commit `c88605b96d04431f9c3c792464a0f2f253480e94`, `platforms/android`), kept by the shared fork `c-noblet/gpui-mobile`. Licence: MIT OR Apache-2.0, see `LICENSE-MIT` and `LICENSE-APACHE`. `adapter.rs`, `event.rs` and `node.rs` derive in part from Chromium or Flutter code under a BSD licence, see `LICENSE.chromium`.

## Changes

- `src/inject.rs`: `InMemoryDexClassLoader` gets the system class loader as its parent instead of `null`. With `null`, Android 8.0 cannot resolve `android.view.View$AccessibilityDelegate`, `InjectingAdapter::new` panics, and an app built with `panic = "abort"` dies at launch. AccessKit issue [#880](https://github.com/AccessKit/accesskit/issues/880).
- `LICENSE-MIT`, `LICENSE-APACHE` and `LICENSE.chromium` added from the AccessKit repository at the same commit, since the published crate has none.
- This file added. `Cargo.lock` left out.

`cargo publish` of `gpui-mobile` would replace the path dependency with the unpatched crate from crates.io, so a published `gpui-mobile` would not carry the fix. Apps take the fork as a git dependency and get it.

## When to remove this copy

Remove `vendor/accesskit_android` and depend on crates.io again once a released `accesskit_android` contains the fix for #880 and works with the `accesskit` version that our `gpui` depends on (0.24 with `gpui` 0.3.0). Then check the launch on an Android 8.0 phone.
