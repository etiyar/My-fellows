package com.etiyar.kedimasaustu

import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.SystemClock

/**
 * Çizilmiş efektler (büyü halkası, havai fişek, çiçek). Motor "şu türden efekti şuraya koy" der,
 * burada zamana göre kare kare oynatılır. Kareler ilk kullanımda çekirdekten alınıp saklanır.
 */
class Efekt(private val scale: Int) {
    private class Bilgi(val w: Int, val h: Int, val kare: Int, val ms: Int, val ax: Int, val ay: Int)
    private class Calisan(val tur: Int, val x: Int, val y: Int, val basla: Long)

    private val bilgi = HashMap<Int, Bilgi?>()
    private val kareler = HashMap<Long, Bitmap?>()
    private val calisan = ArrayList<Calisan>()

    private fun bilgisi(tur: Int): Bilgi? = bilgi.getOrPut(tur) {
        val v = Native.effectInfo(tur) ?: return@getOrPut null
        if (v.size < 6) null else Bilgi(v[0], v[1], v[2], v[3], v[4], v[5])
    }

    /** Havai fişek gökyüzünde daha görkemli olsun diye iki kat büyük çizilir. */
    private fun olcek(tur: Int): Int = if (tur == 1) (scale * 2).coerceAtMost(8) else scale

    private fun kare(tur: Int, i: Int, b: Bilgi): Bitmap? = kareler.getOrPut(tur.toLong() * 1000 + i) {
        val o = olcek(tur)
        val px = Native.effectImage(tur, i, o) ?: return@getOrPut null
        Bitmap.createBitmap(px, b.w * o, b.h * o, Bitmap.Config.ARGB_8888)
    }

    /** Motorda bekleyen efektleri alır. */
    fun al(h: Long) {
        if (h == 0L) return
        var n = 0
        while (n++ < 8) {
            val v = Native.takeEffect(h)
            if (v < 0) break
            val tur = ((v shr 32) and 0xFF).toInt()
            val x = ((v shr 16) and 0xFFFF).toInt() - 0x8000
            val y = (v and 0xFFFF).toInt() - 0x8000
            if (calisan.size < 12 && bilgisi(tur) != null) calisan.add(Calisan(tur, x, y, SystemClock.uptimeMillis()))
        }
    }

    val aktif: Boolean get() = calisan.isNotEmpty()

    /** Biten efektleri atar; bir şey değiştiyse true. */
    fun temizle(): Boolean {
        val simdi = SystemClock.uptimeMillis()
        return calisan.removeAll { c ->
            val b = bilgisi(c.tur)
            b == null || simdi - c.basla >= b.kare.toLong() * b.ms
        }
    }

    fun ciz(canvas: Canvas) {
        val simdi = SystemClock.uptimeMillis()
        for (c in calisan) {
            val b = bilgisi(c.tur) ?: continue
            val i = ((simdi - c.basla) / b.ms).toInt()
            if (i >= b.kare) continue
            val bm = kare(c.tur, i, b) ?: continue
            canvas.drawBitmap(bm, (c.x - b.ax * olcek(c.tur)).toFloat(), (c.y - b.ay * olcek(c.tur)).toFloat(), null)
        }
    }
}
