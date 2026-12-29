// Modified by gpui-pocket (c-noblet/gpui-pocket).
package io.github.c_noblet.gpui_pocket

import android.os.Bundle
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity

/**
 * Shows androidx's biometric prompt. Android requirement: the prompt needs a
 * `FragmentActivity` and a subclass of its callback. Rust says what to show and reads
 * the answer (`local_auth/android.rs`).
 */
class GpuiAuthActivity : FragmentActivity() {
    // Process death: restored before the Activity that loads the native library.
    private var orphan = false
    private lateinit var prompt: BiometricPrompt

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Built at every creation: that is how a recreated Activity gets the answer.
        prompt = BiometricPrompt(
            this,
            ContextCompat.getMainExecutor(this),
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                    nativeAnswered(0)
                }

                override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                    nativeAnswered(errorCode)
                }
            },
        )
        try {
            nativeCreated(savedInstanceState != null)
        } catch (error: UnsatisfiedLinkError) {
            orphan = true
            finish()
        }
    }

    override fun onDestroy() {
        if (isFinishing && !orphan) nativeDestroyed()
        super.onDestroy()
    }

    fun gpuiAuthenticate(title: String, reason: String, cancel: String) {
        prompt.authenticate(
            BiometricPrompt.PromptInfo.Builder()
                .setTitle(title)
                .setSubtitle(reason)
                .setNegativeButtonText(cancel)
                .build(),
        )
    }

    private external fun nativeCreated(restored: Boolean)

    private external fun nativeAnswered(error: Int)

    private external fun nativeDestroyed()
}
