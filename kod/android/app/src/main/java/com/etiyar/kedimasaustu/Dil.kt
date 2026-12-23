package com.etiyar.kedimasaustu

import java.util.Locale

/** Arayuz yazilari. Kaynak yazi Turkcedir; Ingilizcesi Rust cekirdegindeki ortak sozlukten gelir. */
object Dil {
    /** [secim]: "sistem", "tr" ya da "en". */
    fun ayarla(secim: String) {
        val ingilizce = when (secim) {
            "tr" -> false
            "en" -> true
            else -> Locale.getDefault().language != "tr"
        }
        try {
            Native.setEnglish(ingilizce)
        } catch (e: Throwable) {
        }
    }

    /** Sozlukte yoksa ya da motor yuklenemediyse yazi oldugu gibi kalir. Her "{}" sirayla bir deger alir. */
    fun t(s: String, vararg deger: Any?): String {
        val c = try {
            Native.translate(s)
        } catch (e: Throwable) {
            s
        }
        if (deger.isEmpty()) return c
        val parca = c.split("{}")
        val o = StringBuilder(parca[0])
        for (i in 1 until parca.size) o.append(deger.getOrNull(i - 1) ?: "").append(parca[i])
        return o.toString()
    }
}
