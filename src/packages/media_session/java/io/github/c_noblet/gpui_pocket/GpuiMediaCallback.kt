// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.media.session.MediaSession

/** What the system's media controls ask of the session. Rust decides what it means. */
class GpuiMediaCallback : MediaSession.Callback() {
    override fun onPlay() = nativeAction(0)

    override fun onPause() = nativeAction(1)

    override fun onStop() = nativeAction(2)

    override fun onSkipToNext() = nativeAction(3)

    override fun onSkipToPrevious() = nativeAction(4)

    override fun onSeekTo(pos: Long) = nativeSeek(pos)

    external fun nativeAction(action: Int)

    private external fun nativeSeek(positionMs: Long)
}
