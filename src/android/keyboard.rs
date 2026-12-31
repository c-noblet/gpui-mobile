// Modified by the shared fork (c-noblet/gpui-mobile).
//! Android keyboard handling.
//!
//! This module provides keyboard input support for Android, mapping
//! Android NDK key codes and meta-state to GPUI `Keystroke` / `Modifiers`
//! types.  It mirrors the approach used by `gpui_linux::keyboard`.
//!
//! ## Key code sources
//!
//! Android key codes come from the NDK `AKeyEvent` API
//! (`<android/input.h>`).  The constants below match
//! `android.view.KeyEvent.KEYCODE_*`.
//!
//! ## Meta-state flags
//!
//! `AKeyEvent_getMetaState()` returns a bitmask of
//! `AMETA_*` flags defined in `<android/input.h>`.

use gpui::{DispatchEventResult, KeyDownEvent, Keystroke, Modifiers, PlatformInput};

// ── Android meta-state flags (from <android/input.h>) ────────────────────────

/// No meta keys pressed.
#[allow(dead_code, reason = "baseline")]
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_NONE: i32 = 0;
/// Shift key is pressed.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_SHIFT_ON: i32 = 0x01;
/// Alt key is pressed.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_ALT_ON: i32 = 0x02;
/// Ctrl key is pressed.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_CTRL_ON: i32 = 0x1000;
/// Meta (Windows/Command) key is pressed.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_META_ON: i32 = 0x10000;
/// Caps Lock is on.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_CAPS_LOCK_ON: i32 = 0x100000;
/// Function key is pressed.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub const AMETA_FUNCTION_ON: i32 = 0x08;

// ── Android key codes (from <android/keycodes.h>) ────────────────────────────
// Only the subset GPUI cares about is listed here.

#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_UNKNOWN: i32 = 0;
#[cfg_attr(
    not(target_os = "android"),
    expect(dead_code, unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SOFT_LEFT: i32 = 1;
#[cfg_attr(
    not(target_os = "android"),
    expect(dead_code, unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SOFT_RIGHT: i32 = 2;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_HOME: i32 = 3;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_BACK: i32 = 4;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_0: i32 = 7;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_1: i32 = 8;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_2: i32 = 9;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_3: i32 = 10;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_4: i32 = 11;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_5: i32 = 12;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_6: i32 = 13;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_7: i32 = 14;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_8: i32 = 15;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_9: i32 = 16;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_STAR: i32 = 17;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_POUND: i32 = 18;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_DPAD_UP: i32 = 19;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_DPAD_DOWN: i32 = 20;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_DPAD_LEFT: i32 = 21;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_DPAD_RIGHT: i32 = 22;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_DPAD_CENTER: i32 = 23;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_A: i32 = 29;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_B: i32 = 30;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_C: i32 = 31;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_D: i32 = 32;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_E: i32 = 33;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F: i32 = 34;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_G: i32 = 35;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_H: i32 = 36;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_I: i32 = 37;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_J: i32 = 38;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_K: i32 = 39;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_L: i32 = 40;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_M: i32 = 41;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_N: i32 = 42;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_O: i32 = 43;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_P: i32 = 44;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_Q: i32 = 45;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_R: i32 = 46;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_S: i32 = 47;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_T: i32 = 48;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_U: i32 = 49;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_V: i32 = 50;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_W: i32 = 51;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_X: i32 = 52;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_Y: i32 = 53;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_Z: i32 = 54;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_COMMA: i32 = 55;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_PERIOD: i32 = 56;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_ALT_LEFT: i32 = 57;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_ALT_RIGHT: i32 = 58;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SHIFT_LEFT: i32 = 59;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SHIFT_RIGHT: i32 = 60;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_TAB: i32 = 61;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SPACE: i32 = 62;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_ENTER: i32 = 66;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_DEL: i32 = 67; // Backspace
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_GRAVE: i32 = 68;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_MINUS: i32 = 69;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_EQUALS: i32 = 70;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_LEFT_BRACKET: i32 = 71;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_RIGHT_BRACKET: i32 = 72;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_BACKSLASH: i32 = 73;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SEMICOLON: i32 = 74;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_APOSTROPHE: i32 = 75;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SLASH: i32 = 76;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_AT: i32 = 77;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_ESCAPE: i32 = 111;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_FORWARD_DEL: i32 = 112; // Delete
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_CTRL_LEFT: i32 = 113;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_CTRL_RIGHT: i32 = 114;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_CAPS_LOCK: i32 = 115;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SCROLL_LOCK: i32 = 116;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_META_LEFT: i32 = 117;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_META_RIGHT: i32 = 118;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_FUNCTION: i32 = 119;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_SYSRQ: i32 = 120;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_BREAK: i32 = 121;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_MOVE_HOME: i32 = 122;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_MOVE_END: i32 = 123;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_INSERT: i32 = 124;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_PAGE_UP: i32 = 92;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_PAGE_DOWN: i32 = 93;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F1: i32 = 131;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F2: i32 = 132;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F3: i32 = 133;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F4: i32 = 134;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F5: i32 = 135;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F6: i32 = 136;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F7: i32 = 137;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F8: i32 = 138;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F9: i32 = 139;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F10: i32 = 140;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F11: i32 = 141;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_F12: i32 = 142;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUM_LOCK: i32 = 143;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_0: i32 = 144;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_1: i32 = 145;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_2: i32 = 146;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_3: i32 = 147;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_4: i32 = 148;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_5: i32 = 149;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_6: i32 = 150;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_7: i32 = 151;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_8: i32 = 152;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_9: i32 = 153;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_DIVIDE: i32 = 154;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_MULTIPLY: i32 = 155;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_SUBTRACT: i32 = 156;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_ADD: i32 = 157;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_DOT: i32 = 158;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_NUMPAD_ENTER: i32 = 160;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_VOLUME_UP: i32 = 24;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_VOLUME_DOWN: i32 = 25;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_VOLUME_MUTE: i32 = 164;
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
#[cfg_attr(target_os = "android", expect(missing_docs, reason = "baseline"))]
pub const AKEYCODE_MENU: i32 = 82;

// ── Android key actions ──────────────────────────────────────────────────────

/// `AKEY_EVENT_ACTION_DOWN`
#[cfg_attr(
    not(target_os = "android"),
    expect(dead_code, unreachable_pub, reason = "baseline")
)]
pub const AKEY_EVENT_ACTION_DOWN: i32 = 0;
/// `AKEY_EVENT_ACTION_UP`
#[cfg_attr(
    not(target_os = "android"),
    expect(dead_code, unreachable_pub, reason = "baseline")
)]
pub const AKEY_EVENT_ACTION_UP: i32 = 1;
/// `AKEY_EVENT_ACTION_MULTIPLE` — used for character repeat.
#[cfg_attr(
    not(target_os = "android"),
    expect(dead_code, unreachable_pub, reason = "baseline")
)]
pub const AKEY_EVENT_ACTION_MULTIPLE: i32 = 2;

