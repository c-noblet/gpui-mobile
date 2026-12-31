// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.app.NativeActivity
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.PixelFormat
import android.os.Build
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.Selection
import android.text.SpannableString
import android.text.Spanned
import android.text.TextWatcher
import android.view.KeyEvent
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.WindowInsets
import android.view.WindowManager
import android.view.accessibility.AccessibilityManager
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputConnectionWrapper
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.window.OnBackInvokedDispatcher

/**
 * NativeActivity with a keyboard. Android requirement: an input method types into a View's
 * `InputConnection`, and Back, insets and accessibility state are callbacks of the Activity and
 * its views. Rust decides what each of them means.
 */
open class GpuiInputActivity : NativeActivity() {
    private var input: InputProxy? = null
    private var a11yHostTracked = false
    private var nativeViews = false

    // A screen reader, or UiAutomation (`uiautomator dump`, Appium), connected or left.
    private val a11yListener =
        AccessibilityManager.AccessibilityStateChangeListener { nativeA11yClients(it) }

    override fun onCreate(savedInstanceState: Bundle?) {
        // NativeActivity's dlopen alone does not register JNI native methods.
        val meta = packageManager.getActivityInfo(componentName, PackageManager.GET_META_DATA).metaData
        meta?.getString("android.app.lib_name")?.let { System.loadLibrary(it) }
        nativeViews = meta?.getBoolean("io.github.c_noblet.gpui_pocket.native_views") == true
        super.onCreate(savedInstanceState)
        if (nativeViews) drawBelowTheViews()
        trackImeInset()
        takeSystemBack()
        getSystemService(AccessibilityManager::class.java)
            ?.addAccessibilityStateChangeListener(a11yListener)
    }

    override fun onDestroy() {
        getSystemService(AccessibilityManager::class.java)
            ?.removeAccessibilityStateChangeListener(a11yListener)
        super.onDestroy()
    }

    /** Whether the app asked for native views in its manifest. */
    fun gpuiNativeViews(): Boolean = nativeViews

    // NativeActivity takes the window's surface, and Android then draws none of the window's
    // views (ViewRootImpl: "The app owns the surface, we won't draw"). So the window is given
    // back and GPUI draws into a SurfaceView behind it, whose surface NativeActivity's own
    // callbacks hand to the native code. Input stays with the native code. In the decor view,
    // the surface covers the whole window, insets included.
    private fun drawBelowTheViews() {
        window.takeSurface(null)
        window.setFormat(PixelFormat.TRANSLUCENT)
        showBehindSystemBars()
        val surface = SurfaceView(this)
        surface.holder.addCallback(this)
        (window.decorView as ViewGroup).addView(
            surface,
            0,
            ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )
    }

