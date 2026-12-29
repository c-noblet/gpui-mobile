// Modified by the shared fork (c-noblet/gpui-mobile).
package io.github.c_noblet.gpui_pocket;

import android.app.NativeActivity;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.text.Editable;
import android.text.InputType;
import android.text.Selection;
import android.text.TextWatcher;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.view.WindowInsets;
import android.view.accessibility.AccessibilityManager;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputConnectionWrapper;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.window.OnBackInvokedDispatcher;

/** NativeActivity with a UI-thread InputConnection for multistage IMEs. */
public class GpuiInputActivity extends NativeActivity {
    // Kinds of nativeIme events, matched in text_input.rs.
    private static final int IME_DONE = 5;
    private static final int IME_ENTER = 6;

    private InputProxy input;

    /**
     * Tells Rust whether an accessibility client (a screen reader, or UiAutomation, which
     * is what {@code uiautomator dump} and Appium use) is connected. AccessKit's Android
     * adapter never learns that one left, and GPUI rebuilds its whole accessibility tree on
     * every frame until told otherwise, so Rust stops building it when this says false.
     * AccessibilityManager's enabled state is true while a service or UiAutomation is bound.
     */
    private final AccessibilityManager.AccessibilityStateChangeListener a11yListener =
            enabled -> nativeA11yClients(enabled);

    @Override protected void onCreate(Bundle state) {
        // NativeActivity's dlopen alone does not register JNI native methods.
        try {
            String library = getPackageManager().getActivityInfo(getComponentName(),
                    PackageManager.GET_META_DATA).metaData.getString("android.app.lib_name");
            if (library != null) System.loadLibrary(library);
        } catch (PackageManager.NameNotFoundException error) {
            throw new IllegalStateException(error);
        }
        super.onCreate(state);
        trackImeInset();
        takeSystemBack();
        AccessibilityManager manager = (AccessibilityManager) getSystemService(ACCESSIBILITY_SERVICE);
        if (manager != null) manager.addAccessibilityStateChangeListener(a11yListener);
    }

