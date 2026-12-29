// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * GPUI's file prompt. Android requirement: an activity result reaches an app only through an
 * Activity subclass. Everything else is in `document_picker.rs`.
 */
class GpuiPathPicker : Activity() {
    // Process death: Android restores this Activity before the one that loads the native
    // library. The prompt it belonged to is gone.
    private var orphan = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        try {
            nativeCreated(savedInstanceState != null)
        } catch (error: UnsatisfiedLinkError) {
            orphan = true
            finish()
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (!orphan) nativeResult(requestCode, resultCode, data)
    }

    override fun onDestroy() {
        if (isFinishing && !orphan) nativeDestroyed()
        super.onDestroy()
    }

    /** Called from the import thread. */
    fun gpuiFinish() = runOnUiThread { finish() }

    private external fun nativeCreated(restored: Boolean)

    private external fun nativeResult(requestCode: Int, resultCode: Int, data: Intent?)

    private external fun nativeDestroyed()
}
