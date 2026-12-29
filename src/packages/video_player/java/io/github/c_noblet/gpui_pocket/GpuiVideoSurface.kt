// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.graphics.SurfaceTexture
import android.view.Surface
import android.view.TextureView

/** Tells Rust when the surface a player draws into comes and goes. */
class GpuiVideoSurface(private val player: Int) : TextureView.SurfaceTextureListener {
    private var surface: Surface? = null

    override fun onSurfaceTextureAvailable(texture: SurfaceTexture, width: Int, height: Int) {
        surface = Surface(texture)
        nativeSurface(player, surface)
    }

    override fun onSurfaceTextureSizeChanged(texture: SurfaceTexture, width: Int, height: Int) {}

    override fun onSurfaceTextureUpdated(texture: SurfaceTexture) {}

    override fun onSurfaceTextureDestroyed(texture: SurfaceTexture): Boolean {
        nativeSurface(player, null)
        surface?.release()
        surface = null
        return true
    }

    private external fun nativeSurface(player: Int, surface: Surface?)
}
