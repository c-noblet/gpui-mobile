// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle

/**
 * Asks Android what only answers an Activity: permissions, and the result of another
 * Activity. Android requirement: both reach an app only through an Activity subclass.
 * What is asked and what the answer means is in `request.rs`.
 */
class GpuiRequestActivity : Activity() {
    // The native library could not be loaded: nothing can be done for the request.
    private var orphan = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        try {
            if (savedInstanceState != null) loadAppLibrary()
            nativeCreated(savedInstanceState != null)
        } catch (error: UnsatisfiedLinkError) {
            orphan = true
            finish()
        }
    }

    // Android requirement: after process death this Activity can be restored, and get its
    // result, before the one that loads the native library exists.
    private fun loadAppLibrary() {
        val launcher = packageManager.getLaunchIntentForPackage(packageName)?.component ?: return
        val meta = packageManager.getActivityInfo(launcher, PackageManager.GET_META_DATA).metaData
        System.loadLibrary(meta?.getString("android.app.lib_name") ?: return)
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
