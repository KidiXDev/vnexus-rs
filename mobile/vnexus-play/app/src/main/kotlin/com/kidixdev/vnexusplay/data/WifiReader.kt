package com.kidixdev.vnexusplay.data

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.wifi.WifiInfo
import com.kidixdev.vnexusplay.stream.WifiLink

fun currentWifi(context: Context): WifiLink? {
    val connectivity = context.getSystemService(ConnectivityManager::class.java) ?: return null
    val capabilities = connectivity.getNetworkCapabilities(connectivity.activeNetwork) ?: return null
    if (!capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)) return null
    val info = capabilities.transportInfo as? WifiInfo ?: return null
    val band = when (info.frequency) {
        in 2400..2500 -> "2.4 GHz"
        in 4900..5900 -> "5 GHz"
        in 5925..7125 -> "6 GHz"
        else -> "Wi-Fi"
    }
    return WifiLink(info.linkSpeed.coerceAtLeast(0), band)
}
