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

    /** Acik objelerin kimlikleri (virgullu). Eski surumde tek anahtar vardi: kapaliysa liste bos sayilir. */
    var objectIds: String
        get() = sp.getString(K_OBJE_LISTE, null)
            ?: if (sp.getBoolean(K_OBJELER, true)) VARSAYILAN_OBJELER else ""
        set(v) = sp.edit().putString(K_OBJE_LISTE, v).apply()

    /** Zemin golgesi: 0 kapali, 100 en koyu. */
    var shadowPct: Int
        get() = sp.getInt(K_GOLGE, 35)
        set(v) = sp.edit().putInt(K_GOLGE, v).apply()

    /** Canli mod kapaliysa duvar kagidi tek bir kare cizer ve durur (pil harcamaz). */
    var liveMode: Boolean
        get() = sp.getBoolean(K_CANLI, true)
        set(v) = sp.edit().putBoolean(K_CANLI, v).apply()

    /** Canli mod kapaliyken dokununca 10 saniye canlanir. */
    var tapWake: Boolean
        get() = sp.getBoolean(K_DOKUN_CANLAN, true)
        set(v) = sp.edit().putBoolean(K_DOKUN_CANLAN, v).apply()

    /** Kediler sakinken kare hizini yariya indirir, pil tasarrufu modunda daha da yavaslatir. */
    var smartFps: Boolean
        get() = sp.getBoolean(K_AKILLI_HIZ, true)
        set(v) = sp.edit().putBoolean(K_AKILLI_HIZ, v).apply()

    /** Pil yuzde 15'in altindayken ve sarj olmuyorken canli mod durur. */
    var lowBatteryPause: Boolean
        get() = sp.getBoolean(K_PIL_AZ, true)
        set(v) = sp.edit().putBoolean(K_PIL_AZ, v).apply()

    /** Cift ve uc dokunma, objeye dokunma, sallama, sayfa kaydirma tepkileri. */
    /** Dil: "sistem" (varsayilan), "tr" ya da "en". */
    var language: String
        get() = sp.getString("dil", "sistem") ?: "sistem"
        set(v) = sp.edit().putString("dil", v).apply()

    /** Tema: "koyu" (varsayilan), "pastel" ya da "sistem". */
    var theme: String
        get() = sp.getString(K_TEMA, "koyu") ?: "koyu"
        set(v) = sp.edit().putString(K_TEMA, v).apply()

    var featGestures: Boolean
        get() = sp.getBoolean(K_ELE, true)
        set(v) = sp.edit().putBoolean(K_ELE, v).apply()

    var featPair: Boolean
        get() = sp.getBoolean(K_ESLI, true)
        set(v) = sp.edit().putBoolean(K_ESLI, v).apply()

    var featCare: Boolean
        get() = sp.getBoolean(K_BAKIM, true)
        set(v) = sp.edit().putBoolean(K_BAKIM, v).apply()

    var featScenes: Boolean
        get() = sp.getBoolean("featScenes", true)
        set(v) = sp.edit().putBoolean("featScenes", v).apply()

    var featEffects: Boolean
        get() = sp.getBoolean("featEffects", true)
        set(v) = sp.edit().putBoolean("featEffects", v).apply()

    var featAmbient: Boolean
        get() = sp.getBoolean("featAmbient", true)
        set(v) = sp.edit().putBoolean("featAmbient", v).apply()

    /** The festive mode. */
    var festive: Boolean
        get() = sp.getBoolean("festive", false)
        set(v) = sp.edit().putBoolean("festive", v).putLong("festiveAt", if (v) System.currentTimeMillis() else 0L).apply()

    /** When the festive mode was last turned on. A room built soon after that starts with the short show. */
    val festiveAt: Long
        get() = sp.getLong("festiveAt", 0L)

    val festiveIsNew: Boolean
        get() = festive && System.currentTimeMillis() - festiveAt in 0..600_000L

    /** When "Celebrate now" was last pressed. A room built within ten minutes of it shows the party once. */
    var celebrateAt: Long
        get() = sp.getLong("celebrateAt", 0L)
        set(v) = sp.edit().putLong("celebrateAt", v).apply()

    /** The party that is still to be shown, or 0. */
    val party: Long
        get() = celebrateAt.takeIf { festive && System.currentTimeMillis() - it in 0..600_000L } ?: 0L

    var featMoods: Boolean
        get() = sp.getBoolean("featMoods", true)
        set(v) = sp.edit().putBoolean("featMoods", v).apply()

    var featClock: Boolean
        get() = sp.getBoolean(K_SAAT, true)
        set(v) = sp.edit().putBoolean(K_SAAT, v).apply()

    var featShock: Boolean
        get() = sp.getBoolean(K_SOK, true)
        set(v) = sp.edit().putBoolean(K_SOK, v).apply()

    var featDim: Boolean
        get() = sp.getBoolean(K_KARARMA, false)
        set(v) = sp.edit().putBoolean(K_KARARMA, v).apply()

    var featGreet: Boolean
        get() = sp.getBoolean("featGreet", true)
        set(v) = sp.edit().putBoolean("featGreet", v).apply()

    var featPurr: Boolean
        get() = sp.getBoolean("featPurr", true)
        set(v) = sp.edit().putBoolean("featPurr", v).apply()

    /** Çizilmiş efektler: büyü halkası (karşılama), havai fişek (şarj dolunca), çiçek (zemine dokununca). */
    var fxRing: Boolean
        get() = sp.getBoolean("fxRing", true)
        set(v) = sp.edit().putBoolean("fxRing", v).apply()

    var fxFirework: Boolean
        get() = sp.getBoolean("fxFirework", true)
        set(v) = sp.edit().putBoolean("fxFirework", v).apply()

    var fxFlower: Boolean
        get() = sp.getBoolean("fxFlower", true)
        set(v) = sp.edit().putBoolean("fxFlower", v).apply()

    var testMode: Boolean
        get() = sp.getBoolean("testMode", false)
        set(v) = sp.edit().putBoolean("testMode", v).apply()

    /** Kelebek açıkken uçan sayısı. */
    var butterflies: Int
        get() = sp.getInt("butterflies", 1)
        set(v) = sp.edit().putInt("butterflies", v).apply()

    var manualRefill: Boolean
        get() = sp.getBoolean("manualRefill", true)
        set(v) = sp.edit().putBoolean("manualRefill", v).apply()

    /** Sürüklenerek verilen obje yeri (0 sol, 1 sağ); yoksa null. */
    fun objectPos(id: String): String? = sp.getString("objPos_$id", null)

    fun setObjectPos(kayit: String) {
        val (id, x) = kayit.split("@").takeIf { it.size == 2 } ?: return
        sp.edit().putString("objPos_$id", x).apply()
    }

    fun resetObjectPos() {
        val e = sp.edit()
        sp.all.keys.filter { it.startsWith("objPos_") }.forEach { e.remove(it) }
        e.apply()
    }

    /** Motora giden obje listesi: "yatak,mama@0.420". */
    fun objectSpec(): String = (if (testMode) "yatak,kutu,gunes,direk,mama,su,kelebek" else objectIds).split(",").filter { it.isNotBlank() }
        .joinToString(",") { id -> objectPos(id)?.let { "$id@$it" } ?: id }

    /** Karakter eklenince ya da kaldırılınca artar; motorlar yeniden kurulur. */
    /** The version of the app for which a downloaded character was fetched, or empty. */
    fun characterVersion(key: String): String = sp.getString("charVersion_$key", "") ?: ""

    fun setCharacterVersion(key: String, version: String) = sp.edit().putString("charVersion_$key", version).apply()

    fun charactersChanged() = sp.edit().putInt("charsVersion", sp.getInt("charsVersion", 0) + 1).apply()

    fun objectOn(id: String): Boolean = objectIds.split(",").contains(id)

    fun setObject(id: String, on: Boolean) {
        val s = objectIds.split(",").filter { it.isNotBlank() }.toMutableSet()
        if (on) s.add(id) else s.remove(id)
        objectIds = s.joinToString(",")
    }

    companion object {
        const val DOSYA = "kedi_ayar"
        const val K_RENK = "bgColor"
        const val K_GORSEL = "bgImageUri"
        const val K_OLCEK = "scaleOverride"
        const val K_ALT_BOSLUK = "bottomMarginDp"
        const val K_OBJELER = "objects"
        const val K_OBJE_LISTE = "objectIds"
        const val K_GOLGE = "shadowPct"
        const val K_ESLI = "featPair"
        const val K_ELE = "featGestures"
        const val K_TEMA = "theme"
        const val K_CANLI = "liveMode"
        const val K_DOKUN_CANLAN = "tapWake"
        const val K_AKILLI_HIZ = "smartFps"
        const val K_PIL_AZ = "lowBatteryPause"
        const val K_BAKIM = "featCare"
        const val K_SAAT = "featClock"
        const val K_SOK = "featShock"
        const val K_KARARMA = "featDim"
        const val VARSAYILAN_OBJELER = "yatak,mama,su"
        const val VARSAYILAN_RENK = 0xFFF3E9D8.toInt()
    }
}
