package com.etiyar.kedimasaustu

import java.nio.ByteBuffer

/**
 * Rust motoruna (libkedi_android.so) JNI koprusu.
 * Imzalar Rust tarafiyla bire bir eslesir, degistirme.
 */
object Native {
    init {
        System.loadLibrary("kedi_android")
    }

    /** 0 = hata. Ayrinti icin [lastError]. */
    external fun create(
        filesDir: String,
        screenW: Int,
        screenH: Int,
        scale: Int,
        bottomMarginPx: Int,
        /** Acik objelerin kimlikleri, virgulle: yatak,kutu,mama,su,direk,gunes,kelebek. */
        objects: String,
        /** Zemin golgesi 0 (kapali) ile 100 arasi. */
        shadowPct: Int,
    ): Long

    /** Serit yuksekligi (px). Serit genisligi = screenW. */
    external fun stripHeight(h: Long): Int

    external fun step(h: Long, dtMs: Int)

    /**
     * Direct ByteBuffer, boyut screenW * stripHeight * 4, RGBA onceden carpilmis alfa.
     * Sahne degismediyse false doner (yeniden cizme).
     */
    external fun render(h: Long, out: ByteBuffer): Boolean

    /** Ekran pikseli, sol ust orijin. */
    /** Kedi okşandıysa true (mırlama titreşimi için). */
    external fun touch(h: Long, x: Float, y: Float): Boolean

    /** Uzun aradan sonra ana ekrana dönüldü. */
    external fun welcome(h: Long)

    /** Tüy yoksa -1; bitler: eğim+2 (32..34), x (16..31), y (0..15), 0x8000 kaydırmalı. */
    external fun feather(h: Long, sira: Int): Long
    external fun featherImage(scale: Int, tilt: Int): IntArray

    external fun setManualRefill(h: Long, on: Boolean)
    external fun setButterflies(h: Long, n: Int)
    external fun setDemo(h: Long, on: Boolean)
    external fun setEffects(h: Long, ring: Boolean, firework: Boolean, flower: Boolean)
    external fun takeEffect(h: Long): Long
    external fun effectInfo(kind: Int): IntArray?
    external fun effectImage(kind: Int, idx: Int, scale: Int): IntArray?
    external fun status(h: Long): String

    /** Önizlemede obje sürükleme: tut, taşı, bırak ("kimlik@oran" ya da boş). */
    external fun grab(h: Long, x: Float, y: Float): Boolean
    external fun dragTo(h: Long, x: Float)
    external fun dropObject(h: Long): String

    /** "ok:<anahtar>" ya da hata metni. */
    external fun importCharacter(filesDir: String, file: String): String

    /** Arayuz dili (false: Turkce) ve ortak sozluk (kedi-core/data/dil/en.json). Kullanim: [Dil]. */
    external fun setEnglish(on: Boolean)
    external fun translate(s: String): String

    /** Dosya kurulu bir karakterin başka sürümüyse adı, değilse boş metin. */
    external fun characterUpdate(filesDir: String, file: String): String

    /** "ok:<anahtar>" ya da hata metni. Eski sürüm "onceki" klasöründe kalır. */
    external fun updateCharacter(filesDir: String, file: String): String

    /** Boş metin: başarılı. */
    external fun removeCharacter(filesDir: String, key: String): String

    /** Yerel saat (0..23) ve pil yuzdesi; bilinmiyorsa -1. Kediler davranisini buna gore kaydirir. */
    external fun setEnvironment(h: Long, hour: Int, battery: Int, charging: Boolean)

    /** Ozellik anahtarlari: esli eylemler, bakim hareketleri, saat ve pil etkisi, sarj soku, gece kararmasi, sahneler, efektler; weather and night. */
    external fun setFeatures(
        h: Long, pair: Boolean, care: Boolean, clock: Boolean, shock: Boolean, dim: Boolean, gestures: Boolean,
        scenes: Boolean, effects: Boolean, moods: Boolean, ambient: Boolean
    )

    /** Characters that can be downloaded: JSON list of key, name, mb, w, h and the sitting sheet (PNG, hex digits). */
    external fun catalogue(): String

    /** Address and checksum of a character for this version, from GitHub's release list: "ok:url\nsha256" or "error:text". */
    external fun characterSource(json: String, version: String, key: String): String

    /** The festive mode. [hello]: it was turned on a moment ago, so a short show plays. */
    external fun setFestive(h: Long, on: Boolean, hello: Boolean)

    /** "Celebrate now": the midnight show for half a minute. Call after [pushDate]. */
    external fun celebrate(h: Long)

    /** Local date (month 1..12) and minute of the day: the engine greets a new year at midnight. */
    external fun setDate(h: Long, year: Int, month: Int, day: Int, minute: Int)

    /** Tells the engine the date and time of now. */
    fun pushDate(h: Long) {
        val c = java.util.Calendar.getInstance()
        setDate(
            h, c.get(java.util.Calendar.YEAR), c.get(java.util.Calendar.MONTH) + 1, c.get(java.util.Calendar.DAY_OF_MONTH),
            c.get(java.util.Calendar.HOUR_OF_DAY) * 60 + c.get(java.util.Calendar.MINUTE)
        )
    }

    /** The wallpaper has just started: pets come in from the edge. Call after [setFeatures]. */
    external fun arrive(h: Long)

    /** Telefon sallandi. */
    external fun shake(h: Long)

    /** Ana ekran sayfasi kaydirildi. */
    external fun scrolled(h: Long)

    /** Release list JSON to "new:<version>\n<url>\n<sha256>", "none" or "error:<message>". */
    external fun checkUpdate(json: String, current: String): String

    external fun lastError(): String

    external fun destroy(h: Long)
}
