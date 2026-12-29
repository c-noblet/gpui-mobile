// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** A button of the media notification, before Android 13 takes them from the session. */
class GpuiMediaReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        try {
            GpuiMediaCallback().nativeAction(intent.getIntExtra(ACTION, -1))
        } catch (error: UnsatisfiedLinkError) {
            // A notification left over from a process that died: there is nothing to control.
        }
    }

    private companion object {
        const val ACTION = "io.github.c_noblet.gpui_pocket.MEDIA_ACTION"
    }
}
