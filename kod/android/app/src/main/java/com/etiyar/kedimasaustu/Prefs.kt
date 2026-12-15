package com.etiyar.kedimasaustu

import android.content.Context
import android.content.SharedPreferences

/** Ayarlar icin SharedPreferences sarmalayicisi. */
class Prefs(context: Context) {
    val sp: SharedPreferences =
        context.applicationContext.getSharedPreferences(DOSYA, Context.MODE_PRIVATE)

    var bgColor: Int
        get() = sp.getInt(K_RENK, VARSAYILAN_RENK)
        set(v) = sp.edit().putInt(K_RENK, v).apply()

    var bgImageUri: String?
        get() = sp.getString(K_GORSEL, null)
        set(v) {
            val e = sp.edit()
            if (v == null) e.remove(K_GORSEL) else e.putString(K_GORSEL, v)
            e.apply()
        }

    /** 0 = otomatik, 2..6 = elle. */
    var scaleOverride: Int
        get() = sp.getInt(K_OLCEK, 0)
        set(v) = sp.edit().putInt(K_OLCEK, v).apply()

    var bottomMarginDp: Int
        get() = sp.getInt(K_ALT_BOSLUK, 72)
        set(v) = sp.edit().putInt(K_ALT_BOSLUK, v).apply()

    var objects: Boolean
        get() = sp.getBoolean(K_OBJELER, true)
        set(v) = sp.edit().putBoolean(K_OBJELER, v).apply()

    companion object {
        const val DOSYA = "kedi_ayar"
        const val K_RENK = "bgColor"
        const val K_GORSEL = "bgImageUri"
        const val K_OLCEK = "scaleOverride"
        const val K_ALT_BOSLUK = "bottomMarginDp"
        const val K_OBJELER = "objects"
        const val VARSAYILAN_RENK = 0xFFF3E9D8.toInt()
    }
}
