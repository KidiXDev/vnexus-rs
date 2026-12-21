package com.kidixdev.vnexusplay.data

import android.content.Context
import androidx.core.content.edit
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import org.json.JSONObject

data class PairedEngine(val fingerprint: String, val name: String, val host: String, val port: Int)

class TrustStore(context: Context) {
    private val prefs = context.getSharedPreferences("trusted_engines", Context.MODE_PRIVATE)
    private val state = MutableStateFlow(load())

    val engines: StateFlow<List<PairedEngine>> = state.asStateFlow()

    val fingerprints: Set<String> get() = state.value.mapTo(mutableSetOf()) { it.fingerprint }

    fun add(engine: PairedEngine) {
        val value = JSONObject().put("name", engine.name).put("host", engine.host).put("port", engine.port)
        prefs.edit { putString(engine.fingerprint, value.toString()) }
        state.value = load()
    }

    fun remove(fingerprint: String) {
        prefs.edit { remove(fingerprint) }
        state.value = load()
    }

    private fun load() = prefs.all.mapNotNull { (fingerprint, value) ->
        runCatching {
            val json = JSONObject(value as String)
            PairedEngine(fingerprint, json.getString("name"), json.getString("host"), json.getInt("port"))
        }.getOrNull()
    }.sortedBy { it.name.lowercase() }
}
