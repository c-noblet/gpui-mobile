// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicReference

/**
 * Starts the intent of the `file_selector` and `image_picker` packages and hands them its
 * result. Android requirement: an activity result reaches an app only through an Activity
 * subclass. The statics are how those packages' Java classes talk to it.
 */
class GpuiPickerActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Recreated while the picker is showing: its result is still to come.
        if (savedInstanceState != null) return
        val intent = sPendingIntent ?: return deliver(null)
        try {
            startActivityForResult(intent, REQUEST_CODE)
        } catch (error: Exception) {
            android.util.Log.e("GpuiPicker", "Failed to start picker intent", error)
            deliver(null)
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        val picked = data.takeIf { requestCode == REQUEST_CODE && resultCode == RESULT_OK }
        deliver(picked?.let(::uris))
    }

    @Deprecated("Deprecated in Java")
    @Suppress("DEPRECATION")
    override fun onBackPressed() {
        sResult.set(null)
        sLatch?.countDown()
        super.onBackPressed()
    }

    /** The waiting thread is gone after process death, and so is the latch. */
    private fun deliver(uris: ArrayList<String>?) {
        sResult.set(uris)
        sLatch?.countDown()
        finish()
    }

    private fun uris(data: Intent): ArrayList<String> {
        val uris = ArrayList<String>()
        val clip = data.clipData
        if (clip != null) {
            for (index in 0 until clip.itemCount) {
                clip.getItemAt(index).uri?.let { uris.add(it.toString()) }
            }
        } else {
            data.data?.let { uris.add(it.toString()) }
        }
        return uris
    }

    companion object {
        private const val REQUEST_CODE = 9001

        /** The thread that waits for the result. */
        @JvmField var sLatch: CountDownLatch? = null

        /** The picked URIs; null when cancelled. */
        @JvmField val sResult = AtomicReference<ArrayList<String>?>(null)

        /** The intent to start, set before this Activity is. */
        @JvmField var sPendingIntent: Intent? = null
    }
}
