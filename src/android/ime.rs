//! What the soft keyboard's calls mean, decided for `GpuiInputActivity`'s
//! `InputConnection`. Plain data, so that it is tested on the host.
//!
//! The `Editable` the input method reads is a composition buffer, never a copy of
//! GPUI's text: it holds what is being composed and is emptied as soon as that is
//! committed. `getTextBeforeCursor`, extracted text and cursor updates are answered
//! by Android from that buffer, so they cannot disagree with GPUI about text that
//! GPUI may have changed since. In a field with capitals the emptied buffer starts
//! with a dash where none is due (`capitalization::stand_in`), which the calls here
//! never see: keyboards find the capital from that text and its caret.

// Kinds of `ImeEvent`, applied by `text_input::drain`.
pub(super) const COMPOSE: i32 = 0;
pub(super) const COMMIT: i32 = 1;
pub(super) const DELETE_UTF16: i32 = 2;
pub(super) const DELETE_CODE_POINTS: i32 = 3;
pub(super) const DONE: i32 = 5;
pub(super) const ENTER: i32 = 6;

// `android.view.KeyEvent` and `android.view.inputmethod.EditorInfo`.
const KEYCODE_ENTER: i32 = 66;
const KEYCODE_DEL: i32 = 67;
const ACTION_DOWN: i32 = 0;
const IME_ACTION_DONE: i32 = 6;
pub(super) const IME_FLAG_NO_ENTER_ACTION: i32 = 0x4000_0000;

/// A change for GPUI's thread. `start` and `end` are the selection inside `text`,
/// or how much to delete before and after the cursor.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ImeEvent {
    pub session: u64,
    pub kind: i32,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// GPUI's text before the caret, as the input method expects it after what it typed:
/// GPUI applies an event later, and the keyboard asks for its capital at once.
/// [`Self::set`] corrects it once GPUI is up to date.
pub(super) struct Caret {
    before: String,
    selected: bool,
}

/// What [`Caret`] keeps, in characters.
const CARET_LIMIT: usize = 200;

impl Caret {
    pub(super) const fn new() -> Self {
        Self {
            before: String::new(),
            selected: false,
        }
    }

    pub(super) fn before(&self) -> &str {
        &self.before
    }

    pub(super) fn set(&mut self, before: String, selected: bool) {
        *self = Self { before, selected };
    }

    pub(super) fn expect(&mut self, event: &ImeEvent) {
        match event.kind {
            COMMIT => self.push(&event.text),
            // Submits, which leaves an empty field, or breaks the line.
            ENTER | DONE => self.push("\n"),
            // Delete pressed once on a selection removes the selection alone.
            DELETE_UTF16 | DELETE_CODE_POINTS if self.selected && event.start == 1 => {}
            DELETE_UTF16 => {
                let mut units = event.start;
                while units > 0 {
                    let Some(character) = self.before.pop() else {
                        break;
                    };
                    units = units.saturating_sub(character.len_utf16());
                }
            }
            DELETE_CODE_POINTS => {
                for _ in 0..event.start.min(CARET_LIMIT) {
                    self.before.pop();
                }
            }
            _ => {}
        }
        self.selected = false;
    }

    fn push(&mut self, text: &str) {
        self.before.push_str(text);
        let extra = self.before.chars().count().saturating_sub(CARET_LIMIT);
        if let Some((at, _)) = self.before.char_indices().nth(extra) {
            self.before.drain(..at);
        }
    }
}

/// The composition buffer as it stands, offsets in UTF-16 units as Android counts.
pub(super) struct Buffer {
    pub text: String,
    pub composing: bool,
    pub selection_start: i32,
    pub selection_end: i32,
}

/// What `sendKeyEvent` has to do, as the number Kotlin switches on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum KeyPlan {
    /// The connection belongs to an earlier session.
    Refuse = 0,
    /// Let the editor handle the key.
    Pass = 1,
    /// Nothing to do, for the release of a key handled on its press.
    Swallow = 2,
    DeleteBackward = 3,
    PressEnter = 4,
    /// Type a line break: a bare Enter press would lose Shift and could submit.
    TypeLineBreak = 5,
}

/// The state of the keyboard proxy, used on the UI thread only.
pub(super) struct Proxy {
    session: u64,
    /// Edits in progress: batch edits of the input method and calls inside them.
    depth: u32,
    /// GPUI holds a marked range.
    marked: bool,
}

fn offset(value: i32) -> usize {
    usize::try_from(value).unwrap_or(0)
}

impl Proxy {
    pub(super) const fn new() -> Self {
        Self {
            session: 0,
            depth: 0,
            marked: false,
        }
    }

