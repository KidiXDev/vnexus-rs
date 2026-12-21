package com.kidixdev.vnexusplay

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import com.kidixdev.vnexusplay.ui.AppNavHost
import com.kidixdev.vnexusplay.ui.theme.VNexusPlayTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            VNexusPlayTheme {
                AppNavHost()
            }
        }
    }
}
