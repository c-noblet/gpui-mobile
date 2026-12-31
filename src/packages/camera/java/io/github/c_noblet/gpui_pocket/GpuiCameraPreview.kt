// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.graphics.SurfaceTexture
import android.view.TextureView

/** Tells Rust when the texture the preview draws into comes, changes and goes. */
class GpuiCameraPreview(private val camera: Int, private val view: TextureView) :
    TextureView.SurfaceTextureListener {
    override fun onSurfaceTextureAvailable(surface: SurfaceTexture, width: Int, height: Int) {
        nativeTexture(camera, surface, true)
        nativeTurn(camera, view)
    }

    override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, width: Int, height: Int) =
        nativeTurn(camera, view)

    // A half turn of the screen changes no size, only the next frame tells.
    override fun onSurfaceTextureUpdated(surface: SurfaceTexture) = nativeTurn(camera, view)

    override fun onSurfaceTextureDestroyed(surface: SurfaceTexture): Boolean {
        nativeTexture(camera, surface, false)
        return true
    }

    private external fun nativeTexture(camera: Int, texture: SurfaceTexture, available: Boolean)

    private external fun nativeTurn(camera: Int, view: TextureView)
}