// ── Conversion helpers ───────────────────────────────────────────────────────

/// Convert an Android `meta_state` bitmask to GPUI [`Modifiers`].
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub fn android_meta_to_modifiers(meta_state: i32) -> Modifiers {
    Modifiers {
        control: meta_state & AMETA_CTRL_ON != 0,
        alt: meta_state & AMETA_ALT_ON != 0,
        shift: meta_state & AMETA_SHIFT_ON != 0,
        platform: meta_state & AMETA_META_ON != 0,
        function: meta_state & AMETA_FUNCTION_ON != 0,
    }
}

/// Check whether Caps Lock is active from a meta-state bitmask.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub fn android_meta_caps_lock(meta_state: i32) -> bool {
    meta_state & AMETA_CAPS_LOCK_ON != 0
}

/// Convert an Android key code to a GPUI key name string.
///
/// Returns `None` for key codes that should be ignored (e.g. pure modifier
/// keys, volume buttons, etc.).
#[expect(clippy::too_many_lines, reason = "baseline")]
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub fn android_keycode_to_key(key_code: i32) -> Option<String> {
    let key = match key_code {
        // Letters
        AKEYCODE_A => "a",
        AKEYCODE_B => "b",
        AKEYCODE_C => "c",
        AKEYCODE_D => "d",
        AKEYCODE_E => "e",
        AKEYCODE_F => "f",
        AKEYCODE_G => "g",
        AKEYCODE_H => "h",
        AKEYCODE_I => "i",
        AKEYCODE_J => "j",
        AKEYCODE_K => "k",
        AKEYCODE_L => "l",
        AKEYCODE_M => "m",
        AKEYCODE_N => "n",
        AKEYCODE_O => "o",
        AKEYCODE_P => "p",
        AKEYCODE_Q => "q",
        AKEYCODE_R => "r",
        AKEYCODE_S => "s",
        AKEYCODE_T => "t",
        AKEYCODE_U => "u",
        AKEYCODE_V => "v",
        AKEYCODE_W => "w",
        AKEYCODE_X => "x",
        AKEYCODE_Y => "y",
        AKEYCODE_Z => "z",

        // Number row
        AKEYCODE_0 => "0",
        AKEYCODE_1 => "1",
        AKEYCODE_2 => "2",
        AKEYCODE_3 => "3",
        AKEYCODE_4 => "4",
        AKEYCODE_5 => "5",
        AKEYCODE_6 => "6",
        AKEYCODE_7 => "7",
        AKEYCODE_8 => "8",
        AKEYCODE_9 => "9",

        // Punctuation / symbols
        AKEYCODE_COMMA => ",",
        AKEYCODE_PERIOD => ".",
        AKEYCODE_SPACE => " ",
        AKEYCODE_GRAVE => "`",
        AKEYCODE_MINUS => "-",
        AKEYCODE_EQUALS => "=",
        AKEYCODE_LEFT_BRACKET => "[",
        AKEYCODE_RIGHT_BRACKET => "]",
        AKEYCODE_BACKSLASH => "\\",
        AKEYCODE_SEMICOLON => ";",
        AKEYCODE_APOSTROPHE => "'",
        AKEYCODE_SLASH => "/",
        AKEYCODE_AT => "@",
        AKEYCODE_STAR => "*",
        AKEYCODE_POUND => "#",

        // Navigation
        AKEYCODE_ENTER => "enter",
        AKEYCODE_ESCAPE => "escape",
        AKEYCODE_DEL => "backspace",
        AKEYCODE_FORWARD_DEL => "delete",
        AKEYCODE_TAB => "tab",
        AKEYCODE_DPAD_UP => "up",
        AKEYCODE_DPAD_DOWN => "down",
        AKEYCODE_DPAD_LEFT => "left",
        AKEYCODE_DPAD_RIGHT => "right",
        AKEYCODE_DPAD_CENTER => "enter",
        AKEYCODE_MOVE_HOME => "home",
        AKEYCODE_MOVE_END => "end",
        AKEYCODE_INSERT => "insert",
        AKEYCODE_PAGE_UP => "pageup",
        AKEYCODE_PAGE_DOWN => "pagedown",

        // Function keys
        AKEYCODE_F1 => "f1",
        AKEYCODE_F2 => "f2",
        AKEYCODE_F3 => "f3",
        AKEYCODE_F4 => "f4",
        AKEYCODE_F5 => "f5",
        AKEYCODE_F6 => "f6",
        AKEYCODE_F7 => "f7",
        AKEYCODE_F8 => "f8",
        AKEYCODE_F9 => "f9",
        AKEYCODE_F10 => "f10",
        AKEYCODE_F11 => "f11",
        AKEYCODE_F12 => "f12",

        // Numpad
        AKEYCODE_NUMPAD_0 => "0",
        AKEYCODE_NUMPAD_1 => "1",
        AKEYCODE_NUMPAD_2 => "2",
        AKEYCODE_NUMPAD_3 => "3",
        AKEYCODE_NUMPAD_4 => "4",
        AKEYCODE_NUMPAD_5 => "5",
        AKEYCODE_NUMPAD_6 => "6",
        AKEYCODE_NUMPAD_7 => "7",
        AKEYCODE_NUMPAD_8 => "8",
        AKEYCODE_NUMPAD_9 => "9",
        AKEYCODE_NUMPAD_DIVIDE => "/",
        AKEYCODE_NUMPAD_MULTIPLY => "*",
        AKEYCODE_NUMPAD_SUBTRACT => "-",
        AKEYCODE_NUMPAD_ADD => "+",
        AKEYCODE_NUMPAD_DOT => ".",
        AKEYCODE_NUMPAD_ENTER => "enter",

        // Menu key (context menu on some keyboards)
        AKEYCODE_MENU => "menu",
        AKEYCODE_BACK => "back", // never "escape": apps act on Escape

        // Ignore pure modifier keys, volume, etc.
        AKEYCODE_SHIFT_LEFT | AKEYCODE_SHIFT_RIGHT | AKEYCODE_CTRL_LEFT | AKEYCODE_CTRL_RIGHT
        | AKEYCODE_ALT_LEFT | AKEYCODE_ALT_RIGHT | AKEYCODE_META_LEFT | AKEYCODE_META_RIGHT
        | AKEYCODE_FUNCTION | AKEYCODE_CAPS_LOCK | AKEYCODE_NUM_LOCK | AKEYCODE_SCROLL_LOCK
        | AKEYCODE_VOLUME_UP | AKEYCODE_VOLUME_DOWN | AKEYCODE_VOLUME_MUTE | AKEYCODE_HOME
        | AKEYCODE_SYSRQ | AKEYCODE_BREAK => return None,

        // Unknown / unmapped
        _ => return None,
    };

    Some(key.to_string())
}

