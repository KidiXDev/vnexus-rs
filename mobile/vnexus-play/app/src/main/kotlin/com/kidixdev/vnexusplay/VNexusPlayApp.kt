package com.kidixdev.vnexusplay

import android.app.Application

class VNexusPlayApp : Application() {
    val container by lazy { AppContainer(this) }
}
