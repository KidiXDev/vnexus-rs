package com.kidixdev.vnexusplay

import android.content.Context
import android.os.Build
import android.provider.Settings
import com.kidixdev.vnexusplay.data.DeviceIdentity
import com.kidixdev.vnexusplay.data.EngineDiscovery
import com.kidixdev.vnexusplay.data.TrustStore
import com.kidixdev.vnexusplay.xenon.ClientIdentity

class AppContainer(context: Context) {
    val trustStore = TrustStore(context)
    val discovery = EngineDiscovery(context)
    val identity: ClientIdentity by lazy { DeviceIdentity.load() }
    val deviceName: String =
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: Build.MODEL
}
