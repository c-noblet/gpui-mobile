//! The exports `GpuiInputActivity`'s keyboard proxy calls, on the UI thread.
//!
//! The input method waits for most of these, so they never call Java back and
//! never wait for GPUI's thread: each one updates the [`Proxy`] and queues what
//! GPUI has to apply, under a lock the render loop holds only to empty the queue.

use super::ime::{Buffer, ImeEvent, Proxy};
use super::jni::{get_string, with_env};
use super::text_input::enqueue;
use jni::objects::JObject;
use std::cell::RefCell;
use std::ffi::c_void;

thread_local! {
    static PROXY: RefCell<Proxy> = const { RefCell::new(Proxy::new()) };
}

fn proxy<T>(act: impl FnOnce(&mut Proxy) -> T) -> T {
    PROXY.with_borrow_mut(act)
}

/// Queues the event, and tells whether there was one.
fn send(event: Option<ImeEvent>) -> bool {
    event.map(enqueue).is_some()
}

/// # Safety
/// `text` is a `java.lang.String` reference of the calling JNI frame, or null.
unsafe fn string(text: *mut c_void) -> String {
    with_env(|env| {
        // SAFETY: see the function's contract.
        let text = unsafe { JObject::from_raw(env, text.cast()) };
        Ok(get_string(env, &text))
    })
    .unwrap_or_default()
}

/// The sessions are counted from 0 in Rust and travel as a Java `long`.
fn session_of(session: i64) -> u64 {
    session.cast_unsigned()
}

/// A new session starts: the buffer is about to be cleared.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeReset(
    _env: *mut c_void,
    _activity: *mut c_void,
    session: i64,
) {
    proxy(|proxy| proxy.reset(session_of(session)));
}

/// The session a new `InputConnection` belongs to.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeSession(
    _env: *mut c_void,
    _activity: *mut c_void,
) -> i64 {
    proxy(|proxy| proxy.session().cast_signed())
}

/// Whether a connection of `session` may still act.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeLive(
    _env: *mut c_void,
    _activity: *mut c_void,
    session: i64,
) -> bool {
    proxy(|proxy| proxy.live(session_of(session)))
}

/// A connection call is about to change the buffer.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeBeginEdit(
    _env: *mut c_void,
    _activity: *mut c_void,
    session: i64,
) -> bool {
    proxy(|proxy| proxy.begin(session_of(session)))
}

/// The buffer changed. True when the caller has to end an edit for it.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeTextChanged(
    _env: *mut c_void,
    _activity: *mut c_void,
) -> bool {
    proxy(Proxy::text_changed)
}

/// An edit ended. True when the buffer was committed and has to be emptied.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeEndEdit(
    _env: *mut c_void,
    _activity: *mut c_void,
    text: *mut c_void,
    composing: bool,
    selection_start: i32,
    selection_end: i32,
) -> bool {
    // SAFETY: JNI hands a live string for the length of this call.
    let text = unsafe { string(text) };
    let buffer = Buffer {
        text,
        composing,
        selection_start,
        selection_end,
    };
    let event = proxy(|proxy| proxy.end(buffer));
    let committed = event
        .as_ref()
        .is_some_and(|event| event.kind == super::ime::COMMIT);
    send(event);
    committed
}

/// Enter. True when text typed before it was committed and has to be emptied.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeEnter(
    _env: *mut c_void,
    _activity: *mut c_void,
    text: *mut c_void,
    composing: bool,
    selection_start: i32,
    selection_end: i32,
) -> bool {
    // SAFETY: JNI hands a live string for the length of this call.
    let text = unsafe { string(text) };
    let buffer = Buffer {
        text,
        composing,
        selection_start,
        selection_end,
    };
    let (flushed, enter) = proxy(|proxy| proxy.enter(buffer));
    let committed = flushed
        .as_ref()
        .is_some_and(|event| event.kind == super::ime::COMMIT);
    send(flushed);
    enqueue(enter);
    committed
}

/// How much of "- " an emptied buffer starts with, see
/// [`stand_in`](crate::capitalization::stand_in).
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeStandIn(
    _env: *mut c_void,
    _activity: *mut c_void,
) -> i32 {
    match super::text_input::stand_in() {
        "" => 0,
        "-" => 1,
        _ => 2,
    }
}

/// Whether `commitText` is the keyboard pressing Enter.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeCommitIsEnter(
    _env: *mut c_void,
    _activity: *mut c_void,
    session: i64,
    text: *mut c_void,
    composing: bool,
) -> bool {
    // SAFETY: JNI hands a live string for the length of this call.
    let text = unsafe { string(text) };
    proxy(|proxy| proxy.commit_is_enter(session_of(session), &text, composing))
}

/// `deleteSurroundingText`. True when it was about GPUI's text and is taken.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeDeleteOutside(
    _env: *mut c_void,
    _activity: *mut c_void,
    session: i64,
    empty: bool,
    before: i32,
    after: i32,
    code_points: bool,
) -> bool {
    let asked = (before, after);
    send(proxy(|proxy| {
        proxy.delete_outside(session_of(session), empty, asked, code_points)
    }))
}

/// `onKeyDown` of the proxy. True when the key is taken.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeKeyDown(
    _env: *mut c_void,
    _activity: *mut c_void,
    key: i32,
    empty: bool,
) -> bool {
    send(proxy(|proxy| proxy.key_down(key, empty)))
}

/// `sendKeyEvent`: the [`super::ime::KeyPlan`] number.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeKeyPlan(
    _env: *mut c_void,
    _activity: *mut c_void,
    session: i64,
    key: i32,
    action: i32,
    shift: bool,
) -> i32 {
    proxy(|proxy| proxy.key_event(session_of(session), key, action, shift)) as i32
}

/// `performEditorAction`. True when the action is Enter.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiInputActivity_nativeEditorAction(
    _env: *mut c_void,
    _activity: *mut c_void,
    action: i32,
    options: i32,
) -> bool {
    !send(proxy(|proxy| proxy.editor_action(action, options)))
}
