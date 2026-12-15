package io.github.lucywolf.apkupdate

import android.app.Activity
import android.content.Intent
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.File
import java.net.HttpURLConnection
import java.net.URL

class ApkFileProvider : FileProvider()

@InvokeArg
class InstallArgs {
    lateinit var url: String
}

@TauriPlugin
class ApkUpdatePlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun install(invoke: Invoke) {
        val args = invoke.parseArgs(InstallArgs::class.java)
        // Laden im Hintergrund, sonst friert die Oberfläche ein
        Thread {
            try {
                val dir = File(activity.cacheDir, "update").apply { mkdirs() }
                val file = File(dir, "update.apk")
                // GitHub leitet auf einen anderen https-Host um; das folgt HttpURLConnection selbst
                val conn = URL(args.url).openConnection() as HttpURLConnection
                conn.instanceFollowRedirects = true
                conn.connectTimeout = 15000
                conn.readTimeout = 30000
                if (conn.responseCode != 200) throw Exception("Download: HTTP " + conn.responseCode)
                conn.inputStream.use { input -> file.outputStream().use { input.copyTo(it) } }
                conn.disconnect()

                val uri = FileProvider.getUriForFile(activity, activity.packageName + ".apkupdate", file)
                val intent = Intent(Intent.ACTION_VIEW)
                    .setDataAndType(uri, "application/vnd.android.package-archive")
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
                activity.runOnUiThread {
                    try {
                        activity.startActivity(intent)
                        invoke.resolve()
                    } catch (e: Exception) {
                        invoke.reject("Installationsfenster: " + e.message)
                    }
                }
            } catch (e: Exception) {
                invoke.reject(e.message ?: e.toString())
            }
        }.start()
    }
}
