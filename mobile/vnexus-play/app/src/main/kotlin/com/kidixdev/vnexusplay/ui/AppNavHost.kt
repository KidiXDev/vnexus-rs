package com.kidixdev.vnexusplay.ui

import android.net.Uri
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import com.kidixdev.vnexusplay.AppContainer
import com.kidixdev.vnexusplay.VNexusPlayApp
import com.kidixdev.vnexusplay.ui.engines.EnginesScreen
import com.kidixdev.vnexusplay.ui.stream.StreamScreen

object Routes {
    const val ENGINES = "engines"
    const val STREAM = "stream?host={host}&port={port}&name={name}"

    fun stream(host: String, port: Int, name: String) =
        "stream?host=${Uri.encode(host)}&port=$port&name=${Uri.encode(name)}"
}

@Composable
fun appContainer(): AppContainer = (LocalContext.current.applicationContext as VNexusPlayApp).container

private val enterSpec = tween<Float>(300, delayMillis = 90, easing = FastOutSlowInEasing)
private val exitSpec = tween<Float>(300, easing = FastOutSlowInEasing)

@Composable
fun AppNavHost() {
    val navController = rememberNavController()
    NavHost(
        navController = navController,
        startDestination = Routes.ENGINES,
        enterTransition = { fadeIn(tween(300, delayMillis = 90)) + scaleIn(enterSpec, initialScale = 0.92f) },
        exitTransition = { fadeOut(tween(90)) + scaleOut(exitSpec, targetScale = 1.06f) },
        popEnterTransition = { fadeIn(tween(300, delayMillis = 90)) + scaleIn(enterSpec, initialScale = 1.06f) },
        popExitTransition = { fadeOut(tween(90)) + scaleOut(exitSpec, targetScale = 0.92f) },
    ) {
        composable(Routes.ENGINES) {
            EnginesScreen(onConnect = { host, port, name -> navController.navigate(Routes.stream(host, port, name)) })
        }
        composable(
            Routes.STREAM,
            arguments = listOf(
                navArgument("host") { type = NavType.StringType },
                navArgument("port") { type = NavType.IntType },
                navArgument("name") { type = NavType.StringType },
            ),
        ) {
            StreamScreen(onExit = { navController.popBackStack() })
        }
    }
}
