// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.view.Surface
import android.view.SurfaceHolder

/** Tells Rust when the surface a player draws into comes and goes. */
class GpuiVideoSurface(private val player: Int) : SurfaceHolder.Callback {
    override fun surfaceCreated(holder: SurfaceHolder) = nativeSurface(player, holder.surface)

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {}

    override fun surfaceDestroyed(holder: SurfaceHolder) = nativeSurface(player, null)

    private external fun nativeSurface(player: Int, surface: Surface?)
}
