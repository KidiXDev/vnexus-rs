package com.kidixdev.vnexusplay.data

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.provider.Settings
import androidx.core.content.IntentCompat
import androidx.core.content.edit
import com.kidixdev.vnexusplay.VNexusPlayApp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import kotlin.coroutines.coroutineContext

private const val LATEST_RELEASE = "https://api.github.com/repos/KidiXDev/vnexus-rs/releases/latest"
private const val PROGRESS_STEP_BYTES = 256 * 1024

data class AppRelease(val version: String, val apkUrl: String, val size: Long)

sealed interface UpdateState {
    data object Idle : UpdateState
    data object UpToDate : UpdateState
    data class Available(val release: AppRelease) : UpdateState
    data class Downloading(val release: AppRelease, val downloaded: Long) : UpdateState
    data class Installing(val release: AppRelease) : UpdateState
    data class Failed(val release: AppRelease?, val message: String) : UpdateState
}

class AppUpdater(private val context: Context) {
    private val prefs = context.getSharedPreferences("updates", Context.MODE_PRIVATE)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private val mutableState = MutableStateFlow<UpdateState>(UpdateState.Idle)
    private var checkedOnLaunch = false
    private var download: Job? = null

    val state = mutableState.asStateFlow()
    val currentVersion: String = context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty()

    var autoCheck: Boolean
        get() = prefs.getBoolean("auto_check", true)
        set(value) = prefs.edit { putBoolean("auto_check", value) }

    fun checkOnLaunch() {
        if (checkedOnLaunch || !autoCheck) return
        checkedOnLaunch = true
        scope.launch {
            runCatching { latest() }.getOrNull()?.let { mutableState.value = UpdateState.Available(it) }
        }
    }

    fun check() {
        scope.launch {
            mutableState.value = try {
                latest()?.let(UpdateState::Available) ?: UpdateState.UpToDate
            } catch (error: Exception) {
                if (error is CancellationException) throw error
                UpdateState.Failed(null, "GitHub couldn't be reached.")
            }
        }
    }

    fun install(release: AppRelease) {
        if (download?.isActive == true) return
        if (!context.packageManager.canRequestPackageInstalls()) {
            context.startActivity(
                Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${context.packageName}"))
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            )
            mutableState.value = UpdateState.Failed(release, "Allow VNexus Play to install apps, then try again.")
            return
        }
        mutableState.value = UpdateState.Downloading(release, 0)
        download = scope.launch {
            try {
                withContext(Dispatchers.IO) { stage(release) }
                mutableState.value = UpdateState.Installing(release)
            } catch (error: Exception) {
                if (error is CancellationException) throw error
                mutableState.value = UpdateState.Failed(release, "The update couldn't be downloaded.")
            }
        }
    }

    fun dismiss() {
        download?.cancel()
        mutableState.value = UpdateState.Idle
    }

    fun onInstallStatus(intent: Intent) {
        val release = (state.value as? UpdateState.Installing)?.release
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION ->
                IntentCompat.getParcelableExtra(intent, Intent.EXTRA_INTENT, Intent::class.java)
                    ?.let { context.startActivity(it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
            PackageInstaller.STATUS_SUCCESS, PackageInstaller.STATUS_FAILURE_ABORTED -> mutableState.value = UpdateState.Idle
            PackageInstaller.STATUS_FAILURE_CONFLICT, PackageInstaller.STATUS_FAILURE_INCOMPATIBLE ->
                mutableState.value = UpdateState.Failed(
                    release,
                    "This update is signed differently from the installed app. Uninstall VNexus Play, then install the update.",
                )
            PackageInstaller.STATUS_FAILURE_STORAGE ->
                mutableState.value = UpdateState.Failed(release, "There isn't enough storage to install the update.")
            else -> mutableState.value = UpdateState.Failed(release, "Android couldn't install the update.")
        }
    }

    private suspend fun latest(): AppRelease? = withContext(Dispatchers.IO) {
        val json = open(LATEST_RELEASE, "application/vnd.github+json").inputStream.use { JSONObject(it.readBytes().decodeToString()) }
        val version = json.getString("tag_name").removePrefix("v")
        if (!isNewerVersion(version, currentVersion)) return@withContext null
        val assets = json.getJSONArray("assets")
        val apk = (0 until assets.length()).map(assets::getJSONObject).firstOrNull { asset ->
            asset.getString("name").let { it.startsWith("VNexus-Play-") && it.endsWith(".apk") }
        } ?: return@withContext null
        val url = apk.getString("browser_download_url").takeIf { it.startsWith("https://github.com/") } ?: return@withContext null
        AppRelease(version, url, apk.optLong("size"))
    }

    private suspend fun stage(release: AppRelease) {
        val installer = context.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
            setAppPackageName(context.packageName)
            if (release.size > 0) setSize(release.size)
        }
        val id = installer.createSession(params)
        installer.openSession(id).use { session ->
            try {
                open(release.apkUrl).inputStream.use { input ->
                    session.openWrite("base.apk", 0, release.size.takeIf { it > 0 } ?: -1).use { output ->
                        val buffer = ByteArray(64 * 1024)
                        var total = 0L
                        var reported = 0L
                        while (true) {
                            coroutineContext.ensureActive()
                            val read = input.read(buffer)
                            if (read < 0) break
                            output.write(buffer, 0, read)
                            total += read
                            if (total - reported >= PROGRESS_STEP_BYTES) {
                                reported = total
                                mutableState.value = UpdateState.Downloading(release, total)
                            }
                        }
                        session.fsync(output)
                    }
                }
                val status = Intent(context, InstallStatusReceiver::class.java)
                val pending = PendingIntent.getBroadcast(
                    context,
                    id,
                    status,
                    PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
                )
                session.commit(pending.intentSender)
            } catch (error: Throwable) {
                session.abandon()
                throw error
            }
        }
    }

    private fun open(url: String, accept: String? = null): HttpURLConnection {
        val connection = URL(url).openConnection() as HttpURLConnection
        connection.connectTimeout = 10_000
        connection.readTimeout = 30_000
        connection.setRequestProperty("User-Agent", "VNexusPlay/$currentVersion")
        accept?.let { connection.setRequestProperty("Accept", it) }
        if (connection.responseCode !in 200..299) {
            connection.disconnect()
            error("GitHub returned ${connection.responseCode}")
        }
        return connection
    }
}

class InstallStatusReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        (context.applicationContext as VNexusPlayApp).container.updater.onInstallStatus(intent)
    }
}

internal fun isNewerVersion(candidate: String, current: String): Boolean {
    val next = versionPrecedence(candidate) ?: return false
    val installed = versionPrecedence(current) ?: return false
    return compareValuesBy(next, installed, { it.first[0] }, { it.first[1] }, { it.first[2] }, { it.second }) > 0
}

private fun versionPrecedence(version: String): Pair<List<Long>, Boolean>? {
    val core = version.substringBefore('-')
    val parts = core.split('.').map { it.toLongOrNull() ?: return null }
    if (parts.size != 3) return null
    return parts to !version.contains('-')
}
