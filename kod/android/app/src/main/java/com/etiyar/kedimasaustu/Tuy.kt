package com.etiyar.kedimasaustu

import android.graphics.Bitmap
import android.graphics.Canvas

/** Tüyün resmini bir kez hazırlar ve motorun bildirdiği yere çizer. */
class Tuy(private val scale: Int) {
    private val kenar = 21 * scale
    private val resimler by lazy {
        (-2..3).map { Bitmap.createBitmap(Native.featherImage(scale, it), kenar, kenar, Bitmap.Config.ARGB_8888) }
    }

    fun ciz(canvas: Canvas, h: Long) {
        if (h == 0L) return
        ciz1(canvas, Native.feather(h, 0))
        ciz1(canvas, Native.feather(h, 1))
    }

    private fun ciz1(canvas: Canvas, durum: Long) {
        if (durum < 0) return
        val x = ((durum shr 16) and 0xFFFF).toInt() - 0x8000
        val y = (durum and 0xFFFF).toInt() - 0x8000
        canvas.drawBitmap(resimler[((durum shr 32) and 7L).toInt()], x.toFloat(), y.toFloat(), null)
    }
}
