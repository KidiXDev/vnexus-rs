package com.kidixdev.vnexusplay.ui

import android.net.Uri
import android.widget.Toast
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.IntOffset
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import com.kidixdev.vnexusplay.AppContainer
import com.kidixdev.vnexusplay.VNexusPlayApp
import com.kidixdev.vnexusplay.data.PairingInvite
import com.kidixdev.vnexusplay.ui.components.VNexusMotion
import com.kidixdev.vnexusplay.ui.engines.EnginesScreen
import com.kidixdev.vnexusplay.ui.stream.StreamScreen

object Routes {
    const val ENGINES = "engines"
    const val STREAM = "stream?host={host}&port={port}&name={name}&fp={fp}&pin={pin}"

    fun stream(host: String, port: Int, name: String) =
        "stream?host=${Uri.encode(host)}&port=$port&name=${Uri.encode(name)}"

    fun pair(invite: PairingInvite) =
        stream(invite.host, invite.port, invite.name) + "&fp=${invite.fingerprint}&pin=${invite.pin}"
}

@Composable
fun appContainer(): AppContainer = (LocalContext.current.applicationContext as VNexusPlayApp).container

private val enterFloatSpec = tween<Float>(VNexusMotion.PAGE_ENTER_MS, easing = VNexusMotion.EaseOutExpo)
private val exitFloatSpec = tween<Float>(VNexusMotion.PAGE_EXIT_MS, easing = VNexusMotion.EaseOutExpo)
private val enterSlideSpec = tween<IntOffset>(VNexusMotion.PAGE_ENTER_MS, easing = VNexusMotion.EaseOutExpo)
private val exitSlideSpec = tween<IntOffset>(VNexusMotion.PAGE_EXIT_MS, easing = VNexusMotion.EaseOutExpo)

@Composable
fun AppNavHost(pendingLink: String?, onLinkHandled: () -> Unit) {
    val navController = rememberNavController()
    val context = LocalContext.current
    val openPairingLink = { link: String ->
        when (val invite = PairingInvite.parse(link)) {
            null -> Toast.makeText(context, "This isn't a VNexus pairing code.", Toast.LENGTH_LONG).show()
            else -> navController.navigate(Routes.pair(invite)) { popUpTo(Routes.ENGINES) }
        }
    }
    LaunchedEffect(pendingLink) {
        pendingLink?.let(openPairingLink)
        if (pendingLink != null) onLinkHandled()
    }
    NavHost(
        navController = navController,
        startDestination = Routes.ENGINES,
        enterTransition = {
            fadeIn(enterFloatSpec) +
                slideInHorizontally(enterSlideSpec) { width -> width / 7 } +
                scaleIn(enterFloatSpec, initialScale = 0.97f)
        },
        exitTransition = {
            fadeOut(exitFloatSpec) +
                slideOutHorizontally(exitSlideSpec) { width -> -width / 14 } +
                scaleOut(exitFloatSpec, targetScale = 0.96f)
        },
        popEnterTransition = {
            fadeIn(enterFloatSpec) +
                slideInHorizontally(enterSlideSpec) { width -> -width / 14 } +
                scaleIn(enterFloatSpec, initialScale = 0.96f)
        },
        popExitTransition = {
            fadeOut(exitFloatSpec) +
                slideOutHorizontally(exitSlideSpec) { width -> width / 7 } +
                scaleOut(exitFloatSpec, targetScale = 0.97f)
        },
    ) {
        composable(Routes.ENGINES) {
            EnginesScreen(
                onConnect = { host, port, name -> navController.navigate(Routes.stream(host, port, name)) },
                onScanned = openPairingLink,
            )
        }
        composable(
            Routes.STREAM,
            arguments = listOf(
                navArgument("host") { type = NavType.StringType },
                navArgument("port") { type = NavType.IntType },
                navArgument("name") { type = NavType.StringType },
                navArgument("fp") { type = NavType.StringType; nullable = true; defaultValue = null },
                navArgument("pin") { type = NavType.StringType; nullable = true; defaultValue = null },
            ),
        ) {
            StreamScreen(onExit = { navController.popBackStack() })
        }
    }
}
