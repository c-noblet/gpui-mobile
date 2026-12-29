# Modified by gpui-pocket (c-noblet/gpui-pocket).
# ProGuard / R8 rules for the GPUI Pocket Android Example.
#
# Manifests, JNI and Rust name these classes and their members as strings.
-keep class io.github.c_noblet.gpui_pocket.** { *; }

# Keep NativeActivity since it is referenced by name in AndroidManifest.xml.
-keep class android.app.NativeActivity { *; }
