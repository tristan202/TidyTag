package dk.tidytag.companion.core

/** Which Pocket Server APK on TidyTag's GitHub releases is an update (the app fetches the list). */
object Update {
    const val DOWNLOADS = "https://github.com/tristan202/TidyTag/releases/download/"
    private val APK = Regex("""(?:PocketServer|TidyTag-Companion)-(\d+(?:\.\d+)*)\.apk""")

    /** 1 if version a is higher than b, -1 if lower, 0 if equal ("2.1" == "2.1.0"). */
    fun compare(a: String, b: String): Int {
        val x = a.split('.').map { it.toIntOrNull() ?: 0 }
        val y = b.split('.').map { it.toIntOrNull() ?: 0 }
        for (i in 0 until maxOf(x.size, y.size)) {
            val d = x.getOrElse(i) { 0 }.compareTo(y.getOrElse(i) { 0 })
            if (d != 0) return d.coerceIn(-1, 1)
        }
        return 0
    }

    /**
     * The highest Pocket Server APK above `current`, as (version, url), from (asset name, download url)
     * pairs of published releases (no drafts or prereleases). Debug builds and URLs outside
     * TidyTag's own releases never count.
     */
    fun pick(assets: List<Pair<String, String>>, current: String): Pair<String, String>? =
        assets.mapNotNull { (name, url) ->
            val v = APK.matchEntire(name)?.groupValues?.get(1)
            if (v != null && url.startsWith(DOWNLOADS)) v to url else null
        }.filter { compare(it.first, current) > 0 }
            .maxWithOrNull { a, b -> compare(a.first, b.first) }
}
