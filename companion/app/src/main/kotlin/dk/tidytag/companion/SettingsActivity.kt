package dk.tidytag.companion

import android.app.AlertDialog
import android.app.LocaleManager
import android.os.Build
import android.os.Bundle
import android.os.LocaleList
import android.view.Gravity
import android.widget.LinearLayout

/** Language and updates, away from the main screen. */
class SettingsActivity : Screen() {
    private val updater by lazy { Updater(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = page()
        root.addView(text(26f, bold = true).apply { text = getString(R.string.settings); setPadding(dp(4), dp(16), 0, dp(4)) })

        // language: Android 13+ keeps a per-app language; older phones follow the phone's language
        if (Build.VERSION.SDK_INT >= 33) {
            val langCard = card(root)
            heading(langCard, R.string.language)
            val current = getSystemService(LocaleManager::class.java).applicationLocales
            val tag = if (current.isEmpty) "" else current[0].language
            val choice = LANGUAGES.indexOfFirst { it.first == tag }.coerceAtLeast(0)
            langCard.addView(button(languageName(choice), false) { pickLanguage(choice) },
                LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(44)))
        }

        // battery: the server switches itself off after a while without use
        val powerCard = card(root)
        heading(powerCard, R.string.battery)
        val prefs = getSharedPreferences("settings", MODE_PRIVATE)
        val offRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        offRow.addView(text(16f).apply { text = getString(R.string.auto_off) },
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        offRow.addView(switch().apply {
            isChecked = prefs.getBoolean("autoOff", true)
            setOnCheckedChangeListener { _, on -> prefs.edit().putBoolean("autoOff", on).apply() }
        })
        powerCard.addView(offRow)

        // updates: automatic check on/off, check now, this version
        val updCard = card(root)
        heading(updCard, R.string.updates)
        val autoRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        autoRow.addView(text(16f).apply { text = getString(R.string.auto_update) },
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        autoRow.addView(switch().apply {
            isChecked = updater.auto
            setOnCheckedChangeListener { _, on -> updater.auto = on }
        })
        updCard.addView(autoRow)
        updCard.addView(button(getString(R.string.check_now), false) { updater.check(true) },
            LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(44)).apply { topMargin = dp(8) })
        updCard.addView(text(13f, R.color.muted).apply { text = getString(R.string.version, updater.current); setPadding(0, dp(8), 0, 0) })

        show(root)
    }

    // back from Android's "install unknown apps" setting: the update goes on
    override fun onResume() {
        super.onResume()
        updater.resumeAfterPermission()
    }

    private companion object {
        // "" = the phone's language; the others are shown in their own language
        val LANGUAGES = listOf("" to "", "en" to "English", "da" to "Dansk", "de" to "Deutsch",
            "es" to "Español", "fr" to "Français", "it" to "Italiano", "sv" to "Svenska")
    }

    private fun languageName(i: Int) = if (i == 0) getString(R.string.phone_language) else LANGUAGES[i].second

    private fun pickLanguage(current: Int) {
        val names = Array(LANGUAGES.size) { languageName(it) }
        AlertDialog.Builder(this)
            .setTitle(R.string.language)
            .setSingleChoiceItems(names, current) { dialog, i ->
                dialog.dismiss()
                // Android recreates the screens in the new language
                getSystemService(LocaleManager::class.java).applicationLocales =
                    if (i == 0) LocaleList.getEmptyLocaleList() else LocaleList.forLanguageTags(LANGUAGES[i].first)
            }
            .show()
    }
}
