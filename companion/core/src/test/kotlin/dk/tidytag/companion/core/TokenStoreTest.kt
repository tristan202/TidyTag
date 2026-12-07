package dk.tidytag.companion.core

import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.io.TempDir
import java.io.File

class TokenStoreTest {
    @TempDir
    lateinit var dir: File
    private val file get() = File(dir, "tokens.txt")

    @Test
    fun oldTwoFieldLinesLoadWithLastUsedZero() {
        file.writeText("t1\tLAPTOP\nt2\tPC\tjunk\n")
        val s = TokenStore(file)
        assertEquals(listOf(PairedPc("t1", "LAPTOP", 0), PairedPc("t2", "PC", 0)), s.paired())
        assertTrue(s.isValid("t1"))
    }

    @Test
    fun addRecordsNowAndSurvivesAReload() {
        TokenStore(file).add("t", "TidyTag (LAPTOP)", 1_000)
        assertEquals(listOf(PairedPc("t", "TidyTag (LAPTOP)", 1_000)), TokenStore(file).paired())
    }

    @Test
    fun tabsAndNewlinesInANameBecomeSpaces() {
        TokenStore(file).add("t", "a\tb\nc", 1)
        assertEquals("a b c", TokenStore(file).paired()[0].name)
    }

    @Test
    fun touchSavesOnceADay() {
        val s = TokenStore(file)
        s.add("t", "x", 0)
        val saved = file.readText()
        s.touch("t", 1_000) // same UTC day
        assertEquals(saved, file.readText())
        assertEquals(1_000L, s.paired()[0].lastUsed)
        s.touch("t", 86_400_000 + 5)
        assertEquals(86_400_005L, TokenStore(file).paired()[0].lastUsed)
    }

    @Test
    fun renameKeepsTokenAndLastUsedAndSurvivesAReload() {
        val s = TokenStore(file)
        s.add("t", "TidyTag (LAPTOP)", 7)
        s.rename("t", " Stue-pc\t ")
        assertEquals(listOf(PairedPc("t", "Stue-pc", 7)), TokenStore(file).paired())
        s.rename("nope", "x")
        assertEquals(1, s.paired().size)
    }

    @Test
    fun touchOfAnUnknownTokenDoesNothing() {
        val s = TokenStore(file)
        s.touch("nope", 5)
        assertTrue(s.paired().isEmpty())
        assertFalse(file.exists())
    }
}
