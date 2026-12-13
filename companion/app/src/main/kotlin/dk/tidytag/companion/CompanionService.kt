package dk.tidytag.companion

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import dk.tidytag.companion.core.CompanionServer
import dk.tidytag.companion.core.Discovery
import dk.tidytag.companion.core.Json
import dk.tidytag.companion.core.TokenStore
import java.io.File
import java.util.UUID

/** Runs the server while switched on; Android would stop a background server otherwise. */
class CompanionService : Service() {

    companion object {
        const val PORT = 47100
        @Volatile var server: CompanionServer? = null
            private set
        @Volatile var lastClient: String = ""
        const val STOP = "dk.tidytag.companion.STOP"
        const val MINUTE = 60_000L

        /** Minutes without requests before the server switches itself off; 0 = never. */
        fun autoOffMinutes(context: Context): Int {
            val p = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
            return if (p.getBoolean("autoOff", true)) p.getInt("autoOffMinutes", 30) else 0
        }

        fun tokens(context: Context) = TokenStore(File(context.filesDir, "tokens.txt"))

        fun deviceId(context: Context): String {
            val prefs = context.getSharedPreferences("companion", Context.MODE_PRIVATE)
            return prefs.getString("id", null) ?: UUID.randomUUID().toString().also {
                prefs.edit().putString("id", it).apply()
            }
        }
    }

    private var discovery: Discovery? = null
    private var multicastLock: WifiManager.MulticastLock? = null
    private var wifiLock: WifiManager.WifiLock? = null
    private var wakeLock: PowerManager.WakeLock? = null
    private val handler = Handler(Looper.getMainLooper())
    // each minute: switch off after long idle, and keep the notification's PC current
    private val tick = object : Runnable {
        override fun run() {
            val s = server ?: return
            val limit = autoOffMinutes(this@CompanionService)
            if (limit > 0 && System.currentTimeMillis() - s.lastUse > limit * MINUTE) {
                stopSelf()
                return
            }
            getSystemService(NotificationManager::class.java).notify(1, notification())
            handler.postDelayed(this, MINUTE)
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == STOP) {
            stopSelf()
            return START_NOT_STICKY
        }
        startForeground(1, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        if (server == null) {
            val storage = AndroidStorage(this)
            val s = CompanionServer(storage, MediaScanHooks(this, storage), PORT, tokens(this))
            s.deviceName = Build.MODEL
            s.appVersion = packageManager.getPackageInfo(packageName, 0).versionName ?: ""
            s.deviceId = deviceId(this)
            s.onPaired = { pc -> lastClient = pc }
            s.start(fi.iki.elonen.NanoHTTPD.SOCKET_READ_TIMEOUT, false)
            server = s
            // broadcasts are dropped by some Wi-Fi drivers without this lock
            multicastLock = (getSystemService(WIFI_SERVICE) as WifiManager)
                .createMulticastLock("TidyTag").apply { setReferenceCounted(false); acquire() }
            discovery = Discovery { Json.obj("name" to s.deviceName, "port" to PORT, "id" to s.deviceId, "version" to s.appVersion) }
                .also { it.start() }
            // with the screen off the phone would slow its Wi-Fi and let the CPU sleep mid-transfer;
            // held only while switched on, and the server switches off after long idle
            @Suppress("DEPRECATION") // HIGH_PERF: the lock that also holds with the screen off
            wifiLock = (getSystemService(WIFI_SERVICE) as WifiManager)
                .createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "TidyTag").apply { setReferenceCounted(false); acquire() }
            wakeLock = getSystemService(PowerManager::class.java)
                .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "TidyTag:server").apply { setReferenceCounted(false); acquire() }
            handler.postDelayed(tick, MINUTE)
        }
        return START_STICKY
    }

    override fun onDestroy() {
        handler.removeCallbacks(tick)
        wifiLock?.release()
        wakeLock?.release()
        discovery?.stop()
        server?.stop()
        server = null
        multicastLock?.release()
        super.onDestroy()
    }

    private fun notification(): Notification {
        val nm = getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel("server", getString(R.string.channel), NotificationManager.IMPORTANCE_LOW))
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        val stop = PendingIntent.getService(this, 1, Intent(this, CompanionService::class.java).setAction(STOP), PendingIntent.FLAG_IMMUTABLE)
        // the PC that used the phone last
        val last = server?.tokens?.paired()?.filter { it.lastUsed > 0 }?.maxByOrNull { it.lastUsed }
        return Notification.Builder(this, "server")
            .setContentTitle(getString(R.string.notification))
            .apply { if (last != null) setContentText(getString(R.string.last_used_by, last.name.ifEmpty { "PC" })) }
            .setSmallIcon(R.drawable.ic_launcher)
            .setContentIntent(open)
            .addAction(Notification.Action.Builder(null, getString(R.string.switch_off), stop).build())
            .setOngoing(true)
            .build()
    }
}