/// Whether the key is Android's to answer: the list of `KeyEvent.isSystemKey`
/// (volume, media, camera and the like). Back and Menu are on it too, but reach the app.
pub(super) fn is_left_to_android(key_code: i32) -> bool {
    matches!(
        key_code,
        // Soft right, Home, Call, End call
        2 | 3 | 5 | 6
        // Volume up, down and mute, microphone mute, Power
        | AKEYCODE_VOLUME_UP | AKEYCODE_VOLUME_DOWN | AKEYCODE_VOLUME_MUTE | 91 | 26
        // Camera, focus, headset hook, search
        | 27 | 80 | 79 | 84
        // Media: play/pause, stop, next, previous, rewind, fast forward, play, pause,
        // record, audio track
        | 85..=90 | 126 | 127 | 130 | 222
        // Brightness, system navigation, recent apps, keyboard backlight
        | 220 | 221 | 280..=283 | 312 | 305..=307
    )
}

/// Build a GPUI [`Keystroke`] from an Android key event.
///
/// Returns `None` if the key code should be ignored (modifier-only keys, etc.).
///
/// `unicode_char` — the Unicode character produced by the key event
/// (from `AKeyEvent_getUnicodeChar()` or similar JNI call). Pass `0` if none.
#[expect(clippy::unwrap_used, reason = "baseline")]
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub fn android_key_to_keystroke(
    key_code: i32,
    meta_state: i32,
    unicode_char: u32,
) -> Option<Keystroke> {
    let key = android_keycode_to_key(key_code)?;
    let modifiers = android_meta_to_modifiers(meta_state);

    // Determine the character representation.
    let key_char = if unicode_char != 0 {
        char::from_u32(unicode_char).map(|c| c.to_string())
    } else if key.len() == 1 {
        // For single-char keys, derive the char from the key name,
        // applying shift for letters.
        let ch = key.chars().next().unwrap();
        if modifiers.shift && ch.is_ascii_alphabetic() {
            Some(ch.to_ascii_uppercase().to_string())
        } else {
            Some(key.clone())
        }
    } else {
        None
    };

    Some(Keystroke {
        modifiers,
        key,
        key_char,
    })
}

