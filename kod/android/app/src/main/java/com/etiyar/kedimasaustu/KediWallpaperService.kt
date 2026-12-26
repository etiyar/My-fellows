package com.etiyar.kedimasaustu

import android.app.WallpaperManager
import android.content.Intent
import android.content.IntentFilter
import android.content.SharedPreferences
import android.os.BatteryManager
import java.util.Calendar
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Rect
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.service.wallpaper.WallpaperService
import android.util.Log
import android.view.MotionEvent
import android.view.SurfaceHolder
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.max
import kotlin.math.min

class KediWallpaperService : WallpaperService() {

    override fun onCreateEngine(): Engine = KediEngine()

    private inner class KediEngine : Engine() {
        private val handler = Handler(Looper.getMainLooper())
        private lateinit var prefs: Prefs

        private var handle = 0L
        private var screenW = 0
        private var screenH = 0
        private var stripH = 0
        /** Şeridin ekran altından uzaklığı (px); motorun dokunma eşlemesiyle aynı değer. */
        private var marginPx = 0
        private var strip: Bitmap? = null
        private var buffer: ByteBuffer? = null

        private var bgBitmap: Bitmap? = null
        private var bgColor = Prefs.VARSAYILAN_RENK

        private var visible = false
        private var wakeUntil = 0L
        private var lastShakeMs = 0L
        private var lastShakeHit = 0L
        private var lastScrollMs = 0L
        private var lastOffsetX = -1f
        private var sensorOn = false
        private var hiddenAt = 0L
        private var tuy: Tuy? = null
        private var efekt: Efekt? = null
        private var tuyDurum = -1L to -1L
        private var sonDokunmaMs = 0L
        private var sonDokunmaX = 0f
        private var sonDokunmaY = 0f
        private var testYazisi = ""
        private val testBoya = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG).apply {
            color = android.graphics.Color.WHITE
            textSize = 36f
            setShadowLayer(4f, 0f, 0f, android.graphics.Color.BLACK)
        }

        private val shakeListener = object : android.hardware.SensorEventListener {
            override fun onSensorChanged(e: android.hardware.SensorEvent) {
                if (!prefs.featGestures) return
                val g = Math.sqrt((e.values[0] * e.values[0] + e.values[1] * e.values[1] + e.values[2] * e.values[2]).toDouble()) / 9.81
                if (g < 2.6) return
                val now = SystemClock.uptimeMillis()
                // Iki guclu sarsinti 700 ms icinde, ardindan 5 saniye bekleme.
                if (now - lastShakeMs < 5_000) return
                if (now - lastShakeHit < 700 && now - lastShakeHit > 80) {
                    lastShakeMs = now
                    val h = handle
                    if (h != 0L) {
                        try {
                            Native.shake(h)
                            calmFrames = 0
                            handler.removeCallbacks(tick)
                            lastTick = now
                            handler.post(tick)
                        } catch (t: Throwable) {
                            Log.e(TAG, "shake hatasi", t)
                        }
                    }
                }
                lastShakeHit = now
            }

            override fun onAccuracyChanged(sensor: android.hardware.Sensor?, accuracy: Int) {}
        }

        private fun sensoruAyarla(ac: Boolean) {
            val sm = this@KediWallpaperService.getSystemService(android.content.Context.SENSOR_SERVICE) as? android.hardware.SensorManager ?: return
            if (ac && !sensorOn && prefs.featGestures) {
                val a = sm.getDefaultSensor(android.hardware.Sensor.TYPE_ACCELEROMETER) ?: return
                sensorOn = sm.registerListener(shakeListener, a, android.hardware.SensorManager.SENSOR_DELAY_UI)
            } else if (!ac && sensorOn) {
                sm.unregisterListener(shakeListener)
                sensorOn = false
            }
        }

        override fun onOffsetsChanged(xOffset: Float, yOffset: Float, xStep: Float, yStep: Float, xPixels: Int, yPixels: Int) {
            super.onOffsetsChanged(xOffset, yOffset, xStep, yStep, xPixels, yPixels)
            if (lastOffsetX < 0f) {
                lastOffsetX = xOffset
                return
            }
            val moved = Math.abs(xOffset - lastOffsetX) > 0.02f
            lastOffsetX = xOffset
            val now = SystemClock.uptimeMillis()
            if (moved && prefs.featGestures && visible && now - lastScrollMs > 1_500) {
                lastScrollMs = now
                val h = handle
                if (h != 0L) {
                    try {
                        Native.scrolled(h)
                        calmFrames = 0
                    } catch (t: Throwable) {
                        Log.e(TAG, "scrolled hatasi", t)
                    }
                }
            }
        }
        private var calmFrames = 0
        private var lowBattery = false

