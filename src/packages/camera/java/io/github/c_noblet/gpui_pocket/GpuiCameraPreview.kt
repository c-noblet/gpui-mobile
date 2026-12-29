// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.graphics.SurfaceTexture
import android.view.TextureView

/** Tells Rust when the texture the preview draws into comes and goes. */
class GpuiCameraPreview(private val camera: Int) : TextureView.SurfaceTextureListener {
    override fun onSurfaceTextureAvailable(surface: SurfaceTexture, width: Int, height: Int) =
        nativeTexture(camera, surface, true)

    override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, width: Int, height: Int) {}

    override fun onSurfaceTextureUpdated(surface: SurfaceTexture) {}

    override fun onSurfaceTextureDestroyed(surface: SurfaceTexture): Boolean {
        nativeTexture(camera, surface, false)
        return true
    }

    private external fun nativeTexture(camera: Int, texture: SurfaceTexture, available: Boolean)
}
