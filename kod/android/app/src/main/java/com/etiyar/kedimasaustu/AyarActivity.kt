package com.etiyar.kedimasaustu

import android.app.Activity
import android.app.WallpaperManager
import android.content.ComponentName
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast

/** Ayarlar ekrani: pastel kartlar, ustte canli onizleme, secim cipleri, altta sabit "Duvar kagidi yap" dugmesi. */
class AyarActivity : Activity() {

    private lateinit var prefs: Prefs
    private lateinit var t: Tema
    private lateinit var olcekEtiket: TextView
    private lateinit var boslukEtiket: TextView
    private lateinit var gorselDurum: TextView
    private val renkDugmeleri = mutableListOf<Pair<View, Int>>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        prefs = Prefs(this)
        t = Tema(this)
        title = getString(R.string.app_name)

        val kok = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(8), dp(16), dp(16))
        }

        // Baslik
        kok.addView(yazi("Kedi Duvar Kağıdı", 26f, t.yazi, true).apply { setPadding(dp(4), dp(8), 0, 0) })
        kok.addView(yazi("Ana ekranında Hanım ve Refik yaşasın", 14f, t.yaziSoluk, false).apply {
            setPadding(dp(4), dp(2), 0, dp(12))
        })

        // Canli onizleme
        val onizleme = PreviewView(this, prefs, dp(24).toFloat())
        kok.addView(onizleme, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(180)))
        kok.addView(yazi("Önizleme canlı. Kedilere dokunabilirsin.", 12f, t.yaziSoluk, false).apply {
            gravity = Gravity.CENTER
            setPadding(0, dp(6), 0, dp(4))
        })

        // Canli mod ve pil
        val canli = kart(kok, "🔋", "Canlı mod ve pil")
        anahtar(canli, "Canlı duvar kağıdı", "Kapatınca kediler tek kare durur, pil harcamaz",
            { prefs.liveMode }, { prefs.liveMode = it })
        anahtar(canli, "Dokununca canlansın", "Durağan modda dokunursan 10 saniye hareket eder",
            { prefs.tapWake }, { prefs.tapWake = it })
        anahtar(canli, "Akıllı kare hızı", "Kediler sakinken ve pil tasarrufunda daha seyrek çizer",
            { prefs.smartFps }, { prefs.smartFps = it })
        anahtar(canli, "Pil azalınca dursun", "Yüzde 15'in altında ve şarjda değilken durağan olur",
            { prefs.lowBatteryPause }, { prefs.lowBatteryPause = it })

        // Gorunum
        val gorunum = kart(kok, "🎨", "Görünüm")
        gorunum.addView(altBaslik("Arka plan rengi"))
        val renkler = FlowLayout(this).apply { gap = dp(10) }
        for (renk in RENKLER) {
            val v = View(this)
            v.layoutParams = ViewGroup.MarginLayoutParams(dp(42), dp(42))
            v.setOnClickListener {
                prefs.bgColor = renk
                renkVurgula()
            }
            renkDugmeleri.add(Pair(v, renk))
            renkler.addView(v)
        }
        gorunum.addView(renkler)
        renkVurgula()

        gorunum.addView(altBaslik("Arka plan görseli"))
        gorselDurum = yazi("", 13f, t.yaziSoluk, false)
        gorunum.addView(gorselDurum)
        val gorselSatiri = FlowLayout(this).apply { gap = dp(8) }
        gorselSatiri.addView(hap("Görsel seç", true) { gorselSec() })
        gorselSatiri.addView(hap("Görseli kaldır", false) { gorseliKaldir() })
        gorunum.addView(gorselSatiri, ilk(dp(6)))
        gorselDurumuYenile()

        gorunum.addView(altBaslik("Kedi boyutu"))
        olcekEtiket = yazi("", 13f, t.yaziSoluk, false)
        gorunum.addView(olcekEtiket)
        val olcekBar = renkliBar(5, if (prefs.scaleOverride == 0) 0 else prefs.scaleOverride - 1,
            { p -> olcekEtiketiniYaz(p) },
            { p -> prefs.scaleOverride = if (p == 0) 0 else p + 1 })
        gorunum.addView(olcekBar)
        olcekEtiketiniYaz(olcekBar.progress)

        gorunum.addView(altBaslik("Alt boşluk"))
        boslukEtiket = yazi("", 13f, t.yaziSoluk, false)
        gorunum.addView(boslukEtiket)
        val boslukBar = renkliBar(200, prefs.bottomMarginDp.coerceIn(0, 200),
            { p -> boslukEtiket.text = "Dock'un üstünden: $p dp" },
            { p -> prefs.bottomMarginDp = p })
        gorunum.addView(boslukBar)
        boslukEtiket.text = "Dock'un üstünden: ${boslukBar.progress} dp"

        anahtar(gorunum, "Zemin gölgesi", "Kedilerin ve objelerin altında yumuşak gölge",
            { prefs.shadowPct > 0 }, { prefs.shadowPct = if (it) 35 else 0 })

        // Objeler: dokunulabilir cipler
        val objeler = kart(kok, "🧶", "Objeler")
        objeler.addView(yazi("Kedilerin kullanacağı eşyaları seç", 13f, t.yaziSoluk, false))
        val cipler = FlowLayout(this).apply { gap = dp(8) }
        for ((id, ad) in listOf(
            "yatak" to "🛏  Yatak",
            "mama" to "🍽  Mama kabı",
            "su" to "💧  Su kabı",
            "kutu" to "📦  Karton kutu",
            "direk" to "🐾  Tırmalama direği",
            "gunes" to "☀️  Güneş lekesi",
            "kelebek" to "🦋  Kelebek",
        )) {
            cipler.addView(cip(ad, prefs.objectOn(id)) { prefs.setObject(id, it) })
        }
        objeler.addView(cipler, ilk(dp(10)))

        // Davranislar
        val davranis = kart(kok, "🐾", "Kedi davranışları")
        anahtar(davranis, "Birlikte oynasınlar", "Selamlaşma, birbirini yalama ve oyun kavgası",
            { prefs.featPair }, { prefs.featPair = it })
        anahtar(davranis, "Kendi bakımları", "Tüy yalama, kuyruk sallama, kulak oynatma",
            { prefs.featCare }, { prefs.featCare = it })
        anahtar(davranis, "Saate ve piline uysunlar", "Geceleri uykulu, şarj düşünce yorgun",
            { prefs.featClock }, { prefs.featClock = it })
        anahtar(davranis, "Şarja takınca elektrik çarpsın", "Kısa bir şok, sonra koşuşturma",
            { prefs.featShock }, { prefs.featShock = it })
        anahtar(davranis, "Gece hafif kararsın", "Geceleri renkler biraz koyulaşır",
            { prefs.featDim }, { prefs.featDim = it })

        // Alt bosluk (sabit dugmenin altinda kalmasin)
        kok.addView(View(this), LinearLayout.LayoutParams(1, dp(8)))

        val kaydir = ScrollView(this).apply {
            isVerticalScrollBarEnabled = false
            addView(kok)
        }

        // Sabit alt dugme
        val dugme = TextView(this).apply {
            text = "Duvar kağıdı yap"
            gravity = Gravity.CENTER
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
            setTypeface(Typeface.DEFAULT, Typeface.BOLD)
            setTextColor(Color.WHITE)
            background = yuvarlak(t.vurgu, dp(28))
            isClickable = true
            setOnClickListener { duvarKagidiOlarakAyarla() }
        }
        val altCubuk = LinearLayout(this).apply {
            setBackgroundColor(t.zemin)
            setPadding(dp(16), dp(10), dp(16), dp(10))
            addView(dugme, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(54)))
        }

        val sayfa = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(t.zemin)
            // Android 15 ve ustunde kenardan kenara cizim zorunlu: sistem cubuklari icerigi örtmesin.
            fitsSystemWindows = true
            addView(kaydir, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
            addView(altCubuk, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        setContentView(sayfa)
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != ISTEK_GORSEL || resultCode != RESULT_OK) return
        val uri: Uri = data?.data ?: return
        try {
            contentResolver.takePersistableUriPermission(
                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION
            )
        } catch (e: Exception) {
            Toast.makeText(this, "Kalıcı izin alınamadı", Toast.LENGTH_SHORT).show()
        }
        prefs.bgImageUri = uri.toString()
        gorselDurumuYenile()
    }

    private fun gorselSec() {
        val i = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/*"
            addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
            )
        }
        try {
            startActivityForResult(i, ISTEK_GORSEL)
        } catch (e: Exception) {
            Toast.makeText(this, "Görsel seçici açılamadı", Toast.LENGTH_SHORT).show()
        }
    }

    private fun gorseliKaldir() {
        prefs.bgImageUri = null
        gorselDurumuYenile()
    }

    private fun gorselDurumuYenile() {
        gorselDurum.text =
            if (prefs.bgImageUri == null) "Görsel yok, düz renk kullanılıyor." else "Görsel seçili."
    }

    private fun olcekEtiketiniYaz(p: Int) {
        olcekEtiket.text = if (p == 0) "Boyut: otomatik" else "Boyut: ${p + 1}x"
    }

    private fun duvarKagidiOlarakAyarla() {
        try {
            val i = Intent(WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER).putExtra(
                WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT,
                ComponentName(this, KediWallpaperService::class.java)
            )
            startActivity(i)
        } catch (e: Exception) {
            try {
                startActivity(Intent(WallpaperManager.ACTION_LIVE_WALLPAPER_CHOOSER))
            } catch (e2: Exception) {
                Toast.makeText(this, "Duvar kağıdı seçici açılamadı", Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun renkVurgula() {
        val secili = prefs.bgColor
        for ((v, renk) in renkDugmeleri) {
            val g = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(renk)
                if (renk == secili) setStroke(dp(3), t.vurgu) else setStroke(dp(1), t.cizgi)
            }
            v.background = g
        }
    }

    // ---- Kucuk yapi tasi fonksiyonlari ----

    private fun kart(ana: LinearLayout, simge: String, baslik: String): LinearLayout {
        val k = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(18), dp(16), dp(18), dp(16))
            background = yuvarlak(t.kart, dp(24))
            elevation = dp(2).toFloat()
        }
        k.addView(yazi("$simge  $baslik", 18f, t.yazi, true))
        val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        lp.topMargin = dp(14)
        ana.addView(k, lp)
        return k
    }

    private fun altBaslik(s: String): TextView = yazi(s, 15f, t.yazi, true).apply {
        setPadding(0, dp(16), 0, dp(4))
    }

    private fun yazi(s: String, sp: Float, renk: Int, kalin: Boolean): TextView = TextView(this).apply {
        text = s
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        setTextColor(renk)
        if (kalin) setTypeface(Typeface.DEFAULT, Typeface.BOLD)
    }

    private fun yuvarlak(renk: Int, r: Int): GradientDrawable = GradientDrawable().apply {
        shape = GradientDrawable.RECTANGLE
        cornerRadius = r.toFloat()
        setColor(renk)
    }

    private fun ilk(ust: Int): LinearLayout.LayoutParams {
        val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        lp.topMargin = ust
        return lp
    }

    /** Dolu ya da cerceveli hap dugme. */
    private fun hap(metin: String, dolu: Boolean, tikla: () -> Unit): TextView = TextView(this).apply {
        text = metin
        gravity = Gravity.CENTER
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        setTypeface(Typeface.DEFAULT, Typeface.BOLD)
        setTextColor(if (dolu) Color.WHITE else t.vurgu)
        background = GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dp(22).toFloat()
            if (dolu) setColor(t.vurgu) else {
                setColor(Color.TRANSPARENT)
                setStroke(dp(2), t.vurgu)
            }
        }
        setPadding(dp(18), dp(10), dp(18), dp(10))
        isClickable = true
        setOnClickListener { tikla() }
    }

    /** Acilip kapanan secim cipi. */
    private fun cip(metin: String, acik: Boolean, degisti: (Boolean) -> Unit): TextView {
        val v = TextView(this)
        var durum = acik
        fun boya() {
            v.setTextColor(if (durum) t.vurgu else t.yaziSoluk)
            v.setTypeface(Typeface.DEFAULT, if (durum) Typeface.BOLD else Typeface.NORMAL)
            v.background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(20).toFloat()
                setColor(if (durum) t.vurguAcik else Color.TRANSPARENT)
                setStroke(dp(if (durum) 2 else 1), if (durum) t.vurgu else t.cizgi)
            }
        }
        v.text = metin
        v.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        v.setPadding(dp(14), dp(9), dp(14), dp(9))
        v.isClickable = true
        v.setOnClickListener {
            durum = !durum
            boya()
            degisti(durum)
        }
        boya()
        return v
    }

    /** Baslik, kucuk aciklama ve sagda anahtar. */
    private fun anahtar(ana: LinearLayout, baslik: String, aciklama: String, oku: () -> Boolean, yaz: (Boolean) -> Unit) {
        val satir = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(10), 0, dp(10))
        }
        val metin = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        metin.addView(yazi(baslik, 15f, t.yazi, true))
        if (aciklama.isNotEmpty()) metin.addView(yazi(aciklama, 12.5f, t.yaziSoluk, false))
        satir.addView(metin, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val sw = Switch(this).apply {
            isChecked = oku()
            val durumlar = arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf())
            thumbTintList = ColorStateList(durumlar, intArrayOf(t.vurgu, t.yaziSoluk))
            trackTintList = ColorStateList(durumlar, intArrayOf(t.vurguAcik, t.cizgi))
            setOnCheckedChangeListener { _, c -> yaz(c) }
        }
        satir.addView(sw)
        ana.addView(satir)
    }

    /** Pastel renkli kaydirma cubugu. `degisince` surukleme sirasinda, `birakinca` parmak kalkinca cagrilir. */
    private fun renkliBar(en: Int, ilk: Int, degisince: (Int) -> Unit, birakinca: (Int) -> Unit): SeekBar =
        SeekBar(this).apply {
            max = en
            progress = ilk
            progressTintList = ColorStateList.valueOf(t.vurgu)
            thumbTintList = ColorStateList.valueOf(t.vurgu)
            progressBackgroundTintList = ColorStateList.valueOf(t.cizgi)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                    degisince(p)
                }

                override fun onStartTrackingTouch(sb: SeekBar?) {}

                override fun onStopTrackingTouch(sb: SeekBar?) {
                    birakinca(sb?.progress ?: 0)
                }
            })
        }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    companion object {
        private const val ISTEK_GORSEL = 1001
        private val RENKLER = intArrayOf(
            0xFFF3E9D8.toInt(), // krem
            0xFFF2D4DA.toInt(), // pembe
            0xFFE6DDF7.toInt(), // lavanta
            0xFFCFE0F2.toInt(), // gok
            0xFFCFE3C9.toInt(), // nane
            0xFFE6E6E6.toInt(), // acik gri
            0xFF1E2230.toInt(), // gece
        )
    }
}