    // A drawn window paints its system bars over GPUI, black with a theme that does not ask
    // to draw them. They stay see-through, so GPUI's own colours show under the icons.
    @Suppress("DEPRECATION") // Android 15 ignores the colours: its bars are see-through.
    private fun showBehindSystemBars() {
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS)
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isStatusBarContrastEnforced = false
            window.isNavigationBarContrastEnforced = false
        }
    }

    // With predictive Back (targetSdk 36, or an app that opts in) Android sends no
    // KEYCODE_BACK, and its default callback would leave without GPUI hearing of it.
    private fun takeSystemBack() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        onBackInvokedDispatcher.registerOnBackInvokedCallback(
            OnBackInvokedDispatcher.PRIORITY_DEFAULT,
        ) { nativeBack() }
    }

    /** Does what Back does when the app does not take it. */
    @Suppress("DEPRECATION")
    fun gpuiLeave() {
        runOnUiThread { onBackPressed() }
    }

    // The content rect does not change for the keyboard when the window is edge to edge.
    // Below API 30 the keyboard has no inset type of its own: Rust reads the window's insets
    // again and tells the keyboard from the bars. A view has one such listener:
    // an app that sets its own on the decor view replaces this one, or is replaced by it.
    private fun trackImeInset() {
        window.decorView.setOnApplyWindowInsetsListener { view, insets ->
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                nativeImeInset(insets.getInsets(WindowInsets.Type.ime()).bottom)
            } else {
                nativeInsetsChanged()
            }
            view.onApplyWindowInsets(insets)
        }
    }

    /**
     * The leaf view NativeActivity draws into, where Rust attaches the accessibility adapter.
     * The content is a stack of wrappers over it, and the keyboard proxy comes after it, so
     * child 0 is always the way down.
     */
    fun gpuiA11yHost(): View? {
        var view = findViewById<View>(android.R.id.content) ?: return null
        while (true) view = (view as? ViewGroup)?.getChildAt(0) ?: break
        val host = view
        runOnUiThread { trackA11yHostOffset(host) }
        return host
    }

    // GPUI's bounds are relative to the window, AccessKit places them relative to the host.
    private fun trackA11yHostOffset(host: View) {
        if (a11yHostTracked) return
        a11yHostTracked = true
        val report = ViewTreeObserver.OnGlobalLayoutListener {
            val location = IntArray(2)
            host.getLocationInWindow(location)
            nativeA11yHostOffset(location[0], location[1])
        }
        host.viewTreeObserver.addOnGlobalLayoutListener(report)
        report.onGlobalLayout()
    }

    fun gpuiShowKeyboard(inputType: Int, imeOptions: Int, noAutofill: Boolean, session: Long) {
        runOnUiThread {
            val proxy = input ?: InputProxy().also {
                it.alpha = 0f
                it.setPadding(0, 0, 0, 0)
                addContentView(it, ViewGroup.LayoutParams(1, 1))
                input = it
            }
            proxy.reset(session)
            proxy.importantForAutofill =
                if (noAutofill) View.IMPORTANT_FOR_AUTOFILL_NO else View.IMPORTANT_FOR_AUTOFILL_AUTO
            // Without the capitals: Android would capitalize a hardware keyboard's letters from
            // the buffer, which is empty between two words. The input method is told of them.
            val capitals = if (inputType and InputType.TYPE_MASK_CLASS == InputType.TYPE_CLASS_TEXT) {
                InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS or
                    InputType.TYPE_TEXT_FLAG_CAP_WORDS or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            } else {
                0
            }
            proxy.inputType = inputType and capitals.inv()
            proxy.setRawInputType(inputType)
            proxy.imeOptions = imeOptions
            proxy.setFocusableInTouchMode(true)
            proxy.requestFocus()
            val keyboard = getSystemService(InputMethodManager::class.java)
            // A proxy added and focused in this same pass is not laid out, and the IME ignores
            // it: the first field got no keyboard on some phones. So ask on its next turn of
            // the UI loop, unless a hide (which clears focus) came first. Explicitly: some
            // keyboards ignore SHOW_IMPLICIT.
            proxy.post {
                if (proxy.hasFocus()) {
                    keyboard.restartInput(proxy)
                    keyboard.showSoftInput(proxy, 0)
                }
            }
        }
    }

    fun gpuiHideKeyboard(session: Long) {
        runOnUiThread {
            val proxy = input ?: return@runOnUiThread
            proxy.reset(session)
            getSystemService(InputMethodManager::class.java)
                .hideSoftInputFromWindow(proxy.windowToken, 0)
            // Up to Android 8.1, clearFocus() hands focus to the first focusable view, the proxy
            // itself, and a focused editor gets its keyboard back when the window is re-entered.
            // setFocusable(false) alone keeps the focus of a proxy that is not laid out yet.
            proxy.setFocusable(false)
            proxy.clearFocus()
        }
    }

    fun gpuiResetComposition(session: Long) {
        runOnUiThread {
            val proxy = input ?: return@runOnUiThread
            proxy.reset(session)
            getSystemService(InputMethodManager::class.java).restartInput(proxy)
        }
    }

    /** Makes the input method ask again whether a capital comes next. */
    fun gpuiRestartInput() {
        runOnUiThread {
            val proxy = input ?: return@runOnUiThread
            if (proxy.hasFocus() && proxy.isUntyped()) {
                proxy.empty()
                getSystemService(InputMethodManager::class.java).restartInput(proxy)
            }
        }
    }

    /** The editor the input method types into. What each call means is decided in ime.rs. */
    private inner class InputProxy : EditText(this@GpuiInputActivity) {
        init {
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}

                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}

                override fun afterTextChanged(s: Editable?) {
                    if (nativeTextChanged()) flush()
                }
            })
        }

        override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean = when {
            nativeKeyDown(keyCode, isUntyped()) -> {
                empty(deleted = true)
                true
            }
            // The caret has nowhere to go in an empty buffer, and the stand-in is not text.
            isUntyped() && keyCode in CARET_KEYS -> false
            else -> super.onKeyDown(keyCode, event)
        }

        // Marks the text Rust has an emptied buffer start with, which is not the field's.
        private val standIn = Any()

        /** Where what the input method typed starts. */
        private fun typedFrom() = maxOf(editableText.getSpanEnd(standIn), 0)

        fun isUntyped() = editableText.length == typedFrom()

        // The keyboard takes what it deleted off the text it remembers, and reads it again only
        // if its caret moved: after a deletion, the same stand-in comes back one dash longer or
        // shorter.
        fun empty(deleted: Boolean = false) {
            val buffer = editableText
            var before = "- ".substring(0, nativeStandIn())
            if (isUntyped()) {
                val same = buffer.toString() == before
                val longer = before.isNotEmpty() && buffer.toString() == "-$before"
                if (same && deleted && before.isNotEmpty()) {
                    before = "-$before"
                } else if (same || (longer && !deleted)) {
                    return
                }
            }
            buffer.removeSpan(standIn)
            // Android would leave the span of a dropped composition on the stand-in.
            BaseInputConnection.removeComposingSpans(buffer)
            val marked = SpannableString(before)
            marked.setSpan(standIn, 0, before.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            buffer.replace(0, buffer.length, marked)
            Selection.setSelection(buffer, before.length)
        }

        fun reset(session: Long) {
            nativeReset(session)
            empty()
        }

        private fun composing() = BaseInputConnection.getComposingSpanStart(editableText) >= 0

        /** Hands the buffer to Rust, and empties it if it was committed or holds nothing. */
        private inline fun report(to: (String, Boolean, Int, Int) -> Boolean) {
            val buffer = editableText
            val from = typedFrom()
            val start = Selection.getSelectionStart(buffer) - from
            val end = Selection.getSelectionEnd(buffer) - from
            if (to(buffer.substring(from), composing(), start, end) || isUntyped()) empty()
        }

        private fun flush() = report { text, composing, start, end ->
            nativeEndEdit(text, composing, start, end)
        }

        private fun pressEnter() = report { text, composing, start, end ->
            nativeEnter(text, composing, start, end)
        }

        private inline fun edit(session: Long, change: () -> Boolean): Boolean {
            if (!nativeBeginEdit(session)) return false
            try {
                return change()
            } finally {
                flush()
            }
        }

        override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection? {
            val connection = super.onCreateInputConnection(outAttrs) ?: return null
            val session = nativeSession()
            return object : InputConnectionWrapper(connection, false) {
                override fun beginBatchEdit(): Boolean =
                    nativeBeginEdit(session) && super.beginBatchEdit()

                override fun endBatchEdit(): Boolean {
                    if (!nativeLive(session)) return false
                    val result = super.endBatchEdit()
                    flush()
                    return result
                }

                override fun setComposingText(text: CharSequence, newCursorPosition: Int) =
                    edit(session) { super.setComposingText(text, newCursorPosition) }

                override fun setComposingRegion(start: Int, end: Int) =
                    edit(session) {
                        super.setComposingRegion(maxOf(start, typedFrom()), maxOf(end, typedFrom()))
                    }

                override fun finishComposingText() =
                    edit(session) { super.finishComposingText() }

                override fun commitText(text: CharSequence, newCursorPosition: Int): Boolean {
                    if (nativeCommitIsEnter(session, text.toString(), composing())) {
                        pressEnter()
                        return true
                    }
                    return edit(session) { super.commitText(text, newCursorPosition) }
                }

                override fun setSelection(start: Int, end: Int) =
                    edit(session) {
                        super.setSelection(maxOf(start, typedFrom()), maxOf(end, typedFrom()))
                    }

                override fun deleteSurroundingText(beforeLength: Int, afterLength: Int) =
                    nativeDeleteOutside(
                        session, isUntyped(), beforeLength, afterLength, false,
                    ).also { if (it) empty(deleted = true) } || edit(session) {
                        val typed = Selection.getSelectionStart(editableText) - typedFrom()
                        super.deleteSurroundingText(beforeLength.coerceAtMost(maxOf(typed, 0)), afterLength)
                    }

                override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int) =
                    nativeDeleteOutside(
                        session, isUntyped(), beforeLength, afterLength, true,
                    ).also { if (it) empty(deleted = true) } || edit(session) {
                        val caret = maxOf(Selection.getSelectionStart(editableText), typedFrom())
                        val typed = Character.codePointCount(editableText, typedFrom(), caret)
                        super.deleteSurroundingTextInCodePoints(beforeLength.coerceAtMost(typed), afterLength)
                    }

                // The numbers are ime.rs's KeyPlan.
                override fun sendKeyEvent(event: KeyEvent): Boolean = when (
                    nativeKeyPlan(session, event.keyCode, event.action, event.isShiftPressed)
                ) {
                    1 -> super.sendKeyEvent(event)
                    2 -> true
                    3 -> {
                        deleteSurroundingText(1, 0)
                        true
                    }
                    4 -> {
                        finishComposingText()
                        pressEnter()
                        true
                    }
                    5 -> {
                        finishComposingText()
                        edit(session) { super.commitText("\n", 1) }
                        true
                    }
                    else -> false
                }

                override fun performEditorAction(editorAction: Int): Boolean {
                    if (!nativeLive(session)) return false
                    finishComposingText()
                    if (nativeEditorAction(editorAction, imeOptions)) pressEnter() else empty()
                    return true
                }
            }
        }
    }

    private external fun nativeReset(session: Long)

    private external fun nativeSession(): Long

    private external fun nativeLive(session: Long): Boolean

    private external fun nativeBeginEdit(session: Long): Boolean

    private external fun nativeTextChanged(): Boolean

    private external fun nativeEndEdit(text: String, composing: Boolean, start: Int, end: Int): Boolean

    private external fun nativeEnter(text: String, composing: Boolean, start: Int, end: Int): Boolean

    private external fun nativeCommitIsEnter(session: Long, text: String, composing: Boolean): Boolean

    private external fun nativeDeleteOutside(
        session: Long,
        empty: Boolean,
        before: Int,
        after: Int,
        codePoints: Boolean,
    ): Boolean

    private external fun nativeKeyDown(keyCode: Int, empty: Boolean): Boolean

    private external fun nativeStandIn(): Int

    private external fun nativeKeyPlan(session: Long, keyCode: Int, action: Int, shift: Boolean): Int

    private external fun nativeEditorAction(action: Int, options: Int): Boolean

    private external fun nativeImeInset(bottom: Int)

    private external fun nativeInsetsChanged()

    private external fun nativeBack()

    private external fun nativeA11yClients(connected: Boolean)

    private external fun nativeA11yHostOffset(x: Int, y: Int)

    private companion object {
        val CARET_KEYS = setOf(
            KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN,
            KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT,
            KeyEvent.KEYCODE_MOVE_HOME, KeyEvent.KEYCODE_MOVE_END,
            KeyEvent.KEYCODE_PAGE_UP, KeyEvent.KEYCODE_PAGE_DOWN,
        )
    }
}
