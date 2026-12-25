package com.etiyar.kedimasaustu

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.widget.Toast
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

/**
 * In-app update, started only by the button on the settings screen: read the release list, download the
 * package, check its SHA-256 and hand it to Android's installer. Android asks the person to confirm and
 * refuses a package that is not signed like the installed app.
 */
object Updater {
    private const val RELEASES = "https://api.github.com/repos/etiyar/My-fellows/releases?per_page=30"
    private const val MAX_LIST = 2L * 1024 * 1024
    private const val MAX_APK = 80L * 1024 * 1024
    private const val MAX_CHARACTER = 32L * 1024 * 1024

    private val main = Handler(Looper.getMainLooper())
    private var listener: ((Boolean, String?) -> Unit)? = null
    private var busy = false
    private var label: String? = null

    /** The screen that is in front, and Android's question if it arrived while no screen was. */
    private var front: Activity? = null
    private var pending: Intent? = null

    /** The screen that shows the button. It gets the current state at once. */
    fun listen(l: (Boolean, String?) -> Unit) {
        listener = l
        l(busy, label)
    }

    /** Detaches only the screen's own listener: a second settings screen may have taken over. */
    fun unlisten(l: ((Boolean, String?) -> Unit)?) {
        if (listener === l) listener = null
    }

    fun resumed(activity: Activity) {
        front = activity
        pending?.let { activity.startActivity(it) }
        pending = null
    }

    fun paused(activity: Activity) {
        if (front === activity) front = null
    }

    /** Android blocks screens opened from the background without saying so: keep the question until then. */
    fun confirm(question: Intent) {
        val screen = front
        if (screen != null) screen.startActivity(question) else pending = question
    }

    private fun show(working: Boolean, text: String?) = main.post {
        busy = working
        label = text
        listener?.invoke(working, text)
    }

