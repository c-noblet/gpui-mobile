// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.hardware.camera2.CameraDevice

/** Hands what `openCamera` answers to Rust. */
class GpuiCameraDevice(private val token: Long) : CameraDevice.StateCallback() {
    override fun onOpened(camera: CameraDevice) = nativeDevice(token, camera, 0)

    override fun onDisconnected(camera: CameraDevice) = nativeDevice(token, camera, -1)

    override fun onError(camera: CameraDevice, error: Int) = nativeDevice(token, camera, error)

    private external fun nativeDevice(token: Long, camera: CameraDevice, error: Int)
}
