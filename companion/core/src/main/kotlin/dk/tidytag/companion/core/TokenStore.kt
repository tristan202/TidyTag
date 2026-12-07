package dk.tidytag.companion.core

import java.io.File
import java.security.SecureRandom

/** A paired PC; lastUsed is epoch millis, 0 when unknown (paired before it was recorded). */
data class PairedPc(val token: String, val name: String, val lastUsed: Long)

/** Paired PCs and the current pairing code; kept in file when given (token\tname\tlastUsed lines). */
class TokenStore(private val file: File?) {
    private val random = SecureRandom()
    private val tokens = linkedMapOf<String, PairedPc>()
    var pairingCode: String = newCode()
        private set

    init {
        file?.takeIf { it.isFile }?.readLines()?.forEach { line ->
            val t = line.split('\t', limit = 3)
            if (t.size >= 2) tokens[t[0]] = PairedPc(t[0], t[1], t.getOrNull(2)?.toLongOrNull() ?: 0)
        }
    }

    @Synchronized fun isValid(token: String?): Boolean = token != null && tokens.containsKey(token)

    @Synchronized fun add(token: String, pcName: String = "", now: Long = System.currentTimeMillis()) {
        tokens[token] = PairedPc(token, clean(pcName), now)
        save()
    }

    /** The name the user gives a paired PC on the phone. */
    @Synchronized fun rename(token: String, name: String) {
        val pc = tokens[token] ?: return
        tokens[token] = pc.copy(name = clean(name).trim())
        save()
    }

    private fun clean(name: String) = name.replace(Regex("[\t\r\n]"), " ")

    /** A request with this token: kept in memory, saved only on the first use of a new (UTC) day. */
    @Synchronized fun touch(token: String, now: Long = System.currentTimeMillis()) {
        val pc = tokens[token] ?: return
        tokens[token] = pc.copy(lastUsed = now)
        if (pc.lastUsed / DAY != now / DAY) save()
    }

    @Synchronized fun remove(token: String) {
        tokens.remove(token)
        save()
    }

    @Synchronized fun paired(): List<PairedPc> = tokens.values.toList()

    @Synchronized fun rotateCode() { pairingCode = newCode() }

    // Pairing is only possible while the app's screen is open (and for a limit of wrong codes),
    // so nobody on the network can guess the 6 digits by trying them all.
    private var pairingUntil = 0L
    private var wrongCodes = 0

    @Synchronized fun openPairing(forMillis: Long) {
        pairingUntil = System.currentTimeMillis() + forMillis
        wrongCodes = 0
    }

    @Synchronized fun closePairing() { pairingUntil = 0 }

    @Synchronized fun pairingOpen(): Boolean = System.currentTimeMillis() < pairingUntil

    /** A wrong code: a new code, and pairing closes after five. */
    @Synchronized fun wrongCode() {
        rotateCode()
        if (++wrongCodes >= 5) closePairing()
    }

    /** For tests and the desktop runner. */
    @Synchronized fun setCode(code: String) { pairingCode = code }

    fun newToken(): String = ByteArray(24).also(random::nextBytes).joinToString("") { "%02x".format(it) }

    private fun newCode() = "%06d".format(random.nextInt(1_000_000))

    private fun save() {
        file?.writeText(tokens.values.joinToString("") { "${it.token}\t${it.name}\t${it.lastUsed}\n" })
    }

    private companion object { const val DAY = 86_400_000L }
}
