// Modified by the shared fork (c-noblet/gpui-mobile).
//! UI-thread IME events are queued, then applied on GPUI's native thread.

use super::keyboard::{
    backspace_keystroke, backspaces_without_text, deletion_range, press_done, press_enter,
};
use gpui::{DispatchEventResult, KeyDownEvent, PlatformInput, PlatformInputHandler};
use parking_lot::Mutex;
use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

// Event kinds `GpuiInputActivity` sends besides composing, committing and deleting.
const IME_DONE: i32 = 5;
const IME_ENTER: i32 = 6;

static SESSION: AtomicU64 = AtomicU64::new(0);
static COMPOSING: AtomicBool = AtomicBool::new(false);
static EVENTS: Mutex<VecDeque<ImeEvent>> = Mutex::new(VecDeque::new());

pub(super) struct ImeEvent {
    pub session: u64,
    pub kind: i32,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

#[expect(clippy::arithmetic_side_effects, reason = "baseline")]
pub(super) fn new_session() -> u64 {
    let session = SESSION.fetch_add(1, Ordering::AcqRel) + 1;
    EVENTS.lock().clear();
    COMPOSING.store(false, Ordering::Release);
    session
}

pub(super) fn enqueue(event: ImeEvent) {
    if event.session == SESSION.load(Ordering::Acquire) {
        EVENTS.lock().push_back(event);
        crate::mark_text_input_dirty();
    }
}

#[expect(clippy::too_many_lines, reason = "baseline")]
pub(super) fn drain(
    slot: &Rc<RefCell<Option<PlatformInputHandler>>>,
    input: &mut dyn FnMut(PlatformInput) -> DispatchEventResult,
) {
    let events = std::mem::take(&mut *EVENTS.lock());
    for mut event in events {
        if event.session != SESSION.load(Ordering::Acquire) {
            continue;
        }
        if event.kind == IME_DONE {
            finish_composition(slot);
            press_done(input);
            continue;
        }
        if event.kind == IME_ENTER {
            finish_composition(slot);
            // The key press may move focus: the line break belongs to the old field.
            if !press_enter(input) || event.session != SESSION.load(Ordering::Acquire) {
                continue;
            }
            // Nothing took the key: commit the line break it stands for.
            event.kind = 1;
        }
        let mut backspaces = 0;
        // No RefCell borrow spans a GPUI update (which may replace the handler).
        let Some(mut handler) = slot.borrow_mut().take() else {
            forward_legacy_text(event.kind, &event.text, event.start, |text| {
                crate::dispatch_text_input(text);
            });
            continue;
        };
        match event.kind {
            0 => {
                COMPOSING.store(true, Ordering::Release);
                handler.replace_and_mark_text_in_range(
                    None,
                    &event.text,
                    Some(event.start..event.end),
                );
            }
            1 => {
                COMPOSING.store(false, Ordering::Release);
                handler.replace_text_in_range(None, &event.text);
                handler.unmark_text();
            }
            2 | 3 => {
                let mut adjusted = None;
                let text = handler.text_for_range(0..usize::MAX, &mut adjusted);
                backspaces = backspaces_without_text(text.as_deref(), event.start);
                if backspaces == 0 {
                    if let (Some(selection), Some(text)) =
                        (handler.selected_text_range(false), text)
                    {
                        let range = deletion_range(
                            &text,
                            selection.range,
                            event.start,
                            event.end,
                            event.kind == 3,
                        );
                        handler.replace_text_in_range(Some(range), "");
                    }
                }
            }
            _ => {}
        }
        {
            let mut current = slot.borrow_mut();
            if current.is_none() {
                *current = Some(handler);
            }
        }
        // Dispatched with the handler back in its slot, like any other key.
        for _ in 0..backspaces {
            input(PlatformInput::KeyDown(KeyDownEvent {
                keystroke: backspace_keystroke(),
                is_held: false,
                prefer_character_input: false,
            }));
        }
    }
}

pub(super) fn finish_composition(slot: &Rc<RefCell<Option<PlatformInputHandler>>>) {
    if !COMPOSING.swap(false, Ordering::AcqRel) {
        return;
    }
    let handler = slot.borrow_mut().take();
    if let Some(mut handler) = handler {
        handler.unmark_text();
        let mut current = slot.borrow_mut();
        if current.is_none() {
            *current = Some(handler);
        }
    }
    super::jni::reset_keyboard_composition();
}

/// Keep the original TextInput callback contract for clients without a platform
/// input handler. Its backspace sentinel deletes one character per callback;
/// exact UTF-16 ranges and forward deletion require PlatformInputHandler.
fn forward_legacy_text(kind: i32, text: &str, before: usize, mut dispatch: impl FnMut(&str)) {
    match kind {
        1 => dispatch(text),
        2 | 3 => {
            for _ in 0..before {
                dispatch("\x08");
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::forward_legacy_text;
    #[test]
    fn legacy_inputs_receive_commits_and_backspace_sentinels() {
        let mut received = Vec::new();
        for (kind, text, before) in [(0, "ni", 0), (1, "你", 0), (2, "", 1), (3, "", 2)] {
            forward_legacy_text(kind, text, before, |text| received.push(text.to_owned()));
        }
        assert_eq!(received, vec!["你", "\x08", "\x08", "\x08"]);
    }
}
