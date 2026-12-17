package com.etiyar.kedimasaustu

import android.content.Context
import android.graphics.Canvas
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import android.view.View

/** Ayarlar ekraninin zemini: ust ve alt renk degradesi ve iki yumusak isik lekesi (cam kartlarin arkasinda gorunur). */
class ZeminView(context: Context, private val t: Tema) : View(context) {
    private val p = Paint(Paint.ANTI_ALIAS_FLAG)

    override fun onDraw(canvas: Canvas) {
        val w = width.toFloat()
        val h = height.toFloat()
        p.shader = LinearGradient(0f, 0f, 0f, h, t.zeminUst, t.zeminAlt, Shader.TileMode.CLAMP)
        canvas.drawRect(0f, 0f, w, h, p)
        leke(canvas, w * 0.85f, h * 0.18f, w * 0.7f, t.leke1)
        leke(canvas, w * 0.1f, h * 0.72f, w * 0.8f, t.leke2)
    }

    private fun leke(canvas: Canvas, cx: Float, cy: Float, r: Float, renk: Int) {
        p.shader = RadialGradient(cx, cy, r, renk, renk and 0x00FFFFFF, Shader.TileMode.CLAMP)
        canvas.drawCircle(cx, cy, r, p)
    }
}
