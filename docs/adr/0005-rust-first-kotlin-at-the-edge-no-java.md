---
status: accepted
---

# Rust first, Kotlin at the edge, no Java

Android requires JVM classes in a few places: an Activity, an input connection, a callback interface. Those classes are written in Kotlin, pass what they receive to Rust and decide nothing. Everything else is Rust. The 5,250 lines of Java we inherited are replaced, and reduced on the way instead of being translated line by line.

## Considered options

- **Line by line translation**: rejected, it changes the language and keeps all the code.
- **Converting a Package only when an app needs it**: rejected, the project would keep two JVM languages for an unknown time.
- **No JVM code at all**: impossible, Android cannot call Rust without those classes.

## Consequences

- Every Consumer App needs the Kotlin plugin in its Android build. The three current ones have the tooling.
- Behaviour already proven on a phone, text input above all, must be proven again.
- Apps keep the commit they lock during the conversion and migrate once at the end. A blocking bug found meanwhile is fixed on a temporary branch from that commit.
- One exception: the class inside the vendored `accesskit_android`, which is not ours and goes away with that copy.
