package com.etiyar.kedimasaustu

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.view.MotionEvent
import android.view.View
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.Calendar
import kotlin.math.max

/**
 * Ayarlar ekraninda canli onizleme: gercek Rust motoru, secili ayarlarla kucuk bir seritte calisir.
 * Dokununca kediler tepki verir. Ayar degisince motor yeniden kurulur.
 */
class PreviewView(context: Context, private val prefs: Prefs, private val radiusPx: Float) : View(context) {
    private var handle = 0L
    private var strip: Bitmap? = null
    private var buffer: ByteBuffer? = null
    private var stripH = 0

    /** The turning on of the festive mode that has had its short show here. */
    private var greeted = 0L
    private var partied = prefs.party
    private var tuy: Tuy? = null
    private val handler = Handler(Looper.getMainLooper())
    private val bgPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val clip = Path()
    private var lastTick = 0L

    private val tick = object : Runnable {
        override fun run() {
            val bas = SystemClock.uptimeMillis()
            frame()
            handler.postDelayed(this, max(1L, bas + FRAME_MS - SystemClock.uptimeMillis()))
        }
    }

    private val prefListener = SharedPreferences.OnSharedPreferenceChangeListener { _, _ ->
        handler.post { rebuild() }
    }

    private fun release() {
        val h = handle
        handle = 0L
        if (h != 0L) {
            try {
                Native.destroy(h)
            } catch (e: Throwable) {
                Log.e(TAG, "destroy", e)
            }
        }
        strip = null
        buffer = null
        stripH = 0
    }

    fun rebuild() {
        release()
        if (width < 64 || height < 64) return
        try {
            val scaleOv = prefs.scaleOverride
            val scale = if (scaleOv == 0) max(2, width / 480) else scaleOv
            val h = Native.create(context.filesDir.absolutePath, width, height, scale, 0, prefs.objectSpec(), prefs.shadowPct)
            if (h == 0L) {
                Log.e(TAG, "Onizleme motoru kurulamadi: " + Native.lastError())
                return
            }
            val sh = Native.stripHeight(h)
            if (sh <= 0) {
                Native.destroy(h)
                return
            }
            Native.setFeatures(
                h, prefs.featPair, prefs.featCare, prefs.featClock, prefs.featShock, prefs.featDim, prefs.featGestures,
                prefs.featScenes, prefs.featEffects, prefs.featMoods, prefs.featAmbient
            )
            Native.setFestive(h, prefs.festive, prefs.festiveIsNew && prefs.festiveAt != greeted)
            greeted = prefs.festiveAt
            Native.pushDate(h)
            if (prefs.party != 0L && prefs.party != partied) Native.celebrate(h)
            partied = prefs.party
            Native.setEnvironment(h, Calendar.getInstance().get(Calendar.HOUR_OF_DAY), -1, false)
            Native.setManualRefill(h, prefs.manualRefill)
            Native.setButterflies(h, prefs.butterflies)
            stripH = sh
            tuy = Tuy(scale.coerceIn(2, 6))
            strip = Bitmap.createBitmap(width, sh, Bitmap.Config.ARGB_8888)
            buffer = ByteBuffer.allocateDirect(width * sh * 4).order(ByteOrder.nativeOrder())
            handle = h
        } catch (e: Throwable) {
            Log.e(TAG, "Onizleme kurulum hatasi", e)
            release()
        }
        invalidate()
    }

    private fun frame() {
        val h = handle
        if (h == 0L) return
        val now = System.currentTimeMillis()
        val dt = if (lastTick == 0L) FRAME_MS.toInt() else (now - lastTick).toInt().coerceIn(1, 200)
        lastTick = now
        try {
            Native.step(h, dt)
            val buf = buffer
            val bmp = strip
            if (buf != null && bmp != null && Native.render(h, buf)) {
                buf.rewind()
                bmp.copyPixelsFromBuffer(buf)
                invalidate()
            }
            if (Native.feather(h, 0) >= 0) invalidate()
        } catch (e: Throwable) {
            Log.e(TAG, "Onizleme kare hatasi", e)
        }
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        clip.reset()
        clip.addRoundRect(RectF(0f, 0f, w.toFloat(), h.toFloat()), radiusPx, radiusPx, Path.Direction.CW)
        rebuild()
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        prefs.sp.registerOnSharedPreferenceChangeListener(prefListener)
        lastTick = 0L
        handler.postDelayed(tick, FRAME_MS)
        if (handle == 0L) rebuild()
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        handler.removeCallbacks(tick)
        if (isVisible) {
            if (handle == 0L && width >= 64 && height >= 64) rebuild()
            lastTick = 0L
            handler.postDelayed(tick, FRAME_MS)
        } else {
            release()
        }
    }

    override fun onDetachedFromWindow() {
        handler.removeCallbacks(tick)
        prefs.sp.unregisterOnSharedPreferenceChangeListener(prefListener)
        release()
        super.onDetachedFromWindow()
    }

    override fun onDraw(canvas: Canvas) {
        canvas.save()
        canvas.clipPath(clip)
        bgPaint.color = prefs.bgColor
        canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), bgPaint)
        val bmp = strip
        if (bmp != null) {
            canvas.drawBitmap(bmp, 0f, (height - stripH).toFloat(), null)
        }
        tuy?.ciz(canvas, handle)
        canvas.restore()
    }

    private var surukle = false
    private var basX = 0f
    private var tasindi = false

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val h = handle
        if (h == 0L) return super.onTouchEvent(event)
        try {
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    basX = event.x
                    tasindi = false
                    surukle = Native.grab(h, event.x, event.y)
                    // Obje tutulunca sayfa kaymasın.
                    if (surukle) parent?.requestDisallowInterceptTouchEvent(true)
                    else Native.touch(h, event.x, event.y)
                }
                MotionEvent.ACTION_MOVE -> if (surukle) {
                    if (Math.abs(event.x - basX) > 12f) tasindi = true
                    if (tasindi) Native.dragTo(h, event.x)
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> if (surukle) {
                    surukle = false
                    val kayit = Native.dropObject(h)
                    // Sürüklenmediyse dokunmadır.
                    if (tasindi) prefs.setObjectPos(kayit)
                    else if (event.actionMasked == MotionEvent.ACTION_UP) Native.touch(h, event.x, event.y)
                }
            }
        } catch (e: Throwable) {
            Log.e(TAG, "touch", e)
        }
        if (event.actionMasked == MotionEvent.ACTION_DOWN) {
            // The answer does not wait for the next picture.
            handler.removeCallbacks(tick)
            handler.post(tick)
        }
        return true
    }

    companion object {
        private const val TAG = "KediOnizleme"
        private const val FRAME_MS = 83L
    }
}
