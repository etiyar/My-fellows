package com.etiyar.kedimasaustu

import android.app.Activity
import android.app.WallpaperManager
import android.content.ComponentName
import android.content.Intent
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast

class AyarActivity : Activity() {

    private lateinit var prefs: Prefs
    private lateinit var olcekEtiket: TextView
    private lateinit var boslukEtiket: TextView
    private lateinit var gorselDurum: TextView
    private val renkDugmeleri = mutableListOf<Pair<View, Int>>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        prefs = Prefs(this)
        title = getString(R.string.app_name)

        val kok = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(16), dp(20), dp(24))
        }

        kok.addView(TextView(this).apply {
            text = getString(R.string.app_name)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 26f)
            setTextColor(Color.BLACK)
        })
        kok.addView(bilgi("Kediler ana ekranda yaşar. Boş bir yere dokununca tepki verirler (launcher destekliyorsa)."))

        // Arka plan rengi
        kok.addView(baslik("Arka plan rengi"))
        val renkSatiri = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        for (renk in RENKLER) {
            val v = View(this)
            val lp = LinearLayout.LayoutParams(0, dp(44), 1f)
            lp.setMargins(dp(3), dp(4), dp(3), dp(4))
            v.layoutParams = lp
            v.setOnClickListener {
                prefs.bgColor = renk
                renkVurgula()
            }
            renkDugmeleri.add(Pair(v, renk))
            renkSatiri.addView(v)
        }
        kok.addView(renkSatiri)
        renkVurgula()

        // Arka plan görseli
        kok.addView(baslik("Arka plan görseli"))
        gorselDurum = bilgi("")
        kok.addView(gorselDurum)
        val gorselSatiri = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        gorselSatiri.addView(Button(this).apply {
            text = "Görsel seç"
            setOnClickListener { gorselSec() }
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        gorselSatiri.addView(Button(this).apply {
            text = "Görseli kaldır"
            setOnClickListener { gorseliKaldir() }
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        kok.addView(gorselSatiri)
        gorselDurumuYenile()

        // Ölçek
        kok.addView(baslik("Kedi boyutu"))
        olcekEtiket = bilgi("")
        kok.addView(olcekEtiket)
        val olcekBar = SeekBar(this).apply {
            max = 5
            progress = if (prefs.scaleOverride == 0) 0 else prefs.scaleOverride - 1
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                    olcekEtiketiniYaz(p)
                }

                override fun onStartTrackingTouch(sb: SeekBar?) {}

                override fun onStopTrackingTouch(sb: SeekBar?) {
                    val p = sb?.progress ?: 0
                    prefs.scaleOverride = if (p == 0) 0 else p + 1
                }
            })
        }
        kok.addView(olcekBar)
        olcekEtiketiniYaz(olcekBar.progress)

        // Alt boşluk
        kok.addView(baslik("Alt boşluk"))
        boslukEtiket = bilgi("")
        kok.addView(boslukEtiket)
        val boslukBar = SeekBar(this).apply {
            max = 200
            progress = prefs.bottomMarginDp.coerceIn(0, 200)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                    boslukEtiket.text = "Dock'un üstünden: $p dp"
                }

                override fun onStartTrackingTouch(sb: SeekBar?) {}

                override fun onStopTrackingTouch(sb: SeekBar?) {
                    prefs.bottomMarginDp = sb?.progress ?: 72
                }
            })
        }
        kok.addView(boslukBar)
        boslukEtiket.text = "Dock'un üstünden: ${boslukBar.progress} dp"

        // Zemin gölgesi
        val golge = Switch(this).apply {
            text = "Zemin gölgesi"
            isChecked = prefs.shadowPct > 0
            setOnCheckedChangeListener { _, c -> prefs.shadowPct = if (c) 35 else 0 }
        }
        val golgeLp = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        )
        golgeLp.topMargin = dp(16)
        kok.addView(golge, golgeLp)

        // Davranış özellikleri
        val ozBaslik = TextView(this).apply {
            text = "Kedi davranışları"
            textSize = 18f
        }
        val ozBaslikLp = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        )
        ozBaslikLp.topMargin = dp(16)
        kok.addView(ozBaslik, ozBaslikLp)
        data class Oz(val ad: String, val oku: () -> Boolean, val yaz: (Boolean) -> Unit)
        for (oz in listOf(
            Oz("Birbirleriyle selamlaşma, yalama, oyun", { prefs.featPair }, { prefs.featPair = it }),
            Oz("Kendi kendine bakım (yalanma, kuyruk, kulak)", { prefs.featCare }, { prefs.featCare = it }),
            Oz("Saate ve piline göre davranış", { prefs.featClock }, { prefs.featClock = it }),
            Oz("Şarja takınca elektrik şoku", { prefs.featShock }, { prefs.featShock = it }),
            Oz("Gece hafif kararma", { prefs.featDim }, { prefs.featDim = it }),
        )) {
            val anahtar = Switch(this).apply {
                text = oz.ad
                isChecked = oz.oku()
                setOnCheckedChangeListener { _, c -> oz.yaz(c) }
            }
            val lp = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            )
            lp.topMargin = dp(8)
            kok.addView(anahtar, lp)
        }

        // Objeler: her biri ayrı anahtar
        val objBaslik = TextView(this).apply {
            text = "Objeler"
            textSize = 18f
        }
        val baslikLp = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        )
        baslikLp.topMargin = dp(16)
        kok.addView(objBaslik, baslikLp)
        for ((id, ad) in listOf(
            "yatak" to "Yatak",
            "mama" to "Mama kabı",
            "su" to "Su kabı",
            "kutu" to "Karton kutu",
            "direk" to "Tırmalama direği",
            "gunes" to "Güneş lekesi",
            "kelebek" to "Kelebek",
        )) {
            val anahtar = Switch(this).apply {
                text = ad
                isChecked = prefs.objectOn(id)
                setOnCheckedChangeListener { _, c -> prefs.setObject(id, c) }
            }
            val lp = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
            )
            lp.topMargin = dp(8)
            kok.addView(anahtar, lp)
        }

        // Duvar kağıdı olarak ayarla
        val ayarla = Button(this).apply {
            text = "Duvar kağıdı olarak ayarla"
            setOnClickListener { duvarKagidiOlarakAyarla() }
        }
        val ayarlaLp = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
        )
        ayarlaLp.topMargin = dp(24)
        kok.addView(ayarla, ayarlaLp)

        // Android 15 ve üstünde kenardan kenara çizim zorunlu: sistem çubukları içeriği örtmesin.
        setContentView(ScrollView(this).apply {
            fitsSystemWindows = true
            addView(kok)
        })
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
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(8).toFloat()
                setColor(renk)
                if (renk == secili) {
                    setStroke(dp(3), Color.parseColor("#444444"))
                } else {
                    setStroke(dp(1), Color.parseColor("#999999"))
                }
            }
            v.background = g
        }
    }

    private fun baslik(t: String): TextView = TextView(this).apply {
        text = t
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 17f)
        setTextColor(Color.BLACK)
        setPadding(0, dp(18), 0, dp(2))
    }

    private fun bilgi(t: String): TextView = TextView(this).apply {
        text = t
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        setTextColor(Color.DKGRAY)
        gravity = Gravity.START
        setPadding(0, dp(4), 0, dp(4))
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    companion object {
        private const val ISTEK_GORSEL = 1001
        private val RENKLER = intArrayOf(
            0xFFF3E9D8.toInt(), // krem
            0xFFE6E6E6.toInt(), // acik gri
            0xFF1E2230.toInt(), // gece
            0xFFCFE3C9.toInt(), // nane
            0xFFCFE0F2.toInt(), // gok
            0xFFF2D4DA.toInt(), // pembe
        )
    }
}