/// Create a [`Keystroke`] for a software-keyboard text insertion.
///
/// Software keyboards on Android deliver text as strings rather than
/// individual key events.  This helper creates a keystroke for a single
/// character.
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub fn character_to_keystroke(c: char) -> Keystroke {
    Keystroke {
        modifiers: Modifiers::default(),
        key: c.to_lowercase().to_string(),
        key_char: Some(c.to_string()),
    }
}

/// How many Backspace key presses a soft-keyboard deletion stands for when the
/// input handler holds no text to delete from, as in a terminal. Zero when it has text.
pub(crate) fn backspaces_without_text(text: Option<&str>, before: usize) -> usize {
    // The count comes from the input method; bound it.
    const MAX: usize = 1024;
    match text {
        Some(text) if !text.is_empty() => 0,
        _ => before.min(MAX),
    }
}

/// Create a backspace [`Keystroke`].
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub fn backspace_keystroke() -> Keystroke {
    Keystroke {
        modifiers: Modifiers::default(),
        key: "backspace".to_string(),
        key_char: None,
    }
}

fn key_press(key: &str) -> PlatformInput {
    PlatformInput::KeyDown(KeyDownEvent {
        keystroke: Keystroke {
            key: key.into(),
            key_char: None,
            modifiers: Modifiers::default(),
        },
        is_held: false,
        prefer_character_input: false,
    })
}

/// The soft keyboard's Enter, as a key press first. True when nothing handled it: the
/// caller then types the line break.
pub(super) fn press_enter(input: &mut dyn FnMut(PlatformInput) -> DispatchEventResult) -> bool {
    input(key_press("enter")).propagate
}

/// The keyboard's Done action: Enter for an input that submits on it, Escape for
/// one that does not.
pub(super) fn press_done(input: &mut dyn FnMut(PlatformInput) -> DispatchEventResult) {
    if press_enter(input) {
        input(key_press("escape"));
    }
}

/// Android offers deletion in either UTF-16 units or Unicode code points.
/// Round UTF-16 endpoints outwards so a surrogate pair is never split.
#[expect(
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    reason = "baseline"
)]
pub(super) fn deletion_range(
    text: &str,
    selection: std::ops::Range<usize>,
    before: usize,
    after: usize,
    code_points: bool,
) -> std::ops::Range<usize> {
    let mut boundaries = vec![0];
    for ch in text.chars() {
        boundaries.push(boundaries.last().unwrap() + ch.len_utf16());
    }
    let length = *boundaries.last().unwrap();
    // Delete pressed once on a selection removes the selection alone. The proxy
    // holds no committed text, so the keyboard cannot do this itself.
    if before == 1 && after == 0 && !selection.is_empty() {
        return selection;
    }
    if code_points {
        let start_index = boundaries.partition_point(|offset| *offset < selection.start);
        let end_index = boundaries.partition_point(|offset| *offset < selection.end);
        boundaries[start_index.saturating_sub(before)]
            ..boundaries[end_index.saturating_add(after).min(boundaries.len() - 1)]
    } else {
        let start = selection.start.saturating_sub(before);
        let end = selection.end.saturating_add(after).min(length);
        let start_index = boundaries
            .partition_point(|offset| *offset <= start)
            .saturating_sub(1);
        let end_index = boundaries.partition_point(|offset| *offset < end);
        boundaries[start_index]..boundaries[end_index]
    }
}

/// What the focused field asks of the soft keyboard.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct KeyboardTraits {
    pub(super) keyboard_type: crate::KeyboardType,
    pub(super) secure: bool,
    pub(super) action: gpui::TextInputAction,
    pub(super) capitalize: gpui::Autocapitalize,
}

/// What `GpuiInputActivity.gpuiShowKeyboard` puts on its editor.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct EditorSettings {
    /// `android.text.InputType`.
    pub(super) input_type: i32,
    /// `android.view.inputmethod.EditorInfo.imeOptions`.
    pub(super) ime_options: i32,
    /// No password manager may offer to save what is typed: the field holds a
    /// password, or is a terminal, which asks for a password variation.
    pub(super) no_autofill: bool,
}

