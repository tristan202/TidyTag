package dk.tidytag.mobile

import android.content.Intent
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.os.storage.StorageManager
import android.provider.Settings
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // a fetched update is installed or given up when the app starts again
    if (savedInstanceState == null) File(cacheDir, "update").deleteRecursively()
    // the page fills the window between the system bars and above the keyboard
    val root = findViewById<android.view.View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
      val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(b.left, b.top, b.right, b.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Bridge(), "TidyTagAndroid")
  }

  /** What the page (renderer/mobile.js) asks Android for. */
  inner class Bridge {
    @JavascriptInterface
    fun hasAccess(): Boolean = Environment.isExternalStorageManager()

    @JavascriptInterface
    fun askAccess() = runOnUiThread {
      val app = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName"))
      try {
        startActivity(app)
      } catch (_: android.content.ActivityNotFoundException) {
        startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
      }
    }

    /** [{name, path}]: the phone's memory and any SD card */
    @JavascriptInterface
    fun volumes(): String {
      val out = JSONArray()
      for (v in getSystemService(StorageManager::class.java).storageVolumes) {
        val dir = v.directory ?: continue
        out.put(JSONObject().put("name", v.getDescription(this@MainActivity)).put("path", dir.path))
      }
      return out.toString()
    }

    /** Music players see changed, new and moved files at once. */
    @JavascriptInterface
    fun changed(paths: String) {
      val a = JSONArray(paths)
      MediaScannerConnection.scanFile(applicationContext, Array(a.length()) { a.getString(it) }, null, null)
    }

    /** The screen stays on while files are written or measured. */
    @JavascriptInterface
    fun busy(on: Boolean) = runOnUiThread {
      if (on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    /** Dark icons in the system bars on a light page, and the bars in the page's colour. */
    @JavascriptInterface
    fun theme(light: Boolean, color: String) = runOnUiThread {
      window.decorView.setBackgroundColor(android.graphics.Color.parseColor(color))
      WindowCompat.getInsetsController(window, window.decorView).apply {
        isAppearanceLightStatusBars = light
        isAppearanceLightNavigationBars = light
      }
    }

    /** Can only do one thing: open Android's installer on <cacheDir>/update/update.apk. */
    @JavascriptInterface
    fun install(): Boolean {
      val apk = File(cacheDir, "update/update.apk")
      if (!apk.isFile) return false
      val uri = FileProvider.getUriForFile(this@MainActivity, "$packageName.update", apk)
      val i = Intent(Intent.ACTION_VIEW)
        .setDataAndType(uri, "application/vnd.android.package-archive")
        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
      runOnUiThread { startActivity(i) }
      return true
    }
  }
}
