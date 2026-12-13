package dk.tidytag.companion.core

import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Test

class UpdateTest {
    private fun apk(v: String, tag: String = v) = "TidyTag-Companion-$v.apk" to "${Update.DOWNLOADS}$tag/TidyTag-Companion-$v.apk"

    @Test
    fun versionsCompareByNumberNotText() {
        assertEquals(1, Update.compare("2.10.0", "2.9.9"))
        assertEquals(0, Update.compare("2.1", "2.1.0"))
        assertEquals(-1, Update.compare("1.0", "2.0.2"))
    }

    @Test
    fun theHighestNewerApkIsPicked() {
        val assets = listOf(apk("2.0.2", "2.1.1"), "TidyTag-2.1.1-setup.exe" to "${Update.DOWNLOADS}2.1.1/x", apk("2.1.0"), apk("1.2.0"))
        assertEquals("2.1.0" to "${Update.DOWNLOADS}2.1.0/TidyTag-Companion-2.1.0.apk", Update.pick(assets, "2.0.2"))
    }

    @Test
    fun theNewNameAndTheOldNameAreBothUpdates() {
        val assets = listOf("PocketServer-2.2.0.apk" to "${Update.DOWNLOADS}2.2.0/PocketServer-2.2.0.apk", apk("2.1.4"))
        assertEquals("2.2.0" to "${Update.DOWNLOADS}2.2.0/PocketServer-2.2.0.apk", Update.pick(assets, "2.1.4"))
    }

    @Test
    fun noUpdateWhenCurrentIsNewestOrOnlyDebugOrForeignApks() {
        assertNull(Update.pick(listOf(apk("2.0.2")), "2.0.2"))
        assertNull(Update.pick(listOf("TidyTag-Companion-9.0.0-debug.apk" to "${Update.DOWNLOADS}9/x.apk"), "2.0.2"))
        assertNull(Update.pick(listOf("TidyTag-Companion-9.0.0.apk" to "https://evil.example/TidyTag-Companion-9.0.0.apk"), "2.0.2"))
    }
}
