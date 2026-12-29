// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.location.Location
import android.location.LocationListener
import android.os.Bundle

/**
 * Hands one location update to the Rust request that waits for it. Android requirement:
 * updates reach an app through this interface only.
 */
class GpuiLocationListener(private val request: Long) : LocationListener {
    override fun onLocationChanged(location: Location) = nativeLocation(request, location)

    // Abstract before Android 11: without them the system's call crashes there.
    @Deprecated("Deprecated in Java")
    override fun onStatusChanged(provider: String?, status: Int, extras: Bundle?) = Unit

    override fun onProviderEnabled(provider: String) = Unit

    override fun onProviderDisabled(provider: String) = Unit

    private external fun nativeLocation(request: Long, location: Location)
}
