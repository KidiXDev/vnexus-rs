package com.kidixdev.vnexusplay

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.mutableStateOf
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import com.kidixdev.vnexusplay.ui.AppNavHost
import com.kidixdev.vnexusplay.ui.theme.VNexusPlayTheme

class MainActivity : ComponentActivity() {
    private val pendingLink = mutableStateOf<String?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) pendingLink.value = intent?.dataString
        enableEdgeToEdge()
        setContent {
            VNexusPlayTheme {
                AppNavHost(
                    pendingLink = pendingLink.value,
                    onLinkHandled = { pendingLink.value = null },
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.dataString?.let { pendingLink.value = it }
    }
}
