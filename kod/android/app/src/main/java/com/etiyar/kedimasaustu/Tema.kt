package com.etiyar.kedimasaustu

import android.content.Context
import android.content.res.Configuration

/**
 * Renk takimi. "koyu": koyu adacayi yesili, yari saydam cam kartlar. "pastel": acik pastel.
 * `koyu`, Prefs.theme ile secilir (varsayilan koyu; "sistem" gece modunu izler).
 * Kucuk yazilarin zemine karsitligi en az 4,5 (WCAG) olacak sekilde secildi.
 */
class Tema(val koyu: Boolean) {
    /** Zemin degrade ucu (ust ve alt). */
    val zeminUst: Int = if (koyu) 0xFF141D18.toInt() else 0xFFFFF4F7.toInt()
    val zeminAlt: Int = if (koyu) 0xFF2B3D32.toInt() else 0xFFF1EAFF.toInt()
    val leke1: Int = if (koyu) 0x2E4C7A5E else 0x66F7B8CB
    val leke2: Int = if (koyu) 0x1A76A98B else 0x66B9E4CF

    val kart: Int = if (koyu) 0x1AFFFFFF else 0xFFFFFFFF.toInt()
    val kartCizgi: Int = if (koyu) 0x33FFFFFF else 0xFFE9DDE8.toInt()
    val yazi: Int = if (koyu) 0xFFEAF2E6.toInt() else 0xFF4A3F55.toInt()
    val yaziSoluk: Int = if (koyu) 0xFFC2D4C7.toInt() else 0xFF6A5E76.toInt()
    val vurgu: Int = if (koyu) 0xFFBEDDB1.toInt() else 0xFF6A4DBD.toInt()
    val vurguAcik: Int = if (koyu) 0x33A8C99A else 0xFFEDE4FF.toInt()
    val vurguYazi: Int = if (koyu) 0xFF17251C.toInt() else 0xFFFFFFFF.toInt()
    val cizgi: Int = if (koyu) 0x33FFFFFF else 0xFFE9DDE8.toInt()
    val altCubuk: Int = if (koyu) 0xCC1B2820.toInt() else 0xF2FFFFFF.toInt()
}

/** Secili temanin koyu olup olmadigi. */
fun temaKoyuMu(context: Context, tema: String): Boolean = when (tema) {
    "pastel" -> false
    "sistem" -> (context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
        Configuration.UI_MODE_NIGHT_YES
    else -> true
}
