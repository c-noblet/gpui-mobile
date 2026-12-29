// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * Asks Android what only answers an Activity: permissions, and the result of another
 * Activity. Android requirement: both reach an app only through an Activity subclass.
 * What is asked and what the answer means is in `request.rs`.
 */
class GpuiRequestActivity : Activity() {
    // Process death: Android restores this Activity before the one that loads the native
    // library. The request it belonged to is gone.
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

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (!orphan) nativePermissions(grantResults.isNotEmpty())
    }

    override fun onDestroy() {
        if (isFinishing && !orphan) nativeDestroyed()
        super.onDestroy()
    }

    /** Called from the thread that read the result. */
    fun gpuiFinish() = runOnUiThread { finish() }

    private external fun nativeCreated(restored: Boolean)

    private external fun nativeResult(requestCode: Int, resultCode: Int, data: Intent?)

    private external fun nativePermissions(answered: Boolean)

    private external fun nativeDestroyed()
}