    /// Starts over for a new session, before the buffer is cleared.
    pub(super) fn reset(&mut self, session: u64) {
        *self = Self {
            session,
            depth: 0,
            marked: false,
        };
    }

    /// The session a new `InputConnection` belongs to.
    pub(super) fn session(&self) -> u64 {
        self.session
    }

    /// Whether a connection of `session` may still act.
    pub(super) fn live(&self, session: u64) -> bool {
        session == self.session
    }

    /// Opens an edit of a live connection.
    pub(super) fn begin(&mut self, session: u64) -> bool {
        let live = self.live(session);
        if live {
            self.depth = self.depth.saturating_add(1);
        }
        live
    }

    /// The buffer changed. True when no connection call did it (a hardware keyboard
    /// edits the widget itself): an edit is then open, to be ended at once.
    pub(super) fn text_changed(&mut self) -> bool {
        let outside = self.depth == 0;
        if outside {
            self.depth = 1;
        }
        outside
    }

    /// Ends an edit. The outermost one reports the buffer; after a `COMMIT` the
    /// caller empties it.
    pub(super) fn end(&mut self, buffer: Buffer) -> Option<ImeEvent> {
        if self.depth == 0 {
            return None;
        }
        self.depth = self.depth.saturating_sub(1);
        // A composing span can outlive its text.
        let composing = buffer.composing && !buffer.text.is_empty();
        if self.depth > 0 || !(self.marked || !buffer.text.is_empty()) {
            return None;
        }
        self.marked = composing;
        Some(ImeEvent {
            session: self.session,
            kind: if composing { COMPOSE } else { COMMIT },
            text: buffer.text,
            start: offset(buffer.selection_start),
            end: offset(buffer.selection_end),
        })
    }

    fn event(&self, kind: i32, text: &str, start: i32, end: i32) -> ImeEvent {
        ImeEvent {
            session: self.session,
            kind,
            text: text.into(),
            start: offset(start),
            end: offset(end),
        }
    }

    /// Enter: what was typed earlier in an open batch edit, then the key. The key
    /// press types the line break itself if nothing takes it.
    pub(super) fn enter(&mut self, buffer: Buffer) -> (Option<ImeEvent>, ImeEvent) {
        let batched = self.depth;
        let flushed = if batched > 0 {
            self.depth = 1;
            self.end(buffer)
        } else {
            None
        };
        self.depth = batched;
        (flushed, self.event(ENTER, "\n", 0, 0))
    }

    /// Keyboards commit Enter as a line break. One that replaces a composition is
    /// left to the editor.
    pub(super) fn commit_is_enter(&self, session: u64, text: &str, composing: bool) -> bool {
        self.live(session) && text == "\n" && !composing
    }

    /// A deletion with nothing in the buffer is about GPUI's own text.
    pub(super) fn delete_outside(
        &self,
        session: u64,
        empty: bool,
        (before, after): (i32, i32),
        code_points: bool,
    ) -> Option<ImeEvent> {
        let kind = if code_points {
            DELETE_CODE_POINTS
        } else {
            DELETE_UTF16
        };
        (self.live(session) && empty && !self.marked).then(|| self.event(kind, "", before, after))
    }

    /// Backspace of a hardware keyboard on an empty buffer.
    pub(super) fn key_down(&self, key: i32, empty: bool) -> Option<ImeEvent> {
        (key == KEYCODE_DEL && empty && !self.marked)
            .then(|| self.event(DELETE_CODE_POINTS, "", 1, 0))
    }

    /// A key the input method sends through the connection.
    pub(super) fn key_event(&self, session: u64, key: i32, action: i32, shift: bool) -> KeyPlan {
        if !self.live(session) {
            return KeyPlan::Refuse;
        }
        let plan = match key {
            KEYCODE_DEL => KeyPlan::DeleteBackward,
            KEYCODE_ENTER if shift => KeyPlan::TypeLineBreak,
            KEYCODE_ENTER => KeyPlan::PressEnter,
            _ => return KeyPlan::Pass,
        };
        if action == ACTION_DOWN {
            plan
        } else {
            KeyPlan::Swallow
        }
    }