        /** Durgun modda (canli mod kapali ya da pil cok az) dongu calismaz; dokununca kisa sure canlanir. */
        private fun keepRunning(now: Long): Boolean {
            val durgun = !prefs.liveMode || lowBattery
            return !durgun || now < wakeUntil
        }

        private fun nextDelay(): Long {
            if (!prefs.smartFps) return FRAME_MS
            val pm = this@KediWallpaperService.getSystemService(android.content.Context.POWER_SERVICE) as? android.os.PowerManager
            if (pm != null && pm.isPowerSaveMode) return FRAME_MS_YAVAS
            return if (calmFrames > 12) FRAME_MS_YAVAS else FRAME_MS
        }
        private var needRedraw = true
        private var lastTick = 0L
        private var surfaceReady = false

        private val prefListener =
            SharedPreferences.OnSharedPreferenceChangeListener { _, _ ->
                handler.post { rebuild() }
            }

        private val tick = object : Runnable {
            override fun run() {
                if (!visible) return
                val now = SystemClock.uptimeMillis()
                val dt = min(max(now - lastTick, 0L), 250L).toInt()
                lastTick = now
                frame(dt)
                if (visible && keepRunning(SystemClock.uptimeMillis())) {
                    // Hedef "kare baslangici + adim": cizim suresi araya eklenmez.
                    handler.postDelayed(this, max(1L, now + nextDelay() - SystemClock.uptimeMillis()))
                }
            }
        }

        override fun onCreate(surfaceHolder: SurfaceHolder) {
            super.onCreate(surfaceHolder)
            prefs = Prefs(this@KediWallpaperService)
            setTouchEventsEnabled(true)
            val f = IntentFilter().apply {
                addAction(Intent.ACTION_POWER_CONNECTED)
                addAction(Intent.ACTION_POWER_DISCONNECTED)
            }
            try {
                if (android.os.Build.VERSION.SDK_INT >= 33) {
                    this@KediWallpaperService.registerReceiver(powerReceiver, f, android.content.Context.RECEIVER_NOT_EXPORTED)
                } else {
                    this@KediWallpaperService.registerReceiver(powerReceiver, f)
                }
            } catch (e: Throwable) {
                Log.e(TAG, "Sarj dinleyicisi kurulamadi", e)
            }
            prefs.sp.registerOnSharedPreferenceChangeListener(prefListener)
        }

        override fun onSurfaceCreated(holder: SurfaceHolder) {
            super.onSurfaceCreated(holder)
            surfaceReady = true
        }

