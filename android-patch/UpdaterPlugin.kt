package com.songxwn.cosrelight

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class InstallApkArgs {
  lateinit var path: String
}

@InvokeArg
class OpenUrlArgs {
  lateinit var url: String
}

/**
 * Native helpers for the GitHub self-updater:
 * - installApk: hand the downloaded APK to the system package installer via
 *   FileProvider (the Tauri template already declares `*.fileprovider` with a
 *   cache-path covering `cacheDir`).
 * - openUrl: open the public Release page in the system browser.
 */
@TauriPlugin
class UpdaterPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun installApk(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(InstallApkArgs::class.java)
      val file = File(args.path)
      if (!file.isFile) {
        invoke.reject("更新安装包不存在，请重新下载。")
        return
      }
      // Android 8+ requires the user to allow installing unknown apps for this app.
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !activity.packageManager.canRequestPackageInstalls()) {
        val settings = Intent(
          Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
          Uri.parse("package:${activity.packageName}")
        )
        settings.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        activity.startActivity(settings)
        invoke.reject("请在系统设置中允许 CosRelight「安装未知应用」，返回后再次点击更新即可安装")
        return
      }
      val uri = FileProvider.getUriForFile(
        activity,
        "${activity.packageName}.fileprovider",
        file
      )
      val intent = Intent(Intent.ACTION_VIEW).apply {
        setDataAndType(uri, "application/vnd.android.package-archive")
        clipData = ClipData.newUri(activity.contentResolver, "CosRelight update", uri)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
      }
      activity.startActivity(intent)
      val result = JSObject()
      result.put("launched", true)
      invoke.resolve(result)
    } catch (ex: Exception) {
      invoke.reject(ex.message ?: "无法打开系统安装器")
    }
  }

  @Command
  fun openUrl(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(OpenUrlArgs::class.java)
      val intent = Intent(Intent.ACTION_VIEW, Uri.parse(args.url))
      intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
      activity.startActivity(intent)
      invoke.resolve()
    } catch (ex: Exception) {
      invoke.reject(ex.message ?: "无法打开浏览器")
    }
  }
}