    /// The keyboard's action button, after the composition is finished. A
    /// single-line field gets `DONE`; `None` means Enter, which a terminal needs
    /// for its newline.
    pub(super) fn editor_action(&self, action: i32, options: i32) -> Option<ImeEvent> {
        let terminal = options & IME_FLAG_NO_ENTER_ACTION != 0;
        (action == IME_ACTION_DONE && !terminal).then(|| self.event(DONE, "", 0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer(text: &str, composing: bool, cursor: i32) -> Buffer {
        Buffer {
            text: text.into(),
            composing,
            selection_start: cursor,
            selection_end: cursor,
        }
    }

    fn proxy(session: u64) -> Proxy {
        let mut proxy = Proxy::new();
        proxy.reset(session);
        proxy
    }

    /// One connection call: what GPUI is told when it leaves the buffer so.
    fn call(proxy: &mut Proxy, left: Buffer) -> Option<(i32, String, usize, usize)> {
        assert!(proxy.begin(proxy.session()));
        proxy
            .end(left)
            .map(|event| (event.kind, event.text, event.start, event.end))
    }

    #[test]
    fn the_caret_follows_what_the_keyboard_typed() {
        let proxy = proxy(1);
        let mut caret = Caret::new();
        let mut after = |kind, text: &str, start| {
            caret.expect(&proxy.event(kind, text, start, 0));
            caret.before().to_owned()
        };
        assert_eq!(after(COMPOSE, "Oui", 3), "", "still in the buffer");
        assert_eq!(after(COMMIT, "Oui. 😀", 7), "Oui. 😀");
        assert_eq!(after(DELETE_UTF16, "", 2), "Oui. ");
        assert_eq!(after(DELETE_CODE_POINTS, "", 2), "Oui");
        assert_eq!(after(ENTER, "\n", 0), "Oui\n");
        assert_eq!(after(DELETE_UTF16, "", 99), "");
        let long = after(COMMIT, &"é".repeat(300), 300);
        assert_eq!(long.chars().count(), CARET_LIMIT);
    }

    #[test]
    fn deleting_a_selection_keeps_the_text_before_it() {
        let proxy = proxy(1);
        let mut caret = Caret::new();
        caret.set("Oui. ".into(), true);
        caret.expect(&proxy.event(DELETE_UTF16, "", 1, 0));
        assert_eq!(caret.before(), "Oui. ");
        caret.expect(&proxy.event(DELETE_UTF16, "", 1, 0));
        assert_eq!(caret.before(), "Oui.");
    }

    #[test]
    fn composing_then_committing_in_utf16_offsets() {
        let mut proxy = proxy(1);
        let composing = call(&mut proxy, buffer("é😀", true, 3));
        assert_eq!(composing, Some((COMPOSE, "é😀".into(), 3, 3)));
        let committed = call(&mut proxy, buffer("é😀 ", false, 4));
        assert_eq!(committed, Some((COMMIT, "é😀 ".into(), 4, 4)));
    }

    #[test]
    fn an_emptied_composition_is_reported_once() {
        let mut proxy = proxy(1);
        call(&mut proxy, buffer("a", true, 1));
        let emptied = call(&mut proxy, buffer("", false, -1));
        assert_eq!(emptied, Some((COMMIT, String::new(), 0, 0)));
        assert_eq!(call(&mut proxy, buffer("", false, 0)), None);
    }

    #[test]
    fn a_text_emptied_by_the_app_leaves_no_composition() {
        let mut proxy = proxy(1);
        call(&mut proxy, buffer("Pain", true, 4));
        // The app's button: the touch resets the buffer, then the field is emptied.
        // Android may leave the word's composing span on the emptied buffer.
        proxy.reset(2);
        assert!(proxy.text_changed());
        assert_eq!(proxy.end(buffer("", true, 0)), None);
        let typed = call(&mut proxy, buffer("R", true, 1));
        assert_eq!(typed, Some((COMPOSE, "R".into(), 1, 1)), "the word is gone");
    }

    #[test]
    fn a_batch_edit_reports_once_at_its_end() {
        let mut proxy = proxy(1);
        assert!(proxy.begin(1));
        assert_eq!(call(&mut proxy, buffer("a", false, 1)), None);
        assert!(!proxy.text_changed(), "the connection made this change");
        assert_eq!(
            proxy.end(buffer("a", false, 1)).map(|e| e.kind),
            Some(COMMIT)
        );
        assert_eq!(proxy.end(buffer("a", false, 1)), None, "one end too many");
    }

    #[test]
    fn a_change_from_a_hardware_keyboard_is_reported() {
        let mut proxy = proxy(1);
        assert!(proxy.text_changed());
        assert_eq!(
            proxy.end(buffer("q", false, 1)).map(|e| e.text),
            Some("q".into())
        );
    }

    #[test]
    fn a_new_session_refuses_the_old_connection() {
        let mut proxy = proxy(1);
        call(&mut proxy, buffer("a", true, 1));
        assert!(proxy.begin(1));
        proxy.reset(2);
        assert!(!proxy.begin(1));
        assert!(!proxy.live(1));
        assert!(!proxy.commit_is_enter(1, "\n", false));
        assert_eq!(proxy.delete_outside(1, true, (1, 0), false), None);
        assert_eq!(
            proxy.key_event(1, KEYCODE_ENTER, ACTION_DOWN, false),
            KeyPlan::Refuse
        );
        // Neither the composition nor the open edit survives.
        assert_eq!(call(&mut proxy, buffer("", false, 0)), None);
    }

    #[test]
    fn enter_follows_what_the_batch_typed() {
        let mut proxy = proxy(1);
        assert!(proxy.begin(1));
        let (typed, enter) = proxy.enter(buffer("ls", false, 2));
        assert_eq!(typed.map(|e| (e.kind, e.text)), Some((COMMIT, "ls".into())));
        assert_eq!((enter.kind, enter.text.as_str()), (ENTER, "\n"));
        // The batch is still open.
        assert_eq!(proxy.end(buffer("", false, 0)), None);
        assert!(proxy.text_changed());
    }

    #[test]
    fn enter_outside_a_batch_is_the_key_alone() {
        let (typed, enter) = proxy(1).enter(buffer("", false, 0));
        assert_eq!(typed, None);
        assert_eq!(enter.kind, ENTER);
    }

    #[test]
    fn a_committed_line_break_is_enter_unless_it_replaces_a_composition() {
        let proxy = proxy(1);
        assert!(proxy.commit_is_enter(1, "\n", false));
        assert!(!proxy.commit_is_enter(1, "\n", true));
        assert!(!proxy.commit_is_enter(1, "a\n", false));
    }

    #[test]
    fn deletion_with_an_empty_buffer_goes_to_gpui_in_the_units_asked() {
        let mut typed = proxy(1);
        let delete = |proxy: &Proxy, empty, code_points| {
            proxy
                .delete_outside(1, empty, (2, -1), code_points)
                .map(|e| (e.kind, e.start, e.end))
        };
        assert_eq!(delete(&typed, true, false), Some((DELETE_UTF16, 2, 0)));
        assert_eq!(delete(&typed, true, true), Some((DELETE_CODE_POINTS, 2, 0)));
        assert_eq!(delete(&typed, false, false), None, "the editor deletes");
        call(&mut typed, buffer("a", true, 1));
        assert_eq!(delete(&typed, true, false), None, "a composition is marked");
        assert_eq!(typed.key_down(KEYCODE_DEL, true), None);
    }

    #[test]
    fn hardware_backspace_on_an_empty_buffer_deletes_one_code_point() {
        let proxy = proxy(1);
        let event = proxy.key_down(KEYCODE_DEL, true).unwrap();
        assert_eq!(
            (event.kind, event.start, event.end),
            (DELETE_CODE_POINTS, 1, 0)
        );
        assert_eq!(proxy.key_down(KEYCODE_DEL, false), None);
        assert_eq!(proxy.key_down(KEYCODE_ENTER, true), None);
    }

    #[test]
    fn keys_sent_by_the_input_method() {
        let proxy = proxy(1);
        let plan = |key, action, shift| proxy.key_event(1, key, action, shift);
        const UP: i32 = 1;
        assert_eq!(
            plan(KEYCODE_DEL, ACTION_DOWN, false),
            KeyPlan::DeleteBackward
        );
        assert_eq!(
            plan(KEYCODE_DEL, ACTION_DOWN, true),
            KeyPlan::DeleteBackward
        );
        assert_eq!(plan(KEYCODE_ENTER, ACTION_DOWN, false), KeyPlan::PressEnter);
        assert_eq!(
            plan(KEYCODE_ENTER, ACTION_DOWN, true),
            KeyPlan::TypeLineBreak
        );
        assert_eq!(plan(KEYCODE_ENTER, UP, true), KeyPlan::Swallow);
        assert_eq!(plan(KEYCODE_DEL, UP, false), KeyPlan::Swallow);
        assert_eq!(plan(29, ACTION_DOWN, false), KeyPlan::Pass);
        assert_eq!(plan(29, UP, false), KeyPlan::Pass);
    }

    #[test]
    fn done_closes_a_field_and_is_enter_in_a_terminal() {
        let proxy = proxy(1);
        let kind = |action, options| proxy.editor_action(action, options).map(|e| e.kind);
        assert_eq!(kind(IME_ACTION_DONE, 0), Some(DONE));
        assert_eq!(kind(IME_ACTION_DONE, IME_FLAG_NO_ENTER_ACTION), None);
        assert_eq!(kind(4, 0), None, "Send is Enter");
    }
}
