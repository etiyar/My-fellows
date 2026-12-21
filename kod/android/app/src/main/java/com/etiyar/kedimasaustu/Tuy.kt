package com.etiyar.kedimasaustu

import android.graphics.Bitmap
import android.graphics.Canvas

/** Tüyün resmini bir kez hazırlar ve motorun bildirdiği yere çizer. */
class Tuy(private val scale: Int) {
    private val w = 11 * scale
    private val h = 17 * scale
    private val resimler by lazy {
        arrayOf(false, true).map { Bitmap.createBitmap(Native.featherImage(scale, it), w, h, Bitmap.Config.ARGB_8888) }
    }

    fun ciz(canvas: Canvas, durum: Long) {
        if (durum < 0) return
        val x = ((durum shr 16) and 0xFFFF).toInt() - 0x8000
        val y = (durum and 0xFFFF).toInt() - 0x8000
        canvas.drawBitmap(resimler[((durum shr 32) and 1L).toInt()], x.toFloat(), y.toFloat(), null)
    }
}