// `android.text.InputType`.
const CLASS_TEXT: i32 = 0x1;
const CLASS_NUMBER: i32 = 0x2;
const CLASS_PHONE: i32 = 0x3;
const CLASS_MASK: i32 = 0xf;
const URI: i32 = 0x10;
const EMAIL_ADDRESS: i32 = 0x20;
const TEXT_PASSWORD: i32 = 0x80;
const VISIBLE_PASSWORD: i32 = 0x90;
const NUMBER_PASSWORD: i32 = 0x10;
const CAP_CHARACTERS: i32 = 0x1000;
const CAP_WORDS: i32 = 0x2000;
const CAP_SENTENCES: i32 = 0x4000;
const MULTI_LINE: i32 = 0x2_0000;
const NO_SUGGESTIONS: i32 = 0x8_0000;
const DECIMAL: i32 = 0x2000; // of a number; CAP_WORDS of a text

// `android.view.inputmethod.EditorInfo.IME_FLAG_*`.
const NO_EXTRACT_UI: i32 = 0x1000_0000;
const NO_PERSONALIZED_LEARNING: i32 = 0x100_0000;

fn input_type(keyboard_type: crate::KeyboardType) -> i32 {
    use crate::KeyboardType;
    match keyboard_type {
        KeyboardType::Default => CLASS_TEXT | MULTI_LINE,
        KeyboardType::EmailAddress => CLASS_TEXT | EMAIL_ADDRESS,
        KeyboardType::Phone => CLASS_PHONE,
        KeyboardType::NumberPad => CLASS_NUMBER,
        KeyboardType::URL => CLASS_TEXT | URI,
        KeyboardType::Decimal => CLASS_NUMBER | DECIMAL,
        // What Termux asks for to turn autocorrect off.
        KeyboardType::Terminal => CLASS_TEXT | VISIBLE_PASSWORD | NO_SUGGESTIONS,
    }
}

impl KeyboardTraits {
    /// How the text is capitalized: never what is not plain text.
    pub(super) fn capitalization(self) -> gpui::Autocapitalize {
        crate::capitalization::allowed(self.keyboard_type, self.secure, self.capitalize)
    }
}

fn capitalization_flag(rule: gpui::Autocapitalize) -> i32 {
    use gpui::Autocapitalize;
    match rule {
        Autocapitalize::None => 0,
        Autocapitalize::Words => CAP_WORDS,
        Autocapitalize::Sentences => CAP_SENTENCES,
        Autocapitalize::Characters => CAP_CHARACTERS,
    }
}

/// What to ask of Android for a field with these traits. A terminal takes no
/// action, so that Enter stays a newline.
pub(super) fn editor_settings(traits: KeyboardTraits) -> EditorSettings {
    let terminal = matches!(traits.keyboard_type, crate::KeyboardType::Terminal);
    let action = if terminal {
        0
    } else {
        editor_action(traits.action)
    };
    let mut input_type =
        input_type(traits.keyboard_type) | capitalization_flag(traits.capitalization());
    let mut ime_options = NO_EXTRACT_UI | action;
    if action != 0 {
        input_type &= !MULTI_LINE;
    }
    if traits.secure {
        input_type = if input_type & CLASS_MASK == CLASS_NUMBER {
            CLASS_NUMBER | NUMBER_PASSWORD
        } else {
            CLASS_TEXT | TEXT_PASSWORD | NO_SUGGESTIONS
        };
        ime_options |= NO_PERSONALIZED_LEARNING;
    }
    if terminal {
        ime_options |= super::ime::IME_FLAG_NO_ENTER_ACTION;
    }
    EditorSettings {
        input_type,
        ime_options,
        no_autofill: traits.secure || terminal,
    }
}

/// `android.view.inputmethod.EditorInfo.IME_ACTION_*`, 0 when the field asks for none.
fn editor_action(action: gpui::TextInputAction) -> i32 {
    use gpui::TextInputAction;
    match action {
        TextInputAction::Unspecified | TextInputAction::Enter => 0,
        TextInputAction::Go => 2,
        TextInputAction::Search => 3,
        TextInputAction::Send => 4,
        TextInputAction::Next => 5,
        TextInputAction::Done => 6,
        TextInputAction::Previous => 7,
    }
}

/// Android keyboard layout descriptor.
///
/// Analogous to `LinuxKeyboardLayout` in `gpui_linux`.
#[derive(Clone, Debug)]
#[cfg_attr(
    not(target_os = "android"),
    expect(unreachable_pub, reason = "baseline")
)]
pub struct AndroidKeyboardLayout {
    name: String,
}

