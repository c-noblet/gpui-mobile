# 15: Markdown in Pocket UI

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** An app shows a Markdown text: headings, lists, emphasis, code, links and tables, with text that can be selected.

**Blocked by:** 06

**Status:** ready-for-agent

- [ ] A prototype first, with a real Cap lesson: the owner accepts how it looks before the rest
- [ ] No gpui-kit code or dependency. The parser is an existing crate with an allowed licence
- [ ] Untrusted text is safe: links limited to the allowed schemes, no HTML, no remote image without the app's consent, very long or deeply nested text does not block the app
- [ ] TalkBack reads headings, lists and links as such
- [ ] Ready once the gallery shows a real lesson with it on a phone
