// Modified by the shared fork (c-noblet/gpui-mobile).
//! UI-thread IME events are queued, then applied on GPUI's native thread.

use super::ime::{COMMIT, COMPOSE, Caret, DELETE_CODE_POINTS, DELETE_UTF16, DONE, ENTER, ImeEvent};
use super::keyboard::{
    backspace_keystroke, backspaces_without_text, deletion_range, press_done, press_enter,
};
use crate::capitalization::applies;
use crate::handler_slot::with_taken;
use gpui::{
    Autocapitalize, DispatchEventResult, KeyDownEvent, PlatformInput, PlatformInputHandler,
};
use parking_lot::Mutex;
use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

static SESSION: AtomicU64 = AtomicU64::new(0);
static COMPOSING: AtomicBool = AtomicBool::new(false);
/// GPUI's field showed the composition as marked text.
static MARKED: AtomicBool = AtomicBool::new(false);
static EVENTS: Mutex<VecDeque<ImeEvent>> = Mutex::new(VecDeque::new());
/// Locked after [`EVENTS`], never before.
static CAPITALS: Mutex<Capitals> = Mutex::new(Capitals {
    rule: Autocapitalize::None,
    caret: Caret::new(),
    placed: false,
});

/// What the keyboard is told about capitals.
struct Capitals {
    rule: Autocapitalize,
    caret: Caret,
    /// The buffer started with a stand-in in this session, so a change is news to it.
    placed: bool,
}

/// How the field about to get the keyboard is capitalized. Its text is read later, by
/// [`follow_caret`]: GPUI may be drawing.
pub(super) fn capitalize(rule: Autocapitalize) {
    *CAPITALS.lock() = Capitals {
        rule,
        caret: Caret::new(),
        placed: false,
    };
}

/// What an emptied composition buffer starts with; nothing without capitals.
pub(super) fn stand_in() -> &'static str {
    let mut capitals = CAPITALS.lock();
    capitals.placed = true;
    if capitals.rule == Autocapitalize::None {
        return "";
    }
    crate::capitalization::stand_in(capitals.rule, capitals.caret.before())
}

/// Reads the text before GPUI's caret, for a field with capitals. True when the
/// keyboard was told something else and has to ask again: the app changed the text or
/// moved the caret.
fn read_caret(handler: &mut PlatformInputHandler) -> bool {
    if CAPITALS.lock().rule == Autocapitalize::None {
        return false;
    }
    let Some((before, selected)) = crate::capitalization::text_before_caret(handler) else {
        return false;
    };
    let events = EVENTS.lock();
    if !events.is_empty() {
        // GPUI is behind the keyboard: this is read again once they are applied.
        return false;
    }
    let mut capitals = CAPITALS.lock();
    let rule = capitals.rule;
    let changed = applies(rule, &before) != applies(rule, capitals.caret.before());
    capitals.caret.set(before, selected);
    changed && capitals.placed && !COMPOSING.load(Ordering::Acquire)
}

/// Ends a composition the app took out of its field, by replacing the text without a
/// touch: the keyboard would go on with the old word and bring it back.
fn end_dropped_composition(slot: &Rc<RefCell<Option<PlatformInputHandler>>>) {
    if COMPOSING.load(Ordering::Acquire)
        && MARKED.load(Ordering::Acquire)
        && with_taken(slot, |handler| handler.marked_text_range().is_none()) == Some(true)
    {
        finish_composition(slot);
    }
}

/// Keeps the keyboard on GPUI's text: its composition and its capitals. Called after a
/// frame.
pub(super) fn follow_caret(slot: &Rc<RefCell<Option<PlatformInputHandler>>>) {
    end_dropped_composition(slot);
    if with_taken(slot, read_caret) == Some(true) {
        super::jni::restart_keyboard_input();
    }
}

#[expect(clippy::arithmetic_side_effects, reason = "baseline")]
pub(super) fn new_session() -> u64 {
    let session = SESSION.fetch_add(1, Ordering::AcqRel) + 1;
    EVENTS.lock().clear();
    COMPOSING.store(false, Ordering::Release);
    MARKED.store(false, Ordering::Release);
    session
}

pub(super) fn enqueue(event: ImeEvent) {
    if event.session == SESSION.load(Ordering::Acquire) {
        let mut events = EVENTS.lock();
        CAPITALS.lock().caret.expect(&event);
        events.push_back(event);
        drop(events);
        crate::mark_text_input_dirty();
    }
}

#[expect(clippy::too_many_lines, reason = "baseline")]
pub(super) fn drain(
    slot: &Rc<RefCell<Option<PlatformInputHandler>>>,
    input: &mut dyn FnMut(PlatformInput) -> DispatchEventResult,
) {
    end_dropped_composition(slot);
    let events = std::mem::take(&mut *EVENTS.lock());
    for mut event in events {
        if event.session != SESSION.load(Ordering::Acquire) {
            continue;
        }
        if event.kind == DONE {
            finish_composition(slot);
            press_done(input);
            continue;
        }
        if event.kind == ENTER {
            finish_composition(slot);
            // The key press may move focus: the line break belongs to the old field.
            if !press_enter(input) || event.session != SESSION.load(Ordering::Acquire) {
                continue;
            }
            // Nothing took the key: commit the line break it stands for.
            event.kind = COMMIT;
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
            COMPOSE => {
                COMPOSING.store(true, Ordering::Release);
                handler.replace_and_mark_text_in_range(
                    None,
                    &event.text,
                    Some(event.start..event.end),
                );
                MARKED.store(handler.marked_text_range().is_some(), Ordering::Release);
            }
            COMMIT => {
                COMPOSING.store(false, Ordering::Release);
                handler.replace_text_in_range(None, &event.text);
                handler.unmark_text();
            }
            DELETE_UTF16 | DELETE_CODE_POINTS => {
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
                            event.kind == DELETE_CODE_POINTS,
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
        read_caret(&mut handler);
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
        COMMIT => dispatch(text),
        DELETE_UTF16 | DELETE_CODE_POINTS => {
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
