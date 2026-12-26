# 01: Scripts for the Key Store

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** The owner can create, import, back up, restore and send a Signing Key with one command each.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The five actions of the spec work end to end on throwaway keys in a temporary folder
- [ ] Creating a key uses RSA 4096, a long validity and a random password
- [ ] Creating or importing never overwrites an existing key
- [ ] The restore check compares the restored file byte for byte, then opens it with the password from the note
- [ ] A cut note, a wrong password and a note that is too long are refused with a clear message
- [ ] No secret appears in the output, the process list or the shell history
- [ ] Sending to GitHub shows the target repository and asks for confirmation
- [ ] The real keys are neither read nor moved in this ticket
