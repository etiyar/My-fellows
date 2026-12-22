package com.etiyar.kedimasaustu

import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/** Bildirim panelindeki hızlı ayar kutucuğu: canlı modu açar ve kapatır. */
class CanliKutucuk : TileService() {
    override fun onStartListening() = goster(Prefs(this).liveMode)

    override fun onClick() {
        val p = Prefs(this)
        val yeni = !p.liveMode
        p.liveMode = yeni
        goster(yeni)
    }

    private fun goster(acik: Boolean) {
        val k = qsTile ?: return
        k.state = if (acik) Tile.STATE_ACTIVE else Tile.STATE_INACTIVE
        k.updateTile()
    }
}
