//! A text field reduced to what shows the input it gets. The caret stays where
//! the keyboard puts it: there is no touch selection.

use std::ops::Range;

use gpui::{
    Autocapitalize, Bounds, Context, ElementInputHandler, Entity, EntityInputHandler, FocusHandle,
    KeyDownEvent, Pixels, Point, Role, TextInputAction, TextInputConfiguration, UTF16Selection,
    Window, canvas, div, prelude::*,
};
use gpui_pocket::KeyboardType;

use super::Log;
use crate::ui;

pub(super) struct Traits {
    pub label: &'static str,
    pub kind: KeyboardType,
    pub secure: bool,
    pub multiline: bool,
    pub action: TextInputAction,
    pub capitalize: Autocapitalize,
}

pub(super) struct Field {
    traits: &'static Traits,
    log: Entity<Log>,
    focus: FocusHandle,
    text: String,
    /// Byte ranges into `text`.
    selection: Range<usize>,
    marked: Option<Range<usize>>,
}

fn to_utf16(text: &str, byte: usize) -> usize {
    text[..byte].encode_utf16().count()
}

fn from_utf16(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (byte, character) in text.char_indices() {
        if units >= offset {
            return byte;
        }
        units = units.saturating_add(character.len_utf16());
    }
    text.len()
}

fn range_to_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    to_utf16(text, range.start)..to_utf16(text, range.end)
}

fn range_from_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    from_utf16(text, range.start)..from_utf16(text, range.end)
}

impl Field {
    pub(super) fn new(traits: &'static Traits, log: Entity<Log>, cx: &mut Context<Self>) -> Self {
        Self {
            traits,
            log,
            focus: cx.focus_handle(),
            text: String::new(),
            selection: 0..0,
            marked: None,
        }
    }

    fn record(&self, line: String, cx: &mut Context<Self>) {
        let label = self.traits.label;
        self.log.update(cx, |log, cx| {
            log.add(format!("{label}: {line}"));
            cx.notify();
        });
    }

    /// Asks for this field's keyboard, then takes the focus.
    fn activate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let traits = self.traits;
        gpui_pocket::set_keyboard_input(traits.kind, traits.secure, traits.action);
        window.focus(&self.focus, cx);
        gpui_pocket::show_keyboard_as_configured();
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        self.record(format!("key {key} {:?}", event.keystroke.key_char), cx);
        match key {
            "backspace" => self.delete_backward(cx),
            // Unhandled, Enter becomes a line break in the text.
            "enter" if !self.traits.multiline => {}
            _ => return,
        }
        cx.stop_propagation();
    }

    fn delete_backward(&mut self, cx: &mut Context<Self>) {
        let start = if self.selection.is_empty() {
            let before = &self.text[..self.selection.start];
            before.char_indices().next_back().map_or(0, |(at, _)| at)
        } else {
            self.selection.start
        };
        self.text.replace_range(start..self.selection.end, "");
        self.selection = start..start;
        self.marked = None;
        cx.notify();
    }

    /// Replaces the given range, else the marked text, else the selection.
    fn replace(&mut self, range: Option<Range<usize>>, new: &str) -> usize {
        let range = range
            .map(|range| range_from_utf16(&self.text, &range))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection.clone());
        self.text.replace_range(range.clone(), new);
        let end = range.start.saturating_add(new.len());
        self.selection = end..end;
        range.start
    }

    /// The text as drawn and as told to accessibility: a password shows dots.
    fn shown(&self) -> String {
        if self.traits.secure {
            "•".repeat(self.text.chars().count())
        } else {
            self.text.clone()
        }
    }
}

impl EntityInputHandler for Field {
    fn text_input_configuration(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> TextInputConfiguration {
        TextInputConfiguration {
            autocapitalize: self.traits.capitalize,
            ..TextInputConfiguration::default()
        }
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = range_from_utf16(&self.text, &range);
        adjusted.replace(range_to_utf16(&self.text, &range));
        Some(self.text[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: range_to_utf16(&self.text, &self.selection),
            reversed: false,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection = range_from_utf16(&self.text, &range);
        self.record(format!("select {range:?}"), cx);
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        let marked = self.marked.as_ref()?;
        Some(range_to_utf16(&self.text, marked))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record(format!("commit {text:?} at {range:?}"), cx);
        self.replace(range, text);
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.record(format!("compose {text:?}"), cx);
        let start = self.replace(range, text);
        self.marked = (!text.is_empty()).then(|| start..start.saturating_add(text.len()));
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

impl Render for Field {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let role = if self.traits.secure {
            Role::PasswordInput
        } else {
            Role::TextInput
        };
        let caret = if self.focus.is_focused(window) {
            "|"
        } else {
            ""
        };
        let shown = self.shown();
        let (view, focus) = (cx.entity(), self.focus.clone());
        let input = canvas(
            |_, _, _| (),
            move |bounds, (), painting, app| {
                painting.handle_input(&focus, ElementInputHandler::new(bounds, view), app);
            },
        );

        ui::control(role, self.traits.label)
            .track_focus(&self.focus)
            .aria_value(shown.clone())
            .on_key_down(cx.listener(Self::key))
            .on_click(cx.listener(|this, _, clicked, ctx| this.activate(clicked, ctx)))
            .relative()
            .child(format!("{}: {shown}{caret}", self.traits.label))
            .child(div().absolute().size_full().child(input.size_full()))
    }
}
