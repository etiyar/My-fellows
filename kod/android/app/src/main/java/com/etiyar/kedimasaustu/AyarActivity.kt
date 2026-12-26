package com.etiyar.kedimasaustu

import android.app.Activity
import android.app.WallpaperManager
import android.content.ComponentName
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.BitmapDrawable
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast
import org.json.JSONObject
import java.io.File
import kotlin.math.min

/**
 * Ayarlar ekrani: koyu adacayi yesili cam kartlar (ya da pastel tema), ustte canli onizleme,
 * kategori kutucuklari, karakter kartlari ve altta uc sekmeli gezinme (Ana, Kediler, Ayarlar).
 */
class AyarActivity : Activity() {

    private lateinit var prefs: Prefs
    private lateinit var t: Tema
    private lateinit var olcekEtiket: TextView
    private lateinit var boslukEtiket: TextView
    private lateinit var gorselDurum: TextView
    private val renkDugmeleri = mutableListOf<Pair<View, Int>>()
    private val sayfalar = mutableListOf<View>()
    private val navEtiketleri = mutableListOf<TextView>()
    private val handler = Handler(Looper.getMainLooper())
    private var karakterKapsayici: LinearLayout? = null
    private var partyButton: View? = null
    private var altYazi: TextView? = null
    private var testSatiri: View? = null
    private var updateState: ((Boolean, String?) -> Unit)? = null
    private var surumDokunma = 0
    /** Anahtar ve kutucuklari kayitli ayara gore yeniden boyayanlar (ayar disaridan degisebilir). */
    private val tazeleyiciler = mutableListOf<() -> Unit>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        prefs = Prefs(this)
        Dil.ayarla(prefs.language)
        // Cokme olursa izini kaydet: bir sonraki acilista ekranda gosterilir.
        val eski = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { th, ex ->
            try {
                prefs.sp.edit().putString(K_COKME, android.util.Log.getStackTraceString(ex)).commit()
            } catch (e: Throwable) {
            }
            eski?.uncaughtException(th, ex)
        }
        try {
            t = Tema(temaKoyuMu(this, prefs.theme))
            title = getString(R.string.app_name)
            kur()
        } catch (e: Throwable) {
            hataEkrani(android.util.Log.getStackTraceString(e))
        }
    }

    /** Hata metnini ekranda gosterir (ekran goruntusu alinabilsin diye). */
    private fun hataEkrani(metin: String) {
        val tv = TextView(this).apply {
            text = Dil.t("My Fellows hata verdi. Bu ekranın görüntüsünü gönder:\n\n{}", metin)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f)
            setTextColor(Color.BLACK)
            setPadding(dp(16), dp(32), dp(16), dp(16))
        }
        val sv = ScrollView(this)
        sv.setBackgroundColor(Color.WHITE)
        sv.addView(tv)
        setContentView(sv)
    }

    private fun kur() {
        val onceki = prefs.sp.getString(K_COKME, null)
        if (onceki != null) {
            prefs.sp.edit().remove(K_COKME).apply()
            hataEkrani(Dil.t("Önceki açılışta çökme:\n{}", onceki))
            return
        }
        val sayfaAna = ScrollView(this).apply { isVerticalScrollBarEnabled = false; addView(anaSayfa()) }
        val sayfaKedi = ScrollView(this).apply { isVerticalScrollBarEnabled = false; addView(kedilerSayfasi()) }
        val sayfaAyar = ScrollView(this).apply { isVerticalScrollBarEnabled = false; addView(ayarlarSayfasi()) }
        sayfalar.addAll(listOf(sayfaAna, sayfaKedi, sayfaAyar))

        val icerik = FrameLayout(this)
        for (s in sayfalar) icerik.addView(s, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))

        val nav = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            background = yuvarlak(t.altCubuk, dp(28)).also { it.setStroke(dp(1), t.kartCizgi) }
            setPadding(dp(8), dp(6), dp(8), dp(6))
        }
        val adlar = listOf("🏠" to "Ana", "🐱" to "Davranışlar", "⚙️" to "Ayarlar")
        for ((i, a) in adlar.withIndex()) {
            val tv = TextView(this).apply {
                text = "${a.first}\n${Dil.t(a.second)}"
                gravity = Gravity.CENTER
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f)
                setPadding(dp(8), dp(6), dp(8), dp(6))
                minHeight = dp(48)
                isClickable = true
                setOnClickListener { sekmeSec(i) }
            }
            navEtiketleri.add(tv)
            nav.addView(tv, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                leftMargin = dp(4); rightMargin = dp(4)
            })
        }
        val navKap = FrameLayout(this).apply {
            setPadding(dp(20), dp(6), dp(20), dp(10))
            addView(nav, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }

        val kolon = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            fitsSystemWindows = true
            addView(icerik, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
            addView(navKap, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        val kok = FrameLayout(this)
        kok.addView(ZeminView(this, t), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        kok.addView(kolon, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        setContentView(kok)
        sistemCubuklari()
        sekmeSec(0)
        karakterleriDoldur()
        // Ilk acilista paketler motor tarafindan yeni kuruluyor olabilir: birazdan yeniden dene.
        handler.postDelayed({ karakterleriDoldur() }, 1200)
    }

    override fun onResume() {
        super.onResume()
        tazele()
        Updater.resumed(this)
    }

    override fun onPause() {
        Updater.paused(this)
        super.onPause()
    }

    /** Bildirim panelindeki kutucuk onResume cagirmadan ayari degistirebilir. */
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) tazele()
    }

    private fun tazele() {
        for (f in tazeleyiciler) f()
    }

    override fun onDestroy() {
        Updater.unlisten(updateState)
        handler.removeCallbacksAndMessages(null)
        super.onDestroy()
    }

    // ---- Sayfalar ----

    private fun anaSayfa(): View {
        val kok = sayfaKok()
        kok.addView(yazi("My Fellows", 26f, t.yazi, true).apply { setPadding(dp(4), dp(8), 0, 0) })
        val alt2 = yazi(altYaziMetni(emptyList()), 14f, t.yaziSoluk, false).apply { setPadding(dp(4), dp(2), 0, dp(14)) }
        altYazi = alt2
        kok.addView(alt2)

        // Hero: canli onizleme + baslik + buyuk dugme
        val heroKolon = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(10), dp(10), dp(10), dp(14))
            background = cam(dp(28))
        }
        heroKolon.addView(PreviewView(this, prefs, dp(20).toFloat()),
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(230)))
        val alt = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(8), dp(14), dp(8), 0)
        }
        alt.addView(yazi("Karakterlerini yaşat", 22f, t.yazi, true))
        alt.addView(yazi("Dokununca tepki verirler. Yukarıya dokun, tüy düşsün.", 13f, t.yaziSoluk, false).apply { setPadding(0, dp(2), 0, dp(12)) })
        alt.addView(anaDugme("Duvar kağıdı yap  →") { duvarKagidiOlarakAyarla() },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(52)))
        heroKolon.addView(alt)
        kok.addView(heroKolon, ust(dp(0)))

        // Karakterler
        kok.addView(baslik("Karakterler"), ust(dp(22)))
        val kaydir = HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false }
        val kap = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        kaydir.addView(kap)
        karakterKapsayici = kap
        kok.addView(kaydir, ust(dp(8)))

        kok.addView(baslik("Karakter ekle"), ust(dp(22)))
        kok.addView(yazi("Bir .karakter dosyası seç. Eklediğin karakteri kartındaki Kaldır düğmesiyle kaldırabilirsin.", 13f, t.yaziSoluk, false).apply { setPadding(dp(4), 0, 0, dp(6)) })
        kok.addView(hap("Dosya seç", true) { karakterSec() }, ust(dp(4)))
        kok.addView(View(this), LinearLayout.LayoutParams(1, dp(16)))
        return kok
    }

    private fun kedilerSayfasi(): View {
        val kok = sayfaKok()
        kok.addView(yazi("Davranışlar", 26f, t.yazi, true).apply { setPadding(dp(4), dp(8), 0, dp(4)) })

        kok.addView(baslik("Objeler"), ust(dp(10)))
        kok.addView(yazi("Eşyaları seç, yerlerini önizlemede sürükle", 13f, t.yaziSoluk, false).apply { setPadding(dp(4), 0, 0, 0) })
        val objeler = listOf(
            "yatak" to ("🛏" to "Yatak"),
            "mama" to ("🍽" to "Mama"),
            "su" to ("💧" to "Su"),
            "kutu" to ("📦" to "Kutu"),
            "direk" to ("🐾" to "Direk"),
            "gunes" to ("☀️" to "Güneş"),
            "kelebek" to ("🦋" to "Kelebek"),
        ).map { (id, v) -> kutucuk(v.first, v.second, { prefs.objectOn(id) }, { prefs.setObject(id, it) }) }
        kok.addView(izgara(objeler, 4), ust(dp(8)))

        kok.addView(altBaslik("Kelebek sayısı"))
        val sayilar = FlowLayout(this).apply { gap = dp(8) }
        fun sayilariCiz() {
            sayilar.removeAllViews()
            for (n in 1..5) sayilar.addView(hap("$n", prefs.butterflies == n) { prefs.butterflies = n; sayilariCiz() })
        }
        sayilariCiz()
        kok.addView(sayilar)

        kok.addView(hap("Obje yerlerini sıfırla", false) { prefs.resetObjectPos() }, ust(dp(8)))

        kok.addView(baslik("Ne yapsınlar"), ust(dp(22)))
        val k = cam(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }, dp(24))
        anahtar(k, "Yılbaşı modu", "Kar, ışıklar, ağaç, şapkalar ve gece yarısı havai fişek", { prefs.festive }, { prefs.festive = it; partyButton?.visibility = if (it) View.VISIBLE else View.GONE })
        val party = hap("Şimdi kutla", false) {
            prefs.celebrateAt = System.currentTimeMillis()
            Toast.makeText(this, Dil.t("Ana ekrana dönünce kutlama başlar"), Toast.LENGTH_LONG).show()
        }
        party.visibility = if (prefs.festive) View.VISIBLE else View.GONE
        partyButton = party
        k.addView(party)
        anahtar(k, "Birlikte oynasınlar", "Selamlaşma, birbirini yalama ve oyun kavgası", { prefs.featPair }, { prefs.featPair = it })
        anahtar(k, "Kendi bakımları", "Tüy yalama, kuyruk sallama, kulak oynatma", { prefs.featCare }, { prefs.featCare = it })
        anahtar(k, "Çizili sahneler", "Yoğurma, kutu oyunu, sarılıp uyuma, kuyruk kovalama", { prefs.featScenes }, { prefs.featScenes = it })
        anahtar(k, "Toz ve duman efektleri", "Toz, hız çizgileri, sert inişte yıldız, tüten kuyruk", { prefs.featEffects }, { prefs.featEffects = it })
        anahtar(k, "Hava ve gece", "Yağmur, kar, yaprak, ateş böceği, kayan yıldız", { prefs.featAmbient }, { prefs.featAmbient = it })
        anahtar(k, "Duygu işaretleri", "Kalpler ve uyku işaretleri", { prefs.featMoods }, { prefs.featMoods = it })
        anahtar(k, "Saate ve piline uysunlar", "Geceleri uykulu, şarj düşünce yorgun", { prefs.featClock }, { prefs.featClock = it })
        anahtar(k, "Şarja takınca elektrik çarpsın", "Kısa bir şok, sonra koşuşturma", { prefs.featShock }, { prefs.featShock = it })
        anahtar(k, "Gece hafif kararsın", "Geceleri renkler biraz koyulaşır", { prefs.featDim }, { prefs.featDim = it })
        anahtar(k, "Dokunma ve sensörler", "Çift ve üç dokunma, objeye dokunma, sallama, sayfa kaydırma", { prefs.featGestures }, { prefs.featGestures = it })
        anahtar(k, "Dönünce karşılasınlar", "Yarım saatten uzun aradan sonra gerinir ya da selamlaşırlar", { prefs.featGreet }, { prefs.featGreet = it })
        anahtar(k, "Okşayınca mırlasınlar", "Telefon hafifçe titrer", { prefs.featPurr }, { prefs.featPurr = it })
        anahtar(k, "Mama ve suyu sen doldur", "Boş kaba dokununca dolar. Kapalıyken kendiliğinden dolar", { prefs.manualRefill }, { prefs.manualRefill = it })
        val test = anahtar(k, "Hızlı test modu", "Bütün objeler açılır, hareketler 6 saniyede bir sırayla oynar", { prefs.testMode }, { prefs.testMode = it })
        test.visibility = if (prefs.testMode) View.VISIBLE else View.GONE
        testSatiri = test
        kok.addView(k, ust(dp(8)))

        kok.addView(baslik("Efektler"), ust(dp(22)))
        val fx = cam(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }, dp(24))
        anahtar(fx, "Çiçek", "Boş zemine dokununca orada bir çiçek büyür", { prefs.fxFlower }, { prefs.fxFlower = it })
        anahtar(fx, "Havai fişek", "Saat başı (gündüz) ve şarj dolunca gökyüzünde patlar", { prefs.fxFirework }, { prefs.fxFirework = it })
        anahtar(fx, "Büyü halkası", "Uzun aradan dönünce karakterlerin altında belirir", { prefs.fxRing }, { prefs.fxRing = it })
        kok.addView(fx, ust(dp(8)))
        kok.addView(View(this), LinearLayout.LayoutParams(1, dp(16)))
        return kok
    }

    private fun ayarlarSayfasi(): View {
        val kok = sayfaKok()
        kok.addView(yazi("Ayarlar", 26f, t.yazi, true).apply { setPadding(dp(4), dp(8), 0, dp(4)) })

        // Gorunum
        kok.addView(baslik("Görünüm"), ust(dp(10)))
        val g = cam(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }, dp(24))
        g.addView(altBaslik("Arka plan rengi"))
        val renkler = FlowLayout(this).apply { gap = dp(10) }
        for (renk in RENKLER) {
            val v = View(this)
            v.layoutParams = ViewGroup.MarginLayoutParams(dp(48), dp(48))
            v.contentDescription = Dil.t("Arka plan rengi: {}", Dil.t(RENK_ADLARI[renkDugmeleri.size]))
            v.setOnClickListener { prefs.bgColor = renk; renkVurgula() }
            renkDugmeleri.add(Pair(v, renk))
            renkler.addView(v)
        }
        g.addView(renkler)
        renkVurgula()
        g.addView(altBaslik("Arka plan görseli"))
        gorselDurum = yazi("", 13f, t.yaziSoluk, false)
        g.addView(gorselDurum)
        val gorselSatiri = FlowLayout(this).apply { gap = dp(8) }
        gorselSatiri.addView(hap("Görsel seç", true) { gorselSec() })
        gorselSatiri.addView(hap("Görseli kaldır", false) { gorseliKaldir() })
        g.addView(gorselSatiri, ust(dp(6)))
        gorselDurumuYenile()
        g.addView(altBaslik("Karakter boyutu"))
        olcekEtiket = yazi("", 13f, t.yaziSoluk, false)
        g.addView(olcekEtiket)
        val olcekBar = renkliBar(5, if (prefs.scaleOverride == 0) 0 else prefs.scaleOverride - 1,
            { p -> olcekEtiketiniYaz(p) }, { p -> prefs.scaleOverride = if (p == 0) 0 else p + 1 })
        g.addView(olcekBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(48)))
        olcekEtiketiniYaz(olcekBar.progress)
        g.addView(altBaslik("Alt boşluk"))
        boslukEtiket = yazi("", 13f, t.yaziSoluk, false)
        g.addView(boslukEtiket)
        val boslukBar = renkliBar(200, prefs.bottomMarginDp.coerceIn(0, 200),
            { p -> boslukEtiket.text = Dil.t("Dock'un üstünden: {} dp", p) }, { p -> prefs.bottomMarginDp = p })
        g.addView(boslukBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(48)))
        boslukEtiket.text = Dil.t("Dock'un üstünden: {} dp", boslukBar.progress)
        anahtar(g, "Zemin gölgesi", "Karakterlerin ve objelerin altında yumuşak gölge", { prefs.shadowPct > 0 }, { prefs.shadowPct = if (it) 35 else 0 })
        kok.addView(g, ust(dp(8)))

        // Canli mod ve pil
        kok.addView(baslik("Canlı mod ve pil"), ust(dp(22)))
        val c = cam(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }, dp(24))
        anahtar(c, "Canlı duvar kağıdı", "Kapatınca karakterler tek kare durur, pil harcamaz", { prefs.liveMode }, { prefs.liveMode = it })
        anahtar(c, "Dokununca canlansın", "Durağan modda dokunursan 10 saniye hareket eder", { prefs.tapWake }, { prefs.tapWake = it })
        anahtar(c, "Akıllı kare hızı", "Karakterler sakinken ve pil tasarrufunda daha seyrek çizer", { prefs.smartFps }, { prefs.smartFps = it })
        anahtar(c, "Pil azalınca dursun", "Yüzde 15'in altında ve şarjda değilken durağan olur", { prefs.lowBatteryPause }, { prefs.lowBatteryPause = it })
        kok.addView(c, ust(dp(8)))

        // Tema
        kok.addView(baslik("Tema"), ust(dp(22)))
        val tm = cam(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }, dp(24))
        val sat = FlowLayout(this).apply { gap = dp(8) }
        val secili = prefs.theme.let { if (it == "pastel" || it == "sistem") it else "koyu" }
        for ((id, ad) in listOf("koyu" to "🌿 Koyu yeşil", "pastel" to "🌸 Pastel", "sistem" to "📱 Sistem")) {
            sat.addView(hap(ad, secili == id) { if (secili != id) { prefs.theme = id; recreate() } })
        }
        tm.addView(sat)
        kok.addView(tm, ust(dp(8)))

        // Dil adlari kendi dillerinde yazilir: yanlis dile gecen geri donebilsin.
        kok.addView(baslik("Dil"), ust(dp(22)))
        val dl = cam(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }, dp(24))
        val dilSatiri = FlowLayout(this).apply { gap = dp(8) }
        for ((id, ad) in listOf("sistem" to "📱 Telefonun dili", "tr" to "Türkçe", "en" to "English")) {
            dilSatiri.addView(hap(ad, prefs.language == id) { if (prefs.language != id) { prefs.language = id; recreate() } })
        }
        dl.addView(dilSatiri)
        kok.addView(dl, ust(dp(8)))
        kok.addView(yazi(Dil.t("Sürüm {}", surum()), 12f, t.yaziSoluk, false).apply {
            gravity = Gravity.CENTER
            minHeight = dp(48)
            isClickable = true
            setOnClickListener { surumaDokunuldu() }
        }, ust(dp(14)))
        val update = hap("Güncellemeyi denetle", false) {}
        update.setOnClickListener { Updater.start(this, surum()) }
        val state: (Boolean, String?) -> Unit = { busy, label ->
            update.isEnabled = !busy
            update.text = label ?: Dil.t("Güncellemeyi denetle")
        }
        updateState = state
        Updater.listen(state)
        kok.addView(update, ust(dp(4)))
        kok.addView(yazi("Lisanslar", 12f, t.yaziSoluk, false).apply {
            gravity = Gravity.CENTER
            minHeight = dp(48)
            isClickable = true
            setOnClickListener { showLicences() }
        }, ust(0))
        kok.addView(View(this), LinearLayout.LayoutParams(1, dp(16)))
        return kok
    }

    // ---- Eylemler ----

    /** Licence and credit texts, copied from the repository into the app when it is built. */
    private fun showLicences() {
        val text = try {
            listOf("LICENSE-ART.md", "LICENSE", "NOTICE.md").joinToString("\n\n") { name ->
                assets.open("licences/$name").bufferedReader().use { it.readText().trim() }
            }
        } catch (e: java.io.IOException) {
            "https://github.com/etiyar/My-fellows"
        }
        android.app.AlertDialog.Builder(this)
            .setTitle(Dil.t("Lisanslar"))
            .setMessage(text)
            .setPositiveButton(android.R.string.ok, null)
            .show()
    }

    private fun surum(): String = try {
        packageManager.getPackageInfo(packageName, 0).versionName ?: ""
    } catch (e: Exception) {
        ""
    }

    /** Surum yazisina 5 kez dokununca test anahtari gorunur. */
    private fun surumaDokunuldu() {
        val satir = testSatiri ?: return
        if (satir.visibility == View.VISIBLE) return
        if (++surumDokunma < 5) return
        satir.visibility = View.VISIBLE
        Toast.makeText(this, Dil.t("Hızlı test modu Davranışlar sekmesinde göründü"), Toast.LENGTH_SHORT).show()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == ISTEK_KARAKTER && resultCode == RESULT_OK) {
            data?.data?.let { karakterKur(it) }
            return
        }
        if (requestCode != ISTEK_GORSEL || resultCode != RESULT_OK) return
        val uri: Uri = data?.data ?: return
        try {
            contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        } catch (e: Exception) {
            Toast.makeText(this, Dil.t("Kalıcı izin alınamadı"), Toast.LENGTH_SHORT).show()
        }
        prefs.bgImageUri = uri.toString()
        gorselDurumuYenile()
    }

    private fun karakterSec() {
        val i = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        try {
            startActivityForResult(i, ISTEK_KARAKTER)
        } catch (e: Exception) {
            Toast.makeText(this, Dil.t("Dosya seçici açılamadı"), Toast.LENGTH_SHORT).show()
        }
    }

    /** Seçilen dosyayı kendi adıyla önbelleğe kopyalar (ad, karakter anahtarıdır) ve motora kurdurur. */
    private fun karakterKur(uri: Uri) {
        var gecici: File? = null
        val mesaj = try {
            var ad = ""
            contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) ad = it.getString(0) ?: ""
            }
            ad = File(ad).name
            if (!ad.endsWith(".karakter", true)) {
                Dil.t("Bu bir .karakter dosyası değil")
            } else {
                val f = File(cacheDir, ad)
                gecici = f
                contentResolver.openInputStream(uri)!!.use { giris ->
                    f.outputStream().use { cikis ->
                        val tampon = ByteArray(65536)
                        var toplam = 0L
                        while (true) {
                            val n = giris.read(tampon)
                            if (n < 0) break
                            toplam += n
                            require(toplam <= EN_BUYUK_PAKET) { Dil.t("Dosya çok büyük") }
                            cikis.write(tampon, 0, n)
                        }
                    }
                }
                val guncel = Native.characterUpdate(filesDir.absolutePath, f.absolutePath)
                if (guncel.isNotEmpty()) {
                    gecici = null // dosya cevaba kadar durur
                    karakterGuncelleSor(guncel, f)
                    return
                }
                val r = Native.importCharacter(filesDir.absolutePath, f.absolutePath)
                if (r.startsWith("ok:")) {
                    prefs.charactersChanged()
                    karakterleriDoldur()
                    (Dil.t("Karakter eklendi") + "\n" + r.substringAfter('\n', "")).trim()
                } else r
            }
        } catch (e: Throwable) {
            Dil.t("Eklenemedi: {}", e.message)
        } finally {
            gecici?.delete()
        }
        Toast.makeText(this, mesaj, Toast.LENGTH_LONG).show()
    }

    private fun karakterGuncelleSor(ad: String, dosya: File) {
        android.app.AlertDialog.Builder(this)
            .setMessage(Dil.t("{}: farklı bir sürüm geldi. Güncellensin mi?", ad))
            .setPositiveButton(Dil.t("Güncelle")) { _, _ ->
                val r = Native.updateCharacter(filesDir.absolutePath, dosya.absolutePath)
                val mesaj = if (r.startsWith("ok:")) {
                    prefs.charactersChanged()
                    karakterleriDoldur()
                    Dil.t("Karakter güncellendi")
                } else r
                Toast.makeText(this, mesaj, Toast.LENGTH_LONG).show()
            }
            .setNegativeButton(Dil.t("Şimdi değil"), null)
            .setOnDismissListener { dosya.delete() }
            .show()
    }

    private fun karakterKaldirSor(key: String, ad: String) {
        android.app.AlertDialog.Builder(this)
            .setMessage(Dil.t("{} kaldırılsın mı?", ad))
            .setPositiveButton(Dil.t("Kaldır")) { _, _ ->
                val r = Native.removeCharacter(filesDir.absolutePath, key)
                if (r.isEmpty()) {
                    prefs.charactersChanged()
                    karakterleriDoldur()
                } else {
                    Toast.makeText(this, r, Toast.LENGTH_LONG).show()
                }
            }
            .setNegativeButton(Dil.t("Vazgeç"), null)
            .show()
    }

    /** Paketin kendi adı; yoksa klasör adı. */
    private fun karakterAdi(key: String): String {
        val ad = try {
            JSONObject(File(filesDir, "kediler/$key/kedi.json").readText()).optString("name")
        } catch (e: Throwable) {
            ""
        }
        return ad.ifBlank { key.replaceFirstChar { it.uppercase() } }
    }

    private fun gorselSec() {
        val i = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/*"
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        try {
            startActivityForResult(i, ISTEK_GORSEL)
        } catch (e: Exception) {
            Toast.makeText(this, Dil.t("Görsel seçici açılamadı"), Toast.LENGTH_SHORT).show()
        }
    }

    private fun gorseliKaldir() {
        prefs.bgImageUri = null
        gorselDurumuYenile()
    }

    private fun gorselDurumuYenile() {
        gorselDurum.text = Dil.t(if (prefs.bgImageUri == null) "Görsel yok, düz renk kullanılıyor." else "Görsel seçili.")
    }

    private fun olcekEtiketiniYaz(p: Int) {
        olcekEtiket.text = if (p == 0) Dil.t("Boyut: otomatik") else Dil.t("Boyut: {}x", p + 1)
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
                Toast.makeText(this, Dil.t("Duvar kağıdı seçici açılamadı"), Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun renkVurgula() {
        val secili = prefs.bgColor
        for ((v, renk) in renkDugmeleri) {
            v.isSelected = renk == secili
            v.background = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(renk)
                if (renk == secili) setStroke(dp(3), t.vurgu) else setStroke(dp(1), t.kartCizgi)
            }
        }
    }

    private fun sekmeSec(i: Int) {
        tazele()
        for ((k, s) in sayfalar.withIndex()) s.visibility = if (k == i) View.VISIBLE else View.GONE
        for ((k, tv) in navEtiketleri.withIndex()) {
            val secili = k == i
            tv.setTextColor(if (secili) t.vurguYazi else t.yaziSoluk)
            tv.setTypeface(Typeface.DEFAULT, if (secili) Typeface.BOLD else Typeface.NORMAL)
            tv.background = if (secili) yuvarlak(t.vurgu, dp(22)) else null
        }
    }

    // ---- Karakter kartlari ----

    private fun karakterleriDoldur() {
        val kap = karakterKapsayici ?: return
        kap.removeAllViews()
        val kok = File(filesDir, "kediler")
        val adlar = kok.listFiles()?.filter { File(it, "paketler/temel/runtime.json").exists() }?.map { it.name }?.sorted().orEmpty()
        val liste = if (adlar.isEmpty()) GOMULU else adlar
        altYazi?.text = altYaziMetni(adlar.map { karakterAdi(it) })
        for (pet in liste) {
            val kart = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER_HORIZONTAL
                background = cam(dp(24))
                setPadding(dp(14), dp(14), dp(14), dp(14))
            }
            val bmp = sprite(pet)
            val img = ImageView(this).apply {
                scaleType = ImageView.ScaleType.FIT_CENTER
                if (bmp != null) {
                    setImageDrawable(BitmapDrawable(resources, bmp).apply { setFilterBitmap(false) })
                }
            }
            kart.addView(img, LinearLayout.LayoutParams(dp(110), dp(110)))
            val ad = karakterAdi(pet)
            kart.setOnLongClickListener { karakterKaldirSor(pet, ad); true }
            kart.addView(yazi("", 16f, t.yazi, true).apply { text = ad; gravity = Gravity.CENTER; setPadding(0, dp(8), 0, 0) })
            kart.addView(yazi("Karakter", 12f, t.yaziSoluk, false).apply { gravity = Gravity.CENTER })
            if (pet !in GOMULU) {
                val kaldir = hap("Kaldır", false) { karakterKaldirSor(pet, ad) }
                kaldir.contentDescription = Dil.t("{} karakterini kaldır", ad)
                kart.addView(kaldir, ust(dp(8)))
                val offer = catalogue.firstOrNull { it.key == pet }
                // Fetched for an older version of the app: the new one may bring new movements.
                if (offer != null && prefs.characterVersion(pet).let { it.isNotEmpty() && it != surum() }) {
                    kart.addView(downloadButton(offer, "Güncelle"), ust(dp(8)))
                }
            }
            kap.addView(kart, LinearLayout.LayoutParams(dp(150), ViewGroup.LayoutParams.WRAP_CONTENT).apply { rightMargin = dp(12) })
        }
        for (o in catalogue.filter { it.key !in liste }) {
            kap.addView(offerCard(o), LinearLayout.LayoutParams(dp(150), ViewGroup.LayoutParams.WRAP_CONTENT).apply { rightMargin = dp(12) })
        }
    }

    /** A character that can be downloaded from the release page. */
    private class Offer(val key: String, val name: String, val mb: Int, val picture: Bitmap?)

    private val catalogue: List<Offer> by lazy {
        try {
            val list = org.json.JSONArray(Native.catalogue())
            (0 until list.length()).map { list.getJSONObject(it) }.map { o ->
                val hex = o.getString("sheet")
                val png = ByteArray(hex.length / 2) { ((Character.digit(hex[it * 2], 16) shl 4) + Character.digit(hex[it * 2 + 1], 16)).toByte() }
                val sheet = BitmapFactory.decodeByteArray(png, 0, png.size)
                val picture = sheet?.let { Bitmap.createBitmap(it, 0, 0, min(o.getInt("w"), it.width), min(o.getInt("h"), it.height)) }
                Offer(o.getString("key"), o.getString("name"), o.getInt("mb"), picture)
            }
        } catch (e: Throwable) {
            emptyList()
        }
    }

    private fun offerCard(o: Offer): View {
        val card = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            background = cam(dp(24))
            setPadding(dp(14), dp(14), dp(14), dp(14))
        }
        val img = ImageView(this).apply {
            scaleType = ImageView.ScaleType.FIT_CENTER
            alpha = 0.55f
            if (o.picture != null) setImageDrawable(BitmapDrawable(resources, o.picture).apply { setFilterBitmap(false) })
        }
        card.addView(img, LinearLayout.LayoutParams(dp(110), dp(110)))
        card.addView(yazi("", 16f, t.yazi, true).apply { text = o.name; gravity = Gravity.CENTER; setPadding(0, dp(8), 0, 0) })
        card.addView(yazi("", 12f, t.yaziSoluk, false).apply { text = Dil.t("{} MB, internetten", o.mb); gravity = Gravity.CENTER })
        card.addView(downloadButton(o, "İndir"), ust(dp(8)))
        return card
    }

    private fun downloadButton(o: Offer, label: String): TextView {
        val button = hap(label, true) {}
        button.contentDescription = Dil.t("{} karakterini indir", o.name)
        if (Updater.isLoading(o.key)) {
            button.text = Dil.t("İndiriliyor...")
            button.isEnabled = false
        }
        button.setOnClickListener {
            button.isEnabled = false
            button.text = Dil.t("İndiriliyor...")
            val version = surum()
            Updater.character(this, o.key, version, { button.text = Dil.t("İndiriliyor %{}", it) }) { file ->
                if (file != null) installDownloaded(o, file, version)
                // The screen may have been closed in the meantime; the character is installed anyway.
                if (!isDestroyed) karakterleriDoldur()
            }
        }
        return button
    }

    private fun installDownloaded(o: Offer, file: File, version: String) {
        val app = applicationContext
        val text = try {
            val dir = app.filesDir.absolutePath
            val installed = File(app.filesDir, "kediler/${o.key}/paketler/temel/runtime.json").exists()
            // The same file again changes nothing and is no mistake.
            val r = when {
                !installed -> Native.importCharacter(dir, file.absolutePath)
                Native.characterUpdate(dir, file.absolutePath).isEmpty() -> "ok:"
                else -> Native.updateCharacter(dir, file.absolutePath)
            }
            if (r.startsWith("ok:")) {
                prefs.setCharacterVersion(o.key, version)
                prefs.charactersChanged()
                Dil.t("{} geldi", o.name)
            } else r
        } catch (e: Throwable) {
            Dil.t("Eklenemedi: {}", e.message)
        } finally {
            file.delete()
        }
        Toast.makeText(app, text, Toast.LENGTH_LONG).show()
    }

    /** Ana sayfanin alt yazisi, kurulu karakter adlarindan. */
    private fun altYaziMetni(adlar: List<String>): String {
        val kim = when {
            adlar.isEmpty() -> Dil.t("karakterlerin")
            adlar.size == 1 -> adlar[0]
            adlar.size <= 3 -> Dil.t("{} ve {}", adlar.dropLast(1).joinToString(", "), adlar.last())
            else -> Dil.t("{} ve diğerleri", adlar.take(2).joinToString(", "))
        }
        return Dil.t("Ana ekranında {} yaşasın", kim)
    }

    private fun sprite(pet: String): Bitmap? {
        try {
            val base = File(filesDir, "kediler/$pet/paketler/temel")
            val clips = JSONObject(File(base, "runtime.json").readText()).getJSONObject("clips")
            val c = clips.optJSONObject("sit_breath") ?: clips.optJSONObject("sit") ?: return null
            val sheet = BitmapFactory.decodeFile(File(base, c.getString("sheet")).path) ?: return null
            val fw = min(c.getInt("frame_w"), sheet.width)
            val fh = min(c.getInt("frame_h"), sheet.height)
            return Bitmap.createBitmap(sheet, 0, 0, fw, fh)
        } catch (e: Throwable) {
            return null
        }
    }

    // ---- Yapi tasi fonksiyonlari ----

    private fun sistemCubuklari() {
      try {
        window.setBackgroundDrawable(android.graphics.drawable.ColorDrawable(t.zeminUst))
        val koyuZemin = t.koyu
        if (Build.VERSION.SDK_INT >= 30) {
            val c = window.insetsController
            val acik = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            c?.setSystemBarsAppearance(if (koyuZemin) 0 else acik, acik)
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility =
                if (koyuZemin) 0 else (View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR)
        }
      } catch (e: Throwable) {
      }
    }

    private fun sayfaKok(): LinearLayout = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(16), dp(8), dp(16), dp(8))
    }

    private fun ust(m: Int): LinearLayout.LayoutParams {
        val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        lp.topMargin = m
        return lp
    }

    private fun baslik(s: String): TextView = yazi(s, 18f, t.yazi, true).apply { setPadding(dp(4), 0, 0, 0) }

    private fun altBaslik(s: String): TextView = yazi(s, 15f, t.yazi, true).apply { setPadding(0, dp(14), 0, dp(4)) }

    /** [s] sozlukten cevrilir; karakter adi gibi sozlukte olmayan yazi degismez. */
    private fun yazi(s: String, sp: Float, renk: Int, kalin: Boolean): TextView = TextView(this).apply {
        text = Dil.t(s)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        setTextColor(renk)
        if (kalin) setTypeface(Typeface.DEFAULT, Typeface.BOLD)
    }

    private fun yuvarlak(renk: Int, r: Int): GradientDrawable = GradientDrawable().apply {
        shape = GradientDrawable.RECTANGLE
        cornerRadius = r.toFloat()
        setColor(renk)
    }

    /** Yari saydam cam kart zemini. */
    private fun cam(r: Int): GradientDrawable = yuvarlak(t.kart, r).also { it.setStroke(dp(1), t.kartCizgi) }

    /** Kutuyu cam kart yapar ve ic bosluk verir. */
    private fun cam(k: LinearLayout, r: Int): LinearLayout {
        k.background = cam(r)
        k.setPadding(dp(18), dp(10), dp(18), dp(14))
        return k
    }

    /** Buyuk dolu dugme. */
    private fun anaDugme(metin: String, tikla: () -> Unit): TextView = TextView(this).apply {
        text = Dil.t(metin)
        gravity = Gravity.CENTER
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        setTypeface(Typeface.DEFAULT, Typeface.BOLD)
        setTextColor(t.vurguYazi)
        background = yuvarlak(t.vurgu, dp(26))
        isClickable = true
        setOnClickListener { tikla() }
    }

    private fun hap(metin: String, dolu: Boolean, tikla: () -> Unit): TextView = TextView(this).apply {
        text = Dil.t(metin)
        gravity = Gravity.CENTER
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        setTypeface(Typeface.DEFAULT, Typeface.BOLD)
        setTextColor(if (dolu) t.vurguYazi else t.vurgu)
        background = GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dp(22).toFloat()
            if (dolu) setColor(t.vurgu) else {
                setColor(Color.TRANSPARENT)
                setStroke(dp(2), t.vurgu)
            }
        }
        setPadding(dp(18), dp(10), dp(18), dp(10))
        minHeight = dp(48)
        isClickable = true
        setOnClickListener { tikla() }
    }

    /** Ikonlu acilip kapanan kare kutucuk. Acik: vurgu rengiyle parlar. */
    private fun kutucuk(simge: String, ad: String, oku: () -> Boolean, yaz: (Boolean) -> Unit): View {
        val k = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(dp(4), dp(12), dp(4), dp(10))
            isClickable = true
        }
        val ikon = yazi(simge, 24f, t.yazi, false).apply { gravity = Gravity.CENTER }
        val etiket = yazi(ad, 12f, t.yaziSoluk, false).apply { gravity = Gravity.CENTER; setPadding(0, dp(4), 0, 0) }
        k.addView(ikon)
        k.addView(etiket)
        var durum = oku()
        fun boya() {
            k.background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(20).toFloat()
                setColor(if (durum) t.vurguAcik else t.kart)
                setStroke(dp(if (durum) 2 else 1), if (durum) t.vurgu else t.kartCizgi)
            }
            etiket.setTextColor(if (durum) t.vurgu else t.yaziSoluk)
            etiket.setTypeface(Typeface.DEFAULT, if (durum) Typeface.BOLD else Typeface.NORMAL)
            ikon.alpha = if (durum) 1f else 0.55f
        }
        k.setOnClickListener {
            durum = !durum
            boya()
            yaz(durum)
        }
        boya()
        tazeleyiciler.add {
            durum = oku()
            boya()
        }
        return k
    }

    /** Kutucuklari esit genislikte satirlara dizer. */
    private fun izgara(ogeler: List<View>, sutun: Int): LinearLayout {
        val kap = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        var i = 0
        while (i < ogeler.size) {
            val satir = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            for (j in 0 until sutun) {
                val v = if (i + j < ogeler.size) ogeler[i + j] else View(this)
                val lp = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
                lp.setMargins(dp(4), dp(4), dp(4), dp(4))
                satir.addView(v, lp)
            }
            kap.addView(satir)
            i += sutun
        }
        return kap
    }

    private fun anahtar(ana: LinearLayout, baslik: String, aciklama: String, oku: () -> Boolean, yaz: (Boolean) -> Unit): View {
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
            minWidth = dp(48)
            minHeight = dp(48)
            contentDescription = Dil.t(baslik)
        }
        tazeleyiciler.add {
            // Dinleyici kapaliyken guncelle: tazeleme ayara geri yazmasin.
            sw.setOnCheckedChangeListener(null)
            sw.isChecked = oku()
            sw.setOnCheckedChangeListener { _, c -> yaz(c) }
        }
        satir.addView(sw)
        ana.addView(satir)
        return satir
    }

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
        private const val ISTEK_KARAKTER = 1002
        private const val EN_BUYUK_PAKET = 32L * 1024 * 1024
        private const val K_COKME = "sonCokme"
        /** Uygulamayla gelen, kaldirilamayan karakterler (kedi-android/build.rs ile ayni). */
        private val GOMULU = listOf("hanim", "refik")
        private val RENKLER = intArrayOf(
            0xFFF3E9D8.toInt(), // krem
            0xFFF2D4DA.toInt(), // pembe
            0xFFE6DDF7.toInt(), // lavanta
            0xFFCFE0F2.toInt(), // gok
            0xFFCFE3C9.toInt(), // nane
            0xFFE6E6E6.toInt(), // acik gri
            0xFF1E2230.toInt(), // gece
        )
        /** RENKLER ile ayni sirada. */
        private val RENK_ADLARI = arrayOf("krem", "pembe", "lavanta", "gök mavisi", "nane yeşili", "açık gri", "gece mavisi")
    }
}
