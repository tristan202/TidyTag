package dk.tidytag.companion

import android.app.Activity
import android.app.AlertDialog
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.provider.Settings
import android.widget.Toast
import dk.tidytag.companion.core.Update
import org.json.JSONArray
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/**
 * Updates from TidyTag's GitHub releases: the newest TidyTag-Companion-<version>.apk above this
 * version is offered, downloaded straight into Android's installer and confirmed there. Android
 * installs it only if it is signed with the same key as the installed app.
 */
class Updater(private val activity: Activity) {
    private companion object {
        const val RELEASES = "https://api.github.com/repos/tristan202/TidyTag/releases?per_page=20"
        const val HOUR = 60 * 60 * 1000L
        var lastCheck = 0L
        var declined: String? = null // "Later": not asked again for this version until the app restarts
        var busy = false
        var waitingForPermission: String? = null // the update to install once "install unknown apps" is allowed
    }

    private val prefs = activity.getSharedPreferences("settings", Context.MODE_PRIVATE)
    var auto: Boolean
        get() = prefs.getBoolean("autoUpdate", true)
        set(v) = prefs.edit().putBoolean("autoUpdate", v).apply()

    val current: String = activity.packageManager.getPackageInfo(activity.packageName, 0).versionName ?: "0"

    /** At start and back in front: at most once an hour, quietly. */
    fun maybeCheck() {
        if (resumeAfterPermission()) return
        if (auto && System.currentTimeMillis() - lastCheck > HOUR) check(false)
    }

    /** Back from Android's "install unknown apps" setting: allowed or not, asked once. True if an update was waiting. */
    fun resumeAfterPermission(): Boolean {
        val url = waitingForPermission ?: return false
        waitingForPermission = null
        if (activity.packageManager.canRequestPackageInstalls()) install(url)
        return true
    }

    fun check(manual: Boolean) {
        if (busy) return
        busy = true
        lastCheck = System.currentTimeMillis()
        thread {
            val result = runCatching { find() }
            activity.runOnUiThread {
                busy = false
                if (activity.isFinishing) return@runOnUiThread
                result.onSuccess { found ->
                    when {
                        found != null && (manual || found.first != declined) -> offer(found.first, found.second)
                        manual -> Toast.makeText(activity, R.string.up_to_date, Toast.LENGTH_SHORT).show()
                    }
                }.onFailure { if (manual) failed(it) }
            }
        }
    }

    private fun find(): Pair<String, String>? {
        val c = URL(RELEASES).openConnection() as HttpURLConnection
        c.setRequestProperty("Accept", "application/vnd.github+json")
        c.setRequestProperty("User-Agent", "TidyTag-Companion")
        c.connectTimeout = 15_000
        c.readTimeout = 15_000
        try {
            if (c.responseCode != 200) error("GitHub ${c.responseCode}")
            val releases = JSONArray(c.inputStream.bufferedReader().readText())
            val assets = mutableListOf<Pair<String, String>>()
            for (i in 0 until releases.length()) {
                val r = releases.getJSONObject(i)
                if (r.optBoolean("draft") || r.optBoolean("prerelease")) continue
                val a = r.optJSONArray("assets") ?: continue
                for (j in 0 until a.length()) a.getJSONObject(j).let { assets += it.optString("name") to it.optString("browser_download_url") }
            }
            return Update.pick(assets, current)
        } finally {
            c.disconnect()
        }
    }

    private fun offer(version: String, url: String) {
        AlertDialog.Builder(activity)
            .setTitle(activity.getString(R.string.update_ready, version))
            .setNegativeButton(R.string.later) { _, _ -> declined = version }
            .setPositiveButton(R.string.update_now) { _, _ -> install(url) }
            .setOnCancelListener { declined = version }
            .show()
    }

    private fun failed(e: Throwable) {
        AlertDialog.Builder(activity)
            .setMessage(activity.getString(R.string.update_failed, e.message ?: e.javaClass.simpleName))
            .setPositiveButton(android.R.string.ok, null)
            .show()
    }

    private fun install(url: String) {
        if (!activity.packageManager.canRequestPackageInstalls()) {
            // the first time: Android's own setting, then on to the download when the app is back in front
            waitingForPermission = url
            activity.startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${activity.packageName}")))
            return
        }
        val progress = AlertDialog.Builder(activity)
            .setMessage(activity.getString(R.string.downloading, 0))
            .setCancelable(false)
            .show()
        busy = true
        thread {
            val installer = activity.packageManager.packageInstaller
            var id = -1
            val r = runCatching {
                // only TidyTag's own release files; GitHub redirects them to its download host (https)
                require(url.startsWith(Update.DOWNLOADS)) { url }
                val c = URL(url).openConnection() as HttpURLConnection
                c.setRequestProperty("User-Agent", "TidyTag-Companion")
                c.connectTimeout = 15_000
                c.readTimeout = 30_000
                try {
                    if (c.responseCode != 200) error("GitHub ${c.responseCode}")
                    val total = c.contentLengthLong
                    val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
                        .apply { setAppPackageName(activity.packageName) }
                    id = installer.createSession(params)
                    installer.openSession(id).use { s ->
                        s.openWrite("update.apk", 0, total).use { out ->
                            c.inputStream.use { inp ->
                                val buf = ByteArray(64 * 1024)
                                var done = 0L
                                var shown = 0
                                while (true) {
                                    val n = inp.read(buf)
                                    if (n < 0) break
                                    out.write(buf, 0, n)
                                    done += n
                                    val pct = if (total > 0) (done * 100 / total).toInt() else 0
                                    if (pct != shown) {
                                        shown = pct
                                        activity.runOnUiThread { progress.setMessage(activity.getString(R.string.downloading, pct)) }
                                    }
                                }
                            }
                            s.fsync(out)
                        }
                        val done = Intent(activity, InstallResult::class.java)
                        // mutable: the installer adds the status and its confirmation screen to it
                        val pi = PendingIntent.getBroadcast(activity, id, done,
                            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE)
                        s.commit(pi.intentSender)
                    }
                } finally {
                    c.disconnect()
                }
            }
            if (r.isFailure && id >= 0) runCatching { installer.abandonSession(id) }
            activity.runOnUiThread {
                busy = false
                progress.dismiss()
                r.exceptionOrNull()?.let { if (!activity.isFinishing) failed(it) }
            }
        }
    }
}

/** The installer's answer: shows Android's "update this app?" screen, or why it failed. */
class InstallResult : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION") // the typed form needs Android 13; the app runs from 11
                val confirm = intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT) ?: return
                context.startActivity(confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
            PackageInstaller.STATUS_SUCCESS, PackageInstaller.STATUS_FAILURE_ABORTED -> {} // done, or the user said no
            else -> Toast.makeText(context, context.getString(R.string.update_failed,
                intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "?"), Toast.LENGTH_LONG).show()
        }
    }
}
