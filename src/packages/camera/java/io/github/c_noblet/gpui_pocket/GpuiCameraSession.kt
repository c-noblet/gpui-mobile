// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.hardware.camera2.CameraCaptureSession

/** Hands a new capture session, or its failure, to Rust. */
class GpuiCameraSession(private val token: Long) : CameraCaptureSession.StateCallback() {
    override fun onConfigured(session: CameraCaptureSession) = nativeSession(token, session, true)

    override fun onConfigureFailed(session: CameraCaptureSession) = nativeSession(token, session, false)

    private external fun nativeSession(token: Long, session: CameraCaptureSession, configured: Boolean)
}
