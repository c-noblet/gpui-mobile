// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.media.ImageReader

/** Tells Rust that a preview frame can be read. */
class GpuiCameraFrames(private val token: Long) : ImageReader.OnImageAvailableListener {
    override fun onImageAvailable(reader: ImageReader) = nativeFrame(token, reader)

    private external fun nativeFrame(token: Long, reader: ImageReader)
}