    /**
     * With predictive Back (targetSdk 36, or an app that opts in) Android no longer sends
     * {@code KEYCODE_BACK} to the app, and its default callback leaves the Activity without
     * GPUI hearing of it. This callback hands Back to Rust, which calls {@link #gpuiLeave}
     * when nothing in the app takes it. An app that opts out never gets the callback run,
     * and receives the key as before.
     */
    private void takeSystemBack() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return;
        getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT, () -> nativeBack());
    }

    /** Does what Back does when the app does not take it. */
    @SuppressWarnings("deprecation")
    public void gpuiLeave() {
        runOnUiThread(() -> onBackPressed());
    }

    /**
     * Tells Rust how much of the window the soft keyboard covers. The content rect does not
     * change for it when the window is edge to edge. The insets are passed on untouched.
     * Below API 30 the keyboard has no inset type of its own, and nothing is reported.
     * A view has one such listener: an app that sets its own on the decor view replaces this
     * one, or is replaced by it, whichever comes last.
     */
    private void trackImeInset() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return;
        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            nativeImeInset(insets.getInsets(WindowInsets.Type.ime()).bottom);
            return view.onApplyWindowInsets(insets);
        });
    }

    @Override protected void onDestroy() {
        if (a11yHost != null && a11yHostLayout != null) {
            ViewTreeObserver observer = a11yHost.getViewTreeObserver();
            if (observer.isAlive()) observer.removeOnGlobalLayoutListener(a11yHostLayout);
            a11yHost = null;
            a11yHostLayout = null;
        }
        AccessibilityManager manager = (AccessibilityManager) getSystemService(ACCESSIBILITY_SERVICE);
        if (manager != null) manager.removeAccessibilityStateChangeListener(a11yListener);
        super.onDestroy();
    }

    /**
     * The leaf view NativeActivity draws its surface into: Rust attaches the accessibility
     * adapter (AccessKit) to it, so assistive technology and UiAutomator see GPUI's node
     * tree under it. The content is a stack of wrappers over that view, and the soft-keyboard
     * proxy is added after it, so child 0 is always the way down.
     */
    public View gpuiA11yHost() {
        View view = findViewById(android.R.id.content);
        if (view == null) return null;
        while (view instanceof ViewGroup && ((ViewGroup) view).getChildCount() > 0) {
            view = ((ViewGroup) view).getChildAt(0);
        }
        final View host = view;
        runOnUiThread(() -> trackA11yHostOffset(host));
        return view;
    }

    private View a11yHost;
    private ViewTreeObserver.OnGlobalLayoutListener a11yHostLayout;
    private int a11yHostX = Integer.MIN_VALUE;
    private int a11yHostY = Integer.MIN_VALUE;

    /**
     * Tells Rust where the accessibility host view sits in the window, now and after every
     * layout pass that moves it (rotation, the status bar showing or hiding). GPUI's node
     * bounds are relative to the window, but AccessKit places them relative to the host view,
     * which is laid out below the status bar when the window is not edge to edge.
     */
    private void trackA11yHostOffset(View host) {
        if (a11yHostLayout != null) return;
        a11yHost = host;
        a11yHostLayout = () -> reportA11yHostOffset(host);
        host.getViewTreeObserver().addOnGlobalLayoutListener(a11yHostLayout);
        reportA11yHostOffset(host);
    }

    private void reportA11yHostOffset(View host) {
        int[] location = new int[2];
        host.getLocationInWindow(location);
        if (location[0] == a11yHostX && location[1] == a11yHostY) return;
        a11yHostX = location[0];
        a11yHostY = location[1];
        nativeA11yHostOffset(a11yHostX, a11yHostY);
    }

    public void gpuiShowKeyboard(int keyboardType, boolean secure, int action, long session) {
        runOnUiThread(() -> {
            if (input == null) {
                input = new InputProxy();
                input.setAlpha(0f);
                input.setPadding(0, 0, 0, 0);
                addContentView(input, new ViewGroup.LayoutParams(1, 1));
            }
            input.reset(session);
            int type = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE;
            switch (keyboardType) {
                case 1: type = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS; break;
                case 2: type = InputType.TYPE_CLASS_PHONE; break;
                case 3: type = InputType.TYPE_CLASS_NUMBER; break;
                case 4: type = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI; break;
                case 5: type = InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL; break;
                // Terminal: what Termux asks for to turn autocorrect off.
                case 6: type = InputType.TYPE_CLASS_TEXT
                        | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
                        | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS; break;
            }
            input.terminal = keyboardType == 6;
            int options = EditorInfo.IME_FLAG_NO_EXTRACT_UI;
            if (action != 0) {
                type &= ~InputType.TYPE_TEXT_FLAG_MULTI_LINE;
                options |= action;
            }
            if (secure) {
                boolean number = (type & InputType.TYPE_MASK_CLASS) == InputType.TYPE_CLASS_NUMBER;
                type = number
                        ? InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_VARIATION_PASSWORD
                        : InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD
                                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
                options |= EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING;
            }
            if (input.terminal) {
                options |= EditorInfo.IME_FLAG_NO_ENTER_ACTION;
            }
            // A password variation, the terminal's included, must not make a password manager
            // offer to save the input.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                input.setImportantForAutofill(secure || input.terminal
                        ? View.IMPORTANT_FOR_AUTOFILL_NO : View.IMPORTANT_FOR_AUTOFILL_AUTO);
            }
            input.setInputType(type);
            input.setImeOptions(options);
            input.setFocusableInTouchMode(true);
            input.requestFocus();
            InputMethodManager imm = (InputMethodManager) getSystemService(INPUT_METHOD_SERVICE);
            // A proxy added and focused in this same pass has not been laid out, and the IME
            // does not treat it as the served view yet, so restarting input and showing the
            // keyboard right away are ignored: the first text field never got a keyboard on
            // some phones. Do both on the proxy's next turn of the UI loop, unless a hide (which
            // clears focus) came in first. The user tapped a text field, so ask explicitly:
            // some keyboards ignore SHOW_IMPLICIT.
            final InputProxy proxy = input;
            proxy.post(() -> {
                if (!proxy.hasFocus()) return;
                imm.restartInput(proxy);
                imm.showSoftInput(proxy, 0);
            });
        });
    }

    public void gpuiHideKeyboard(long session) {
        runOnUiThread(() -> {
            if (input == null) return;
            input.reset(session);
            InputMethodManager imm = (InputMethodManager) getSystemService(INPUT_METHOD_SERVICE);
            imm.hideSoftInputFromWindow(input.getWindowToken(), 0);
            // Up to Android 8.1, clearFocus() hands focus to the first focusable view, the proxy
            // itself, and a focused editor gets its keyboard back when the window is re-entered.
            // setFocusable(false) alone keeps the focus of a proxy that is not laid out yet.
            input.setFocusable(false);
            input.clearFocus();
        });
    }

    public void gpuiResetComposition(long session) {
        runOnUiThread(() -> {
            if (input == null) return;
            input.reset(session);
            ((InputMethodManager) getSystemService(INPUT_METHOD_SERVICE)).restartInput(input);
        });
    }

    private final class InputProxy extends EditText {
        private long session;
        private int depth;
        private boolean marked;
        private boolean terminal;

        InputProxy() {
            super(GpuiInputActivity.this);
            addTextChangedListener(new TextWatcher() {
                public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
                public void onTextChanged(CharSequence s, int start, int before, int count) {}
                public void afterTextChanged(Editable text) {
                    // Hardware keyboards edit the widget directly, outside its
                    // InputConnection. IME mutations are batched by depth below.
                    if (depth == 0) { depth++; endEdit(); }
                }
            });
        }

        @Override public boolean onKeyDown(int code, KeyEvent event) {
            if (code == KeyEvent.KEYCODE_DEL && getText().length() == 0 && !marked) {
                nativeIme(session, 3, "", 1, 0);
                return true;
            }
            return super.onKeyDown(code, event);
        }

        void reset(long nextSession) {
            depth++;
            getText().clear();
            marked = false;
            session = nextSession;
            depth = 0;
        }

        /** Sends Enter to Rust, which types the line break itself if nothing takes the key. */
        private void pressEnter() {
            // Text typed earlier in an open batch edit must reach Rust before the key.
            int batched = depth;
            if (batched > 0) {
                depth = 1;
                endEdit();
            }
            nativeIme(session, IME_ENTER, "\n", 0, 0);
            depth = batched;
        }

        private void endEdit() {
            if (--depth != 0) return;
            Editable text = getText();
            boolean composing = BaseInputConnection.getComposingSpanStart(text) >= 0;
            if (composing || marked || text.length() > 0) {
                nativeIme(session, composing ? 0 : 1, text.toString(),
                        Math.max(0, Selection.getSelectionStart(text)),
                        Math.max(0, Selection.getSelectionEnd(text)));
                marked = composing;
                if (!composing) {
                    depth++;
                    text.clear();
                    depth--;
                }
            }
        }

        @Override public InputConnection onCreateInputConnection(EditorInfo info) {
            InputConnection connection = super.onCreateInputConnection(info);
            if (connection == null) return null;
            final long connectionSession = session;
            return new InputConnectionWrapper(connection, false) {
                @Override public boolean beginBatchEdit() {
                    if (connectionSession != session) return false;
                    depth++;
                    return super.beginBatchEdit();
                }
                @Override public boolean endBatchEdit() {
                    if (connectionSession != session) return false;
                    boolean result = super.endBatchEdit();
                    if (depth > 0) endEdit();
                    return result;
                }
                @Override public boolean setComposingText(CharSequence text, int cursor) {
                    if (connectionSession != session) return false;
                    depth++;
                    try { return super.setComposingText(text, cursor); }
                    finally { endEdit(); }
                }
                @Override public boolean setComposingRegion(int start, int end) {
                    if (connectionSession != session) return false;
                    depth++;
                    try { return super.setComposingRegion(start, end); }
                    finally { endEdit(); }
                }
                @Override public boolean finishComposingText() {
                    if (connectionSession != session) return false;
                    depth++;
                    try { return super.finishComposingText(); }
                    finally { endEdit(); }
                }
                @Override public boolean commitText(CharSequence text, int cursor) {
                    if (connectionSession != session) return false;
                    // Keyboards commit Enter as a line break. One that replaces a
                    // composition is left to the editor.
                    if ("\n".contentEquals(text)
                            && BaseInputConnection.getComposingSpanStart(getText()) < 0) {
                        pressEnter();
                        return true;
                    }
                    depth++;
                    try { return super.commitText(text, cursor); }
                    finally { endEdit(); }
                }
                @Override public boolean setSelection(int start, int end) {
                    if (connectionSession != session) return false;
                    depth++;
                    try { return super.setSelection(start, end); }
                    finally { endEdit(); }
                }
                @Override public boolean deleteSurroundingText(int before, int after) {
                    if (connectionSession != session) return false;
                    if (getText().length() == 0 && !marked) {
                        nativeIme(session, 2, "", before, after);
                        return true;
                    }
                    depth++;
                    try { return super.deleteSurroundingText(before, after); }
                    finally { endEdit(); }
                }
                @Override public boolean deleteSurroundingTextInCodePoints(int before, int after) {
                    if (connectionSession != session) return false;
                    if (getText().length() == 0 && !marked) {
                        nativeIme(session, 3, "", before, after);
                        return true;
                    }
                    depth++;
                    try { return super.deleteSurroundingTextInCodePoints(before, after); }
                    finally { endEdit(); }
                }
                @Override public boolean sendKeyEvent(KeyEvent event) {
                    if (connectionSession != session) return false;
                    if (event.getKeyCode() == KeyEvent.KEYCODE_DEL) {
                        if (event.getAction() == KeyEvent.ACTION_DOWN) deleteSurroundingText(1, 0);
                        return true;
                    }
                    if (event.getKeyCode() == KeyEvent.KEYCODE_ENTER) {
                        if (event.getAction() == KeyEvent.ACTION_DOWN) {
                            finishComposingText();
                            if (event.isShiftPressed()) {
                                // A bare enter press would lose Shift and could submit.
                                depth++;
                                try { super.commitText("\n", 1); }
                                finally { endEdit(); }
                            } else {
                                pressEnter();
                            }
                        }
                        return true;
                    }
                    return super.sendKeyEvent(event);
                }
                @Override public boolean performEditorAction(int action) {
                    if (connectionSession != session) return false;
                    finishComposingText();
                    // A single-line field gets "Done" for Enter; a terminal needs the newline.
                    if (action == EditorInfo.IME_ACTION_DONE && !terminal) {
                        nativeIme(session, IME_DONE, "", 0, 0);
                    } else {
                        pressEnter();
                    }
                    return true;
                }
            };
        }
    }

    private static native void nativeIme(long session, int kind, String text, int start, int end);

    private static native void nativeImeInset(int bottom);

    private static native void nativeBack();

    private static native void nativeA11yClients(boolean connected);

    private static native void nativeA11yHostOffset(int x, int y);
}