        override fun onSurfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
            super.onSurfaceChanged(holder, format, width, height)
            surfaceReady = true
            if (width != screenW || height != screenH || handle == 0L) {
                screenW = width
                screenH = height
                rebuild()
            } else {
                needRedraw = true
                if (visible) frame(0)
            }
        }

        override fun onSurfaceDestroyed(holder: SurfaceHolder) {
            surfaceReady = false
            handler.removeCallbacks(tick)
            releaseNative()
            super.onSurfaceDestroyed(holder)
        }

        override fun onVisibilityChanged(visible: Boolean) {
            this.visible = visible
            handler.removeCallbacks(tick)
            sensoruAyarla(visible)
            if (visible) {
                lastTick = SystemClock.uptimeMillis()
                needRedraw = true
                envLeftMs = 0
                val h = handle
                if (h != 0L && prefs.featGreet && hiddenAt != 0L && SystemClock.elapsedRealtime() - hiddenAt >= KARSILAMA_ARASI_MS) {
                    try {
                        Native.welcome(h)
                    } catch (t: Throwable) {
                        Log.e(TAG, "welcome hatasi", t)
                    }
                }
                hiddenAt = 0L
                handler.post(tick)
            } else if (hiddenAt == 0L) {
                hiddenAt = SystemClock.elapsedRealtime()
            }
        }

        override fun onTouchEvent(event: MotionEvent) {
            if (event.actionMasked == MotionEvent.ACTION_DOWN) {
                sonDokunmaMs = SystemClock.uptimeMillis()
                sonDokunmaX = event.x
                sonDokunmaY = event.y
                sendTouch(event.x, event.y)
            }
            super.onTouchEvent(event)
        }

        override fun onCommand(
            action: String?,
            x: Int,
            y: Int,
            z: Int,
            extras: Bundle?,
            resultRequested: Boolean,
        ): Bundle? {
            if (action == WallpaperManager.COMMAND_TAP || action == "android.wallpaper.tap") {
                // Ana ekran uygulaması aynı dokunuşu bir de komut olarak yollar; ikinci kez işlenmez.
                val ayni = SystemClock.uptimeMillis() - sonDokunmaMs < 1000 &&
                    Math.abs(x - sonDokunmaX) < 64 && Math.abs(y - sonDokunmaY) < 64
                if (!ayni) sendTouch(x.toFloat(), y.toFloat())
            }
            return super.onCommand(action, x, y, z, extras, resultRequested)
        }

        override fun onDestroy() {
            handler.removeCallbacksAndMessages(null)
            sensoruAyarla(false)
            try {
                this@KediWallpaperService.unregisterReceiver(powerReceiver)
            } catch (e: Throwable) {
            }
            try {
                prefs.sp.unregisterOnSharedPreferenceChangeListener(prefListener)
            } catch (e: Throwable) {
                Log.w(TAG, "Dinleyici kaldirilamadi", e)
            }
            releaseNative()
            bgBitmap = null
            super.onDestroy()
        }

        private fun sendTouch(x: Float, y: Float) {
            val h = handle
            if (h == 0L) return
            val durgun = !prefs.liveMode || lowBattery
            if (durgun && prefs.tapWake && visible) {
                val now = SystemClock.uptimeMillis()
                val calisiyor = now < wakeUntil
                wakeUntil = now + DOKUNUNCA_CANLI_MS
                if (!calisiyor) {
                    handler.removeCallbacks(tick)
                    lastTick = now
                    handler.post(tick)
                }
            }
            calmFrames = 0
            try {
                if (Native.touch(h, x, y) && prefs.featPurr && !isPreview) mirla()
            } catch (e: Throwable) {
                Log.e(TAG, "touch hatasi", e)
            }
            // The answer does not wait for the next picture.
            if (visible && keepRunning(SystemClock.uptimeMillis())) {
                handler.removeCallbacks(tick)
                handler.post(tick)
            }
        }

        /** Kısa, hafif, kesikli titreşim: mırlama. */
        private fun mirla() {
            val v = this@KediWallpaperService.getSystemService(android.content.Context.VIBRATOR_SERVICE) as? android.os.Vibrator ?: return
            if (!v.hasVibrator()) return
            val sure = longArrayOf(0, 35, 45, 35, 45, 35, 45, 35)
            val guc = intArrayOf(0, 40, 0, 55, 0, 55, 0, 30)
            try {
                v.vibrate(android.os.VibrationEffect.createWaveform(sure, guc, -1))
            } catch (e: Throwable) {
                Log.w(TAG, "titresim", e)
            }
        }

        private fun releaseNative() {
            val h = handle
            handle = 0L
            if (h != 0L) {
                try {
                    Native.destroy(h)
                } catch (e: Throwable) {
                    Log.e(TAG, "destroy hatasi", e)
                }
            }
            strip = null
            buffer = null
            stripH = 0
        }

        private var arrived = false

        /** The "Celebrate now" that this wallpaper has shown. */
        private var partied = 0L

        /** Motoru, serit bitmap'ini ve arka plani ayarlara gore bastan kurar. */
        private fun rebuild() {
            handler.removeCallbacks(tick)
            releaseNative()
            if (screenW <= 0 || screenH <= 0) return

            bgColor = prefs.bgColor
            loadBackground()

            val density = resources.displayMetrics.density
            val scaleOv = prefs.scaleOverride
            val scale = if (scaleOv == 0) max(2, screenW / 480) else scaleOv
            val margin = (prefs.bottomMarginDp * density).toInt()
            marginPx = margin

            try {
                val h = Native.create(
                    filesDir.absolutePath, screenW, screenH, scale, margin, prefs.objectSpec(), prefs.shadowPct
                )
                if (h == 0L) {
                    Log.e(TAG, "Motor kurulamadi: " + Native.lastError())
                } else {
                    val sh = Native.stripHeight(h)
                    if (sh <= 0) {
                        Log.e(TAG, "Gecersiz serit yuksekligi: $sh")
                        Native.destroy(h)
                    } else {
                        stripH = sh
                        strip = Bitmap.createBitmap(screenW, sh, Bitmap.Config.ARGB_8888)
                        buffer = ByteBuffer.allocateDirect(screenW * sh * 4)
                            .order(ByteOrder.nativeOrder())
                        Native.setManualRefill(h, prefs.manualRefill)
                        Native.setButterflies(h, prefs.butterflies)
                        Native.setDemo(h, prefs.testMode)
                        handle = h
                        tuy = Tuy(scale.coerceIn(2, 6))
                        efekt = Efekt(scale.coerceIn(2, 6))
                        Native.setEffects(h, prefs.fxRing, prefs.fxFirework, prefs.fxFlower)
                        tuyDurum = -1L to -1L
                        Native.setFeatures(
                            h, prefs.featPair, prefs.featCare, prefs.featClock, prefs.featShock, prefs.featDim, prefs.featGestures,
                            prefs.featScenes, prefs.featEffects, prefs.featMoods, prefs.featAmbient
                        )
                        Native.setFestive(h, prefs.festive, prefs.festiveIsNew)
                        Native.pushDate(h)
                        // It waits in the engine until the home screen is in front.
                        if (prefs.party != 0L && prefs.party != partied) Native.celebrate(h)
                        partied = prefs.party
                        // Only the first engine of a real wallpaper, not a rebuild and not the preview.
                        if (!arrived && !isPreview) {
                            Native.arrive(h)
                            arrived = true
                        }
                        envLeftMs = 0
                    }
                }
            } catch (e: Throwable) {
                Log.e(TAG, "Motor kurulum hatasi", e)
                releaseNative()
            }

            needRedraw = true
            if (visible) {
                lastTick = SystemClock.uptimeMillis()
                handler.post(tick)
            } else {
                drawNow(true)
            }
        }

        private fun loadBackground() {
            bgBitmap = null
            val uriStr = prefs.bgImageUri ?: return
            try {
                val uri = Uri.parse(uriStr)
                val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                contentResolver.openInputStream(uri)?.use {
                    BitmapFactory.decodeStream(it, null, bounds)
                }
                if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return
                var sample = 1
                while (bounds.outWidth / (sample * 2) >= screenW &&
                    bounds.outHeight / (sample * 2) >= screenH
                ) {
                    sample *= 2
                }
                val opts = BitmapFactory.Options().apply { inSampleSize = sample }
                val raw = contentResolver.openInputStream(uri)?.use {
                    BitmapFactory.decodeStream(it, null, opts)
                } ?: return
                bgBitmap = cropToScreen(raw)
            } catch (e: Throwable) {
                Log.e(TAG, "Arka plan gorseli yuklenemedi", e)
                bgBitmap = null
            }
        }

        /** Ekrani dolduracak sekilde ortadan kirpip olceklendirir. */
        private fun cropToScreen(src: Bitmap): Bitmap {
            val sw = src.width
            val sh = src.height
            val target = screenW.toFloat() / screenH
            val cw: Int
            val ch: Int
            if (sw.toFloat() / sh > target) {
                ch = sh
                cw = max(1, (sh * target).toInt())
            } else {
                cw = sw
                ch = max(1, (sw / target).toInt())
            }
            val x = (sw - cw) / 2
            val y = (sh - ch) / 2
            val cropped = Bitmap.createBitmap(src, x, y, cw, ch)
            val scaled = Bitmap.createScaledBitmap(cropped, screenW, screenH, true)
            if (cropped !== src && cropped !== scaled) cropped.recycle()
            if (src !== scaled && src !== cropped) src.recycle()
            return scaled
        }

        private var envLeftMs = 0

        /** Sarj takildi ya da cikarildi: beklemeden motora bildirir (sticky yayin birkac saniye gec guncellenebilir). */
        private val powerReceiver = object : android.content.BroadcastReceiver() {
            override fun onReceive(context: android.content.Context?, intent: Intent?) {
                val h = handle
                if (h == 0L || intent == null) return
                val plugged = when (intent.action) {
                    Intent.ACTION_POWER_CONNECTED -> true
                    Intent.ACTION_POWER_DISCONNECTED -> false
                    else -> return
                }
                try {
                    val hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
                    Native.setEnvironment(h, hour, -1, plugged)
                    if (plugged) lowBattery = false
                    calmFrames = 0
                    envLeftMs = ENV_EVERY_MS
                    needRedraw = true
                    if (visible) {
                        handler.removeCallbacks(tick)
                        lastTick = SystemClock.uptimeMillis()
                        handler.post(tick)
                    }
                } catch (e: Throwable) {
                    Log.e(TAG, "Sarj bildirimi hatasi", e)
                }
            }
        }

        /** Her 5 saniyede bir saat ve pil durumunu motora bildirir (izin gerekmez, yapisik yayin). */
        private fun pushEnvironment(h: Long, dtMs: Int) {
            envLeftMs -= dtMs
            if (envLeftMs > 0) return
            envLeftMs = ENV_EVERY_MS
            try {
                val hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
                val i: Intent? = this@KediWallpaperService.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
                var pct = -1
                var charging = false
                if (i != null) {
                    val level = i.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
                    val scale = i.getIntExtra(BatteryManager.EXTRA_SCALE, -1)
                    if (level >= 0 && scale > 0) pct = level * 100 / scale
                    val st = i.getIntExtra(BatteryManager.EXTRA_STATUS, -1)
                    charging = st == BatteryManager.BATTERY_STATUS_CHARGING || st == BatteryManager.BATTERY_STATUS_FULL
                }
                Native.setEnvironment(h, hour, pct, charging)
                Native.pushDate(h)
                lowBattery = prefs.lowBatteryPause && pct in 0..14 && !charging
            } catch (e: Throwable) {
                Log.e(TAG, "Ortam bildirilemedi", e)
            }
        }

        private fun frame(dtMs: Int) {
            val h = handle
            if (h != 0L) pushEnvironment(h, dtMs)
            var changed = false
            if (h != 0L) {
                try {
                    Native.step(h, dtMs)
                    val buf = buffer
                    val bmp = strip
                    if (buf != null && bmp != null && Native.render(h, buf)) {
                        buf.rewind()
                        bmp.copyPixelsFromBuffer(buf)
                        changed = true
                    }
                } catch (e: Throwable) {
                    Log.e(TAG, "Kare hatasi", e)
                }
            }
            // Tüy şeridin dışına da çıkar: hareket ettiği ya da kaybolduğu karede tüm yüzey çizilir.
            val yeni = if (h != 0L) Native.feather(h, 0) to Native.feather(h, 1) else -1L to -1L
            if (yeni != tuyDurum) {
                tuyDurum = yeni
                needRedraw = true
            }
            if (yeni.first >= 0 && changed) needRedraw = true
            // Efektler: yeni olanları al, oynayanlar için her karede tüm yüzeyi çiz.
            efekt?.let { fx ->
                fx.al(h)
                if (fx.aktif) {
                    needRedraw = true
                    changed = true
                }
                if (fx.temizle()) needRedraw = true
            }
            if (h != 0L && prefs.testMode) {
                val yazi = Native.status(h)
                if (yazi != testYazisi) {
                    testYazisi = yazi
                    needRedraw = true
                }
            }
            calmFrames = if (changed || needRedraw) 0 else calmFrames + 1
            if (needRedraw) drawNow(true) else if (changed) drawNow(false)
        }

        /** `full`: tüm yüzeyi (arka plan dahil) çizer. Değilse yalnız şerit bölgesini yeniler (daha ucuz). */
        private fun drawNow(full: Boolean) {
            if (!surfaceReady) return
            val holder = surfaceHolder
            var canvas: Canvas? = null
            try {
                val top = screenH - stripH - marginPx
                canvas = if (full || stripH <= 0) holder.lockCanvas() else holder.lockCanvas(Rect(0, top, screenW, top + stripH))
                if (canvas == null) return
                val bg = bgBitmap
                if (bg != null) {
                    canvas.drawBitmap(bg, 0f, 0f, null)
                } else {
                    canvas.drawColor(bgColor)
                }
                val s = strip
                if (s != null) {
                    canvas.drawBitmap(s, 0f, (screenH - stripH - marginPx).toFloat(), null)
                }
                tuy?.ciz(canvas, handle)
                efekt?.ciz(canvas)
                if (prefs.testMode) canvas.drawText(testYazisi, 24f, screenH * 0.12f, testBoya)
                needRedraw = false
            } catch (e: Throwable) {
                Log.e(TAG, "Cizim hatasi", e)
            } finally {
                if (canvas != null) {
                    try {
                        holder.unlockCanvasAndPost(canvas)
                    } catch (e: Throwable) {
                        Log.e(TAG, "unlockCanvasAndPost hatasi", e)
                    }
                }
            }
        }
    }

    companion object {
        private const val TAG = "KediDuvar"
        private const val FRAME_MS = 83L
        private const val FRAME_MS_YAVAS = 166L
        private const val DOKUNUNCA_CANLI_MS = 10_000L
        private const val ENV_EVERY_MS = 5_000
        private const val KARSILAMA_ARASI_MS = 30 * 60 * 1000L
    }
}
