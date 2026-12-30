// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.app.NativeActivity
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.PixelFormat
import android.os.Build
import android.os.Bundle
import android.text.Editable
import android.text.Selection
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
            proxy.inputType = inputType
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

        override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean =
            nativeKeyDown(keyCode, editableText.isEmpty()) || super.onKeyDown(keyCode, event)

        fun reset(session: Long) {
            nativeReset(session)
            editableText.clear()
        }

        private fun composing() = BaseInputConnection.getComposingSpanStart(editableText) >= 0

        /** Hands the buffer to Rust, and empties it if Rust says it was committed. */
        private inline fun report(to: (String, Boolean, Int, Int) -> Boolean) {
            val buffer = editableText
            val start = Selection.getSelectionStart(buffer)
            val end = Selection.getSelectionEnd(buffer)
            if (to(buffer.toString(), composing(), start, end)) buffer.clear()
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
                    edit(session) { super.setComposingRegion(start, end) }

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
                    edit(session) { super.setSelection(start, end) }

                override fun deleteSurroundingText(beforeLength: Int, afterLength: Int) =
                    nativeDeleteOutside(
                        session, editableText.isEmpty(), beforeLength, afterLength, false,
                    ) || edit(session) {
                        super.deleteSurroundingText(beforeLength, afterLength)
                    }

                override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int) =
                    nativeDeleteOutside(
                        session, editableText.isEmpty(), beforeLength, afterLength, true,
                    ) || edit(session) {
                        super.deleteSurroundingTextInCodePoints(beforeLength, afterLength)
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
                    if (nativeEditorAction(editorAction, imeOptions)) pressEnter()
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

    private external fun nativeKeyPlan(session: Long, keyCode: Int, action: Int, shift: Boolean): Int

    private external fun nativeEditorAction(action: Int, options: Int): Boolean

    private external fun nativeImeInset(bottom: Int)

    private external fun nativeInsetsChanged()

    private external fun nativeBack()

    private external fun nativeA11yClients(connected: Boolean)

    private external fun nativeA11yHostOffset(x: Int, y: Int)
}