    fun start(activity: Activity, current: String) {
        if (busy) return
        val app = activity.applicationContext
        if (!app.packageManager.canRequestPackageInstalls()) {
            toast(app, Dil.t("Önce bu uygulamaya yükleme izni ver, sonra tekrar dokun"))
            try {
                activity.startActivity(
                    Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + app.packageName))
                )
            } catch (e: Exception) {
                toast(app, Dil.t("Güncellenemedi: {}", e.message))
            }
            return
        }
        busy = true
        show(true, Dil.t("Denetleniyor..."))
        Thread {
            try {
                val list = String(fetch(RELEASES, MAX_LIST) {}, Charsets.UTF_8)
                val answer = Native.checkUpdate(list, current)
                when {
                    answer == "none" -> show(false, Dil.t("Uygulama güncel"))
                    answer.startsWith("new:") -> {
                        val (version, url, sha256) = answer.removePrefix("new:").split("\n")
                        download(app, version, url, sha256)
                    }
                    else -> fail(app, answer.removePrefix("error:"))
                }
            } catch (e: Exception) {
                if (isOffline(e)) {
                    show(false, null)
                    main.post { offlineBox(app) { start(it, current) } }
                } else fail(app, e.message)
            }
        }.start()
    }

    private fun isOffline(e: Exception) =
        e is java.net.UnknownHostException || e is java.net.SocketException || e is java.net.SocketTimeoutException

    /** No way to the internet. The phone may block it for this app alone, so the box also leads to the app's settings. */
    private fun offlineBox(app: Context, again: (Activity) -> Unit) {
        val screen = front?.takeUnless { it.isFinishing || it.isDestroyed }
        if (screen == null) {
            toast(app, Dil.t("İnternete ulaşılamadı"))
            return
        }
        android.app.AlertDialog.Builder(screen)
            .setTitle(Dil.t("İnternete ulaşılamadı"))
            .setMessage(Dil.t("Bağlantını denetle. Başka uygulamalar bağlanıyorsa telefon bu uygulamanın internetini kapatmış olabilir: uygulama ayarlarında ağ iznine bak."))
            .setPositiveButton(Dil.t("Tekrar dene")) { _, _ -> again(screen) }
            .setNeutralButton(Dil.t("Uygulama ayarlarını aç")) { _, _ ->
                try {
                    screen.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + app.packageName)))
                } catch (e: Exception) {
                    toast(app, Dil.t("Güncellenemedi: {}", e.message))
                }
            }
            .setNegativeButton(Dil.t("Şimdi değil"), null)
            .show()
    }

    private fun download(app: Context, version: String, url: String, sha256: String) {
        show(true, Dil.t("İndiriliyor %{}", 0))
        val bytes = fetch(url, MAX_APK) { percent -> show(true, Dil.t("İndiriliyor %{}", percent)) }
        if (digest(bytes) != sha256) return fail(app, Dil.t("İndirilen dosya doğrulanamadı"))
        val file = File(app.cacheDir, "update.apk")
        file.writeBytes(bytes)
        try {
            install(app, file)
        } finally {
            file.delete()
        }
        show(false, Dil.t("v{} kuruluyor: ekrandaki soruyu onayla", version))
    }

    private fun digest(bytes: ByteArray) = MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

    private val loading = HashSet<String>()

    fun isLoading(key: String) = key in loading

    /**
     * Downloads the file of a character for this version of the app. [progress] and [done] run on the main thread;
     * [done] gets the checked file, or null after the person has been told what went wrong.
     */
    fun character(activity: Activity, key: String, version: String, progress: (Int) -> Unit, done: (File?) -> Unit) {
        if (!loading.add(key)) return
        val app = activity.applicationContext
        Thread {
            var file: File? = null
            var offline = false
            var problem: String? = null
            try {
                val list = String(fetch(RELEASES, MAX_LIST) {}, Charsets.UTF_8)
                val answer = Native.characterSource(list, version, key)
                if (answer.startsWith("ok:")) {
                    val (url, sha256) = answer.removePrefix("ok:").split("\n")
                    val bytes = fetch(url, MAX_CHARACTER) { percent -> main.post { progress(percent) } }
                    if (digest(bytes) == sha256) {
                        // The name of the file is the key of the character.
                        file = File(app.cacheDir, "$key.karakter").apply { writeBytes(bytes) }
                    } else problem = Dil.t("İndirilen dosya doğrulanamadı")
                } else problem = answer.removePrefix("error:")
            } catch (e: Exception) {
                if (isOffline(e)) offline = true else problem = e.message ?: e.javaClass.simpleName
            }
            main.post {
                loading.remove(key)
                done(file)
                if (offline) offlineBox(app) { character(it, key, version, progress, done) }
                problem?.let { toast(app, Dil.t("Karakter indirilemedi: {}", it)) }
            }
        }.start()
    }

    private fun install(app: Context, apk: File) {
        val installer = app.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(app.packageName)
        val id = installer.createSession(params)
        try {
            write(app, installer, id, apk)
        } catch (e: Exception) {
            installer.abandonSession(id)
            throw e
        }
    }

    private fun write(app: Context, installer: PackageInstaller, id: Int, apk: File) {
        installer.openSession(id).use { session ->
            session.openWrite("app.apk", 0, apk.length()).use { out ->
                apk.inputStream().use { it.copyTo(out) }
                session.fsync(out)
            }
            // The installer fills in the status, so the intent has to be mutable (and explicit).
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or
                (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)
            val status = PendingIntent.getBroadcast(app, id, Intent(app, UpdateReceiver::class.java), flags)
            session.commit(status.intentSender)
        }
    }

    private fun fetch(address: String, limit: Long, progress: (Int) -> Unit): ByteArray {
        val connection = URL(address).openConnection() as HttpURLConnection
        connection.connectTimeout = 15_000
        connection.readTimeout = 30_000
        connection.setRequestProperty("User-Agent", "MyFellows-Android")
        try {
            if (connection.responseCode != 200) {
                throw java.io.IOException("HTTP " + connection.responseCode)
            }
            val total = connection.contentLengthLong
            val out = java.io.ByteArrayOutputStream()
            val buffer = ByteArray(65536)
            var last = 0
            connection.inputStream.use { input ->
                while (true) {
                    val n = input.read(buffer)
                    if (n < 0) break
                    out.write(buffer, 0, n)
                    if (out.size() > limit) throw java.io.IOException(Dil.t("Dosya çok büyük"))
                    if (total > 0) {
                        val percent = (out.size() * 100L / total).toInt()
                        if (percent > last) {
                            last = percent
                            progress(percent)
                        }
                    }
                }
            }
            return out.toByteArray()
        } finally {
            connection.disconnect()
        }
    }

    fun fail(app: Context, reason: String?) {
        show(false, null)
        main.post { toast(app, Dil.t("Güncellenemedi: {}", reason)) }
    }

    private fun toast(app: Context, text: String) = Toast.makeText(app, text, Toast.LENGTH_LONG).show()
}

/** Answers of Android's package installer. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION")
                val confirm = intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT) ?: return
                Updater.confirm(confirm)
            }
            PackageInstaller.STATUS_SUCCESS -> {}
            else -> Updater.fail(context, intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE))
        }
    }
}
