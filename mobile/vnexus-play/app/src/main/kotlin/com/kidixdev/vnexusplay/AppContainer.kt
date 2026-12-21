package com.kidixdev.vnexusplay

import android.content.Context
import android.os.Build
import android.provider.Settings
import com.kidixdev.vnexusplay.data.AppUpdater
import com.kidixdev.vnexusplay.data.CoverCache
import com.kidixdev.vnexusplay.data.DeviceIdentity
import com.kidixdev.vnexusplay.data.EngineDiscovery
import com.kidixdev.vnexusplay.data.RemoteImageCache
import com.kidixdev.vnexusplay.data.StreamPrefsStore
import com.kidixdev.vnexusplay.data.TrustStore
import com.kidixdev.vnexusplay.data.currentWifi
import com.kidixdev.vnexusplay.ui.companion.WalkthroughStore
import com.kidixdev.vnexusplay.xenon.ClientIdentity
import java.io.File

class AppContainer(private val context: Context) {
    val trustStore = TrustStore(context)
    val streamPrefs = StreamPrefsStore(context)
    val discovery = EngineDiscovery(context)
    val covers = CoverCache(File(context.cacheDir, "covers"))
    val remoteImages = RemoteImageCache(File(context.cacheDir, "remote_images"))
    val walkthroughs = WalkthroughStore(context)
    val updater = AppUpdater(context)
    val identity: ClientIdentity by lazy { DeviceIdentity.load() }
    val deviceName: String =
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: Build.MODEL

    fun wifi() = currentWifi(context)
}
