// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.content.Intent
import android.media.AudioManager
import android.os.Bundle
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen

/**
 * The launcher Activity. Android requirement: intents, the splash screen and `onDestroy` reach
 * an app only through an Activity subclass.
 */
class GpuiActivity : GpuiInputActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Has to run before super.onCreate. The condition is first asked at the first pre-draw,
        // when super.onCreate has loaded the native library.
        installSplashScreen().setKeepOnScreenCondition { !nativeIsInitialized() }
        volumeControlStream = AudioManager.STREAM_MUSIC
        super.onCreate(savedInstanceState)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        intent.data?.let { nativeOnDeepLink(it.toString()) }
    }

    override fun onDestroy() {
        nativeOnDestroy()
        super.onDestroy()
    }

    private external fun nativeIsInitialized(): Boolean

    private external fun nativeOnDeepLink(url: String)

    private external fun nativeOnDestroy()
}
