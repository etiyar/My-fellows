package com.etiyar.kedimasaustu

import android.content.Context
import android.content.res.Configuration

/** Pastel renk takimi. Sistem karanlik moddaysa ayni tonlarin koyu hali kullanilir. */
class Tema(context: Context) {
    val gece: Boolean =
        (context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES

    val zemin: Int = if (gece) 0xFF26222E.toInt() else 0xFFFFF4F7.toInt()
    val kart: Int = if (gece) 0xFF35303F.toInt() else 0xFFFFFFFF.toInt()
    val yazi: Int = if (gece) 0xFFF3ECF6.toInt() else 0xFF4A3F55.toInt()
    val yaziSoluk: Int = if (gece) 0xFFB9B0C4.toInt() else 0xFF8B7F96.toInt()
    val vurgu: Int = 0xFFA98BEA.toInt()
    val vurguAcik: Int = if (gece) 0xFF4D4468.toInt() else 0xFFEDE4FF.toInt()
    val cizgi: Int = if (gece) 0xFF4A4458.toInt() else 0xFFE9DDE8.toInt()
    val pembe: Int = 0xFFF7B8CB.toInt()
    val nane: Int = 0xFFB9E4CF.toInt()
    val seftali: Int = 0xFFFFD3BC.toInt()
}
