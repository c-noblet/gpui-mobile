//! Automatic capitalization. A soft keyboard decides it from the text before the
//! caret, but both platforms give it a composition buffer that is emptied at each
//! commit. So the answer is worked out here, from GPUI's own text.

use gpui::{Autocapitalize, PlatformInputHandler};

/// How much text before the caret is looked at, in UTF-16 units.
const LOOK_BACK: usize = 200;

/// What a field may have of what it asks: only plain text is capitalized.
pub(crate) fn allowed(
    keyboard_type: crate::KeyboardType,
    secure: bool,
    asked: Autocapitalize,
) -> Autocapitalize {
    if secure || keyboard_type != crate::KeyboardType::Default {
        Autocapitalize::None
    } else {
        asked
    }
}

/// Whether the next letter is a capital after `before`, by the rule of Android's
/// `TextUtils.getCapsMode`: a sentence starts with the text or a line, or after a
/// full stop, a question or an exclamation mark followed by a space. The stop that
/// ends an abbreviation with stops inside, as in "e.g.", starts none.
pub(crate) fn applies(rule: Autocapitalize, before: &str) -> bool {
    match rule {
        Autocapitalize::None => return false,
        Autocapitalize::Characters => return true,
        Autocapitalize::Words | Autocapitalize::Sentences => {}
    }
    let start = before.trim_end_matches(|c| is_opening(c) || is_space(c));
    if start.is_empty() || start.ends_with('\n') {
        return true;
    }
    if !before[start.len()..].contains(is_space) {
        return false;
    }
    if rule == Autocapitalize::Words {
        return true;
    }
    let mut ending = start
        .trim_end_matches(|c| is_closing(c) || is_space(c))
        .chars()
        .rev();
    match ending.next() {
        Some('?' | '!') => true,
        Some('.') => ending.find(|character| !character.is_alphabetic()) != Some('.'),
        _ => false,
    }
}

/// What to show a keyboard before its caret instead of GPUI's text: something after
/// which it makes the same choice, without a word. Shown a word, it may compose it
/// again as if it were in the buffer, and the word would double. A dash, because Gboard starts a word after a comma.
#[cfg(any(target_os = "android", test))]
pub(crate) fn stand_in(rule: Autocapitalize, before: &str) -> &'static str {
    if applies(rule, before) {
        ""
    } else if before.ends_with(is_space) {
        "- "
    } else {
        "-"
    }
}

fn is_opening(character: char) -> bool {
    matches!(
        character,
        '"' | '\'' | '(' | '[' | '{' | '¿' | '¡' | '«' | '‹' | '“' | '‘' | '„' | '‚'
    )
}

fn is_closing(character: char) -> bool {
    matches!(
        character,
        '"' | '\'' | ')' | ']' | '}' | '»' | '›' | '”' | '’'
    )
}

/// The spaces of a line, with the unbreakable ones French puts before "!" and "»".
fn is_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\u{a0}' | '\u{202f}')
}

/// The end of the text before the caret, without what is being composed, and whether
/// some text is selected. `None` without a caret.
pub(crate) fn text_before_caret(handler: &mut PlatformInputHandler) -> Option<(String, bool)> {
    let selection = handler.selected_text_range(true)?.range;
    let end = handler
        .marked_text_range()
        .map_or(selection.start, |marked| marked.start);
    let start = end.saturating_sub(LOOK_BACK);
    let text = if end == 0 {
        String::new()
    } else {
        handler.text_for_range(start..end, &mut None)?
    };
    Some((text, !selection.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KeyboardType;

    #[test]
    fn a_sentence_starts_with_the_text_a_line_or_after_a_stop() {
        let capital = |before| applies(Autocapitalize::Sentences, before);
        for before in [
            "",
            "  ",
            "Pain\n",
            "Pain.\n ",
            "Oui. ",
            "Oui ! ",
            "Oui\u{a0}? ",
            "(Oui.) ",
            "Oui.» ",
            "Oui. «",
            "Oui. « ",
            "«\u{a0}Oui\u{a0}!\u{a0}» ",
            "Le 3. ",
            "\"",
        ] {
            assert!(capital(before), "{before:?}");
        }
        for before in [
            "a", "Pain", "Pain ", "Pain et ", "Pain, ", "Oui.", "Oui?", "e.g. ", "l'", "Riz (",
            "1.", "…et ",
        ] {
            assert!(!capital(before), "{before:?}");
        }
    }

    #[test]
    fn words_characters_and_none() {
        let words = |before| applies(Autocapitalize::Words, before);
        assert!(words("") && words("Jean ") && words("Jean ("));
        assert!(!words("Jean") && !words("Jean-") && !words("O'"));
        assert!(applies(Autocapitalize::Characters, "AB"));
        assert!(!applies(Autocapitalize::None, ""));
    }

    #[test]
    fn the_stand_in_leads_to_the_same_choice() {
        use Autocapitalize::{Characters, None, Sentences, Words};
        for before in [
            "", "Pain", "Pain ", "Pain. ", "Pain.", "e.g. ", "Pain\n", "l'",
        ] {
            for rule in [None, Words, Sentences, Characters] {
                let shown = stand_in(rule, before);
                assert_eq!(applies(rule, shown), applies(rule, before), "{before:?}");
                assert!(!shown.contains(char::is_alphanumeric));
            }
        }
    }

    #[test]
    fn only_plain_text_is_capitalized() {
        let asked = Autocapitalize::Sentences;
        assert_eq!(allowed(KeyboardType::Default, false, asked), asked);
        assert_eq!(
            allowed(KeyboardType::Default, true, asked),
            Autocapitalize::None
        );
        for kind in [
            KeyboardType::EmailAddress,
            KeyboardType::Phone,
            KeyboardType::NumberPad,
            KeyboardType::URL,
            KeyboardType::Decimal,
            KeyboardType::Terminal,
        ] {
            assert_eq!(allowed(kind, false, asked), Autocapitalize::None);
        }
    }
}