impl AndroidKeyboardLayout {
    /// Create a new keyboard layout with the given name.
    #[cfg_attr(
        not(target_os = "android"),
        expect(unreachable_pub, reason = "baseline")
    )]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl gpui::PlatformKeyboardLayout for AndroidKeyboardLayout {
    fn id(&self) -> &str {
        &self.name
    }

    fn name(&self) -> &str {
        &self.name
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(
        keyboard_type: crate::KeyboardType,
        secure: bool,
        action: gpui::TextInputAction,
    ) -> (i32, i32, bool) {
        let settings = editor_settings(KeyboardTraits {
            keyboard_type,
            secure,
            action,
            capitalize: gpui::Autocapitalize::None,
        });
        (
            settings.input_type,
            settings.ime_options,
            settings.no_autofill,
        )
    }

    // The numbers are Android's, written out so that a wrong constant shows.
    #[test]
    fn each_field_gets_its_keyboard() {
        use crate::KeyboardType as Kind;
        let plain = |kind| settings(kind, false, gpui::TextInputAction::Unspecified);
        assert_eq!(plain(Kind::Default), (0x2_0001, 0x1000_0000, false));
        assert_eq!(plain(Kind::EmailAddress), (0x21, 0x1000_0000, false));
        assert_eq!(plain(Kind::Phone), (0x3, 0x1000_0000, false));
        assert_eq!(plain(Kind::NumberPad), (0x2, 0x1000_0000, false));
        assert_eq!(plain(Kind::URL), (0x11, 0x1000_0000, false));
        assert_eq!(plain(Kind::Decimal), (0x2002, 0x1000_0000, false));
        assert_eq!(plain(Kind::Terminal), (0x8_0091, 0x5000_0000, true));
    }

    #[test]
    fn only_plain_text_is_capitalized() {
        use crate::KeyboardType as Kind;
        use gpui::{Autocapitalize, TextInputAction as Action};
        let rules = [
            (Autocapitalize::None, 0),
            (Autocapitalize::Words, 0x2000),
            (Autocapitalize::Sentences, 0x4000),
            (Autocapitalize::Characters, 0x1000),
        ];
        let kinds = [
            Kind::Default,
            Kind::EmailAddress,
            Kind::Phone,
            Kind::NumberPad,
            Kind::URL,
            Kind::Decimal,
            Kind::Terminal,
        ];
        let mut fields = Vec::new();
        for keyboard_type in kinds {
            for action in [Action::Enter, Action::Done] {
                fields.extend([false, true].map(|secure| (keyboard_type, secure, action)));
            }
        }
        for (capitalize, flag) in rules {
            for &(keyboard_type, secure, action) in &fields {
                let without = settings(keyboard_type, secure, action);
                let with = editor_settings(KeyboardTraits {
                    keyboard_type,
                    secure,
                    action,
                    capitalize,
                });
                let plain = keyboard_type == Kind::Default && !secure;
                assert_eq!(
                    (with.input_type, with.ime_options, with.no_autofill),
                    (
                        without.0 | if plain { flag } else { 0 },
                        without.1,
                        without.2
                    ),
                    "{keyboard_type:?} {secure} {action:?} {capitalize:?}"
                );
            }
        }
    }

    #[test]
    fn an_action_ends_the_multi_line_field() {
        use gpui::TextInputAction as Action;
        let of = |action| settings(crate::KeyboardType::Default, false, action);
        assert_eq!(of(Action::Enter), (0x2_0001, 0x1000_0000, false));
        for (action, number) in [
            (Action::Go, 2),
            (Action::Search, 3),
            (Action::Send, 4),
            (Action::Next, 5),
            (Action::Done, 6),
            (Action::Previous, 7),
        ] {
            assert_eq!(of(action), (0x1, 0x1000_0000 | number, false));
        }
    }

    #[test]
    fn a_password_is_neither_suggested_learnt_nor_saved() {
        use crate::KeyboardType as Kind;
        let done = gpui::TextInputAction::Done;
        let secret = |kind| settings(kind, true, done);
        assert_eq!(secret(Kind::Default), (0x8_0081, 0x1100_0006, true));
        assert_eq!(secret(Kind::EmailAddress), (0x8_0081, 0x1100_0006, true));
        assert_eq!(secret(Kind::NumberPad), (0x12, 0x1100_0006, true));
        assert_eq!(secret(Kind::Decimal), (0x12, 0x1100_0006, true));
    }

    #[test]
    fn a_terminal_takes_no_action_and_may_be_secure() {
        use gpui::TextInputAction as Action;
        for action in [Action::Done, Action::Send, Action::Next] {
            let of = |secure| settings(crate::KeyboardType::Terminal, secure, action);
            assert_eq!(of(false), (0x8_0091, 0x5000_0000, true));
            assert_eq!(of(true), (0x8_0081, 0x5100_0000, true));
        }
    }

    #[test]
    fn done_sends_escape_only_when_enter_is_not_handled() {
        let keys_sent = |enter_handled: bool| {
            let mut keys = Vec::new();
            press_done(&mut |event| {
                if let gpui::PlatformInput::KeyDown(down) = event {
                    keys.push(down.keystroke.key);
                }
                gpui::DispatchEventResult {
                    propagate: !enter_handled,
                    ..Default::default()
                }
            });
            keys
        };

        assert_eq!(keys_sent(true), ["enter"]);
        assert_eq!(keys_sent(false), ["enter", "escape"]);
    }

    #[test]
    fn soft_enter_types_a_line_break_only_when_the_key_is_not_handled() {
        let press = |handled: bool| {
            let mut keys = Vec::new();
            let line_break = press_enter(&mut |event| {
                if let gpui::PlatformInput::KeyDown(down) = event {
                    keys.push(down.keystroke.key);
                }
                gpui::DispatchEventResult {
                    propagate: !handled,
                    ..Default::default()
                }
            });
            (keys, line_break)
        };

        assert_eq!(press(true), (vec!["enter".to_string()], false));
        assert_eq!(press(false), (vec!["enter".to_string()], true));
    }

    #[test]
    fn android_keeps_its_system_keys_except_back_and_menu() {
        // KEYCODE_* numbers: volume up, down, mute, headset hook, media play/pause,
        // next, camera, search, brightness up.
        for key in [24, 25, 164, 79, 85, 87, 27, 84, 221] {
            assert!(is_left_to_android(key), "{key}");
        }
        // Back, Menu, a letter, space, Enter, Delete, Tab, D-pad up, Escape, numpad 0.
        for key in [4, 82, 29, 62, 66, 67, 61, 19, 111, 144] {
            assert!(!is_left_to_android(key), "{key}");
        }
    }

    #[test]
    fn delete_on_a_selection_removes_the_selection_alone() {
        assert_eq!(deletion_range("abcd", 1..3, 1, 0, false), 1..3);
        assert_eq!(deletion_range("abcd", 1..3, 1, 0, true), 1..3);
        assert_eq!(deletion_range("abcd", 2..2, 1, 0, false), 1..2);
    }

    #[test]
    fn deletion_preserves_surrogate_pairs() {
        assert_eq!(deletion_range("你😀好", 3..3, 1, 0, false), 1..3);
        assert_eq!(deletion_range("你😀好", 1..1, 0, 1, false), 1..3);
        assert_eq!(deletion_range("你😀好", 3..3, 2, 0, true), 0..3);
        assert_eq!(deletion_range("你😀好", 1..1, 0, 2, true), 1..4);
        assert_eq!(deletion_range("你😀好", 0..0, 99, 99, true), 0..4);
    }

    #[test]
    fn meta_to_modifiers_none() {
        let m = android_meta_to_modifiers(AMETA_NONE);
        assert!(!m.control);
        assert!(!m.alt);
        assert!(!m.shift);
        assert!(!m.platform);
        assert!(!m.function);
    }

    #[test]
    fn meta_to_modifiers_ctrl_shift() {
        let m = android_meta_to_modifiers(AMETA_CTRL_ON | AMETA_SHIFT_ON);
        assert!(m.control);
        assert!(m.shift);
        assert!(!m.alt);
        assert!(!m.platform);
    }

    #[test]
    fn meta_to_modifiers_all() {
        let m = android_meta_to_modifiers(
            AMETA_CTRL_ON | AMETA_ALT_ON | AMETA_SHIFT_ON | AMETA_META_ON | AMETA_FUNCTION_ON,
        );
        assert!(m.control);
        assert!(m.alt);
        assert!(m.shift);
        assert!(m.platform);
        assert!(m.function);
    }

    #[test]
    fn caps_lock_detection() {
        assert!(!android_meta_caps_lock(AMETA_NONE));
        assert!(android_meta_caps_lock(AMETA_CAPS_LOCK_ON));
        assert!(android_meta_caps_lock(AMETA_CAPS_LOCK_ON | AMETA_SHIFT_ON));
    }

    #[test]
    fn letter_keycodes() {
        assert_eq!(android_keycode_to_key(AKEYCODE_A), Some("a".to_string()));
        assert_eq!(android_keycode_to_key(AKEYCODE_Z), Some("z".to_string()));
    }

    #[test]
    fn number_keycodes() {
        assert_eq!(android_keycode_to_key(AKEYCODE_0), Some("0".to_string()));
        assert_eq!(android_keycode_to_key(AKEYCODE_9), Some("9".to_string()));
    }

    #[test]
    fn special_keycodes() {
        assert_eq!(
            android_keycode_to_key(AKEYCODE_ENTER),
            Some("enter".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_DEL),
            Some("backspace".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_ESCAPE),
            Some("escape".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_TAB),
            Some("tab".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_SPACE),
            Some(" ".to_string())
        );
    }

    #[test]
    fn arrow_keycodes() {
        assert_eq!(
            android_keycode_to_key(AKEYCODE_DPAD_UP),
            Some("up".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_DPAD_DOWN),
            Some("down".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_DPAD_LEFT),
            Some("left".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_DPAD_RIGHT),
            Some("right".to_string())
        );
    }

    #[test]
    fn function_keycodes() {
        assert_eq!(android_keycode_to_key(AKEYCODE_F1), Some("f1".to_string()));
        assert_eq!(
            android_keycode_to_key(AKEYCODE_F12),
            Some("f12".to_string())
        );
    }

    #[test]
    fn modifier_keys_are_ignored() {
        assert_eq!(android_keycode_to_key(AKEYCODE_SHIFT_LEFT), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_CTRL_LEFT), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_ALT_LEFT), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_META_LEFT), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_CAPS_LOCK), None);
    }

    #[test]
    fn volume_keys_are_ignored() {
        assert_eq!(android_keycode_to_key(AKEYCODE_VOLUME_UP), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_VOLUME_DOWN), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_VOLUME_MUTE), None);
    }

    #[test]
    fn unknown_keycode_is_none() {
        assert_eq!(android_keycode_to_key(99999), None);
        assert_eq!(android_keycode_to_key(AKEYCODE_UNKNOWN), None);
    }

    #[test]
    fn backspace_becomes_a_key_only_without_text() {
        assert_eq!(backspaces_without_text(None, 1), 1);
        assert_eq!(backspaces_without_text(Some(""), 3), 3);
        assert_eq!(backspaces_without_text(Some("a"), 1), 0);
        assert_eq!(backspaces_without_text(None, 0), 0);
        assert_eq!(backspaces_without_text(None, usize::MAX), 1024);
    }

    #[test]
    fn back_button_is_distinct_from_escape() {
        assert_eq!(
            android_keycode_to_key(AKEYCODE_BACK),
            Some("back".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_ESCAPE),
            Some("escape".to_string())
        );
    }

    #[test]
    fn keystroke_from_key_event() {
        let ks = android_key_to_keystroke(AKEYCODE_A, AMETA_NONE, 0).unwrap();
        assert_eq!(ks.key, "a");
        assert_eq!(ks.key_char, Some("a".to_string()));
        assert!(!ks.modifiers.shift);
    }

    #[test]
    fn keystroke_with_shift() {
        let ks = android_key_to_keystroke(AKEYCODE_A, AMETA_SHIFT_ON, 'A' as u32).unwrap();
        assert_eq!(ks.key, "a");
        assert_eq!(ks.key_char, Some("A".to_string()));
        assert!(ks.modifiers.shift);
    }

    #[test]
    fn keystroke_ctrl_c() {
        let ks = android_key_to_keystroke(AKEYCODE_C, AMETA_CTRL_ON, 0).unwrap();
        assert_eq!(ks.key, "c");
        assert!(ks.modifiers.control);
    }

    #[test]
    fn keystroke_enter() {
        let ks = android_key_to_keystroke(AKEYCODE_ENTER, AMETA_NONE, 0).unwrap();
        assert_eq!(ks.key, "enter");
        assert_eq!(ks.key_char, None);
    }

    #[test]
    fn keystroke_with_unicode_char() {
        // Simulate pressing a key that produces 'é'
        let ks = android_key_to_keystroke(AKEYCODE_E, AMETA_NONE, 'é' as u32).unwrap();
        assert_eq!(ks.key, "e");
        assert_eq!(ks.key_char, Some("é".to_string()));
    }

    #[test]
    fn keystroke_modifier_only_returns_none() {
        assert!(android_key_to_keystroke(AKEYCODE_SHIFT_LEFT, AMETA_SHIFT_ON, 0).is_none());
        assert!(android_key_to_keystroke(AKEYCODE_CTRL_LEFT, AMETA_CTRL_ON, 0).is_none());
    }

    #[test]
    fn character_to_keystroke_basic() {
        let ks = character_to_keystroke('h');
        assert_eq!(ks.key, "h");
        assert_eq!(ks.key_char, Some("h".to_string()));
    }

    #[test]
    fn backspace_keystroke_has_no_char() {
        let ks = backspace_keystroke();
        assert_eq!(ks.key, "backspace");
        assert_eq!(ks.key_char, None);
    }

    #[test]
    fn keyboard_layout_name() {
        let layout = AndroidKeyboardLayout::new("en-US");
        assert_eq!(gpui::PlatformKeyboardLayout::id(&layout), "en-US");
        assert_eq!(gpui::PlatformKeyboardLayout::name(&layout), "en-US");
    }

    #[test]
    fn numpad_keycodes() {
        assert_eq!(
            android_keycode_to_key(AKEYCODE_NUMPAD_0),
            Some("0".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_NUMPAD_ENTER),
            Some("enter".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_NUMPAD_ADD),
            Some("+".to_string())
        );
    }

    #[test]
    fn punctuation_keycodes() {
        assert_eq!(
            android_keycode_to_key(AKEYCODE_COMMA),
            Some(",".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_SEMICOLON),
            Some(";".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_APOSTROPHE),
            Some("'".to_string())
        );
        assert_eq!(
            android_keycode_to_key(AKEYCODE_BACKSLASH),
            Some("\\".to_string())
        );
    }
}
