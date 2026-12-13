package dk.tidytag.companion

import android.Manifest
import android.app.AlertDialog
import android.content.Intent
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.provider.Settings
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.Switch
import android.widget.TextView
import dk.tidytag.companion.core.TokenStore

/** The main screen: on/off and the paired PCs. Access steps only while access is missing. */
class MainActivity : Screen() {
    private lateinit var onOff: Switch
    private lateinit var dot: View
    private lateinit var title: TextView
    private lateinit var status: TextView
    private lateinit var accessCard: LinearLayout
    private lateinit var stepFiles: TextView
    private lateinit var stepTrash: TextView
    private lateinit var grant: Button
    private lateinit var pcs: LinearLayout
    private lateinit var addPc: Button
    private val handler = Handler(Looper.getMainLooper())
    private var toggledAt = 0L // when the switch was last used: the service needs a moment to start or stop
    private var syncing = false // the switch is set to the server's state, not by the user
    private val updater by lazy { Updater(this) }
    private var shownPcs: List<Any>? = null // what the PC list shows: it is rebuilt only when this changes
    private var pairing: PairingDialog? = null
    private val refresh = object : Runnable {
        override fun run() { update(); handler.postDelayed(this, 1000) }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = page()
        val top = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        top.addView(text(26f, bold = true).apply { text = getString(R.string.app_name); setPadding(dp(4), dp(16), 0, dp(4)) },
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        top.addView(ImageButton(this).apply {
            setImageResource(R.drawable.ic_settings)
            imageTintList = android.content.res.ColorStateList.valueOf(color(R.color.muted))
            background = null
            contentDescription = getString(R.string.settings)
            setOnClickListener { startActivity(Intent(this@MainActivity, SettingsActivity::class.java)) }
        }, LinearLayout.LayoutParams(dp(48), dp(48)).apply { topMargin = dp(12) })
        root.addView(top)

        // status: coloured dot, Klar/Slukket, switch
        val statusCard = card(root)
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        dot = View(this)
        row.addView(dot, LinearLayout.LayoutParams(dp(14), dp(14)).apply { marginEnd = dp(12) })
        title = text(22f, bold = true)
        row.addView(title, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        onOff = switch().apply {
            setOnCheckedChangeListener { _, on ->
                if (syncing) return@setOnCheckedChangeListener
                toggledAt = System.currentTimeMillis()
                val i = Intent(this@MainActivity, CompanionService::class.java)
                if (on) startForegroundService(i) else stopService(i)
                // this@MainActivity: inside apply, a bare "handler" is the Switch's View.getHandler() (null)
                this@MainActivity.handler.postDelayed({ update() }, 300)
            }
        }
        row.addView(onOff)
        statusCard.addView(row)
        status = text(15f, R.color.muted).apply { setPadding(0, dp(8), 0, 0) }
        statusCard.addView(status)

        // access: two steps, one button for the next missing one
        accessCard = card(root)
        heading(accessCard, R.string.access_title)
        stepFiles = text(16f); accessCard.addView(stepFiles)
        stepTrash = text(16f).apply { setPadding(0, dp(6), 0, dp(12)) }; accessCard.addView(stepTrash)
        grant = button("", true) { askAccess() }
        accessCard.addView(grant, LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(48)))

        // paired PCs, and pairing a new one
        val pcCard = card(root)
        heading(pcCard, R.string.paired_pcs)
        pcs = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        pcCard.addView(pcs)
        addPc = button(getString(R.string.add_pc), true) { CompanionService.server?.let { pairing = PairingDialog(it.tokens) } }
        pcCard.addView(addPc, LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(44)).apply { topMargin = dp(12) })

        show(root)
        requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
    }

    override fun onResume() {
        super.onResume()
        syncing = true
        onOff.isChecked = CompanionService.server != null
        syncing = false
        shownPcs = null
        handler.post(refresh)
        updater.maybeCheck()
    }

    override fun onPause() {
        handler.removeCallbacks(refresh)
        // pairing only while its dialog is open on this screen: nobody on the network can try codes meanwhile
        pairing?.dialog?.dismiss()
        super.onPause()
    }

    /**
     * The pairing code, shown while pairing is open: it opens with the dialog and closes with it,
     * after five wrong codes, or when the PC has paired.
     */
    private inner class PairingDialog(val tokens: TokenStore) {
        val before = tokens.paired().size
        val code = text(44f, R.color.accent, true).apply {
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            letterSpacing = 0.1f
            gravity = Gravity.CENTER
        }
        val dialog: AlertDialog

        init {
            val box = LinearLayout(this@MainActivity).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(24), dp(8), dp(24), 0) }
            box.addView(code)
            box.addView(text(14f, R.color.muted).apply { text = getString(R.string.code_hint); setPadding(0, dp(8), 0, 0) })
            tokens.openPairing(10 * 60 * 1000L)
            dialog = AlertDialog.Builder(this@MainActivity)
                .setTitle(R.string.code_title)
                .setView(box)
                .setNegativeButton(android.R.string.cancel, null)
                .setOnDismissListener { tokens.closePairing(); pairing = null }
                .show()
            refresh()
        }

        fun refresh() {
            val c = tokens.pairingCode
            code.text = if (c.length == 6) c.substring(0, 3) + " " + c.substring(3) else c
            if (!tokens.pairingOpen() || tokens.paired().size > before) dialog.dismiss()
        }
    }

    // the running server's list, else the file: looked up on each use, as the server can start or stop meanwhile
    private fun tokens(): TokenStore = CompanionService.server?.tokens ?: CompanionService.tokens(this)

    private fun rename(token: String, name: String) {
        val field = EditText(this).apply {
            setText(name)
            setSelectAllOnFocus(true)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        }
        val box = LinearLayout(this).apply { setPadding(dp(20), dp(8), dp(20), 0); addView(field, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT)) }
        AlertDialog.Builder(this)
            .setTitle(R.string.rename)
            .setView(box)
            .setPositiveButton(android.R.string.ok) { _, _ -> tokens().rename(token, field.text.toString()); update() }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
        field.requestFocus()
    }

    // removing a PC means pairing it again, so a stray tap must not do it
    private fun confirmRemove(token: String, name: String) {
        AlertDialog.Builder(this)
            .setMessage(getString(R.string.remove_question, name.ifEmpty { "PC" }))
            .setPositiveButton(R.string.remove) { _, _ -> tokens().remove(token); update() }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    private fun hasFiles() = Environment.isExternalStorageManager()
    private fun hasTrash() = MediaStore.canManageMedia(this)

    private fun askAccess() {
        val intent = if (!hasFiles())
            Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName"))
        else
            Intent(Settings.ACTION_REQUEST_MANAGE_MEDIA, Uri.parse("package:$packageName"))
        startActivity(intent)
    }

    private fun update() {
        val s = CompanionService.server
        val files = hasFiles()
        val trash = hasTrash()
        val ready = files && trash

        accessCard.visibility = if (ready) View.GONE else View.VISIBLE
        stepFiles.text = (if (files) "✓  " else "1.  ") + getString(R.string.step_files)
        stepFiles.setTextColor(color(if (files) R.color.accent else R.color.text))
        stepTrash.text = (if (trash) "✓  " else "2.  ") + getString(R.string.step_trash)
        stepTrash.setTextColor(color(if (trash) R.color.accent else R.color.text))
        grant.text = getString(if (!files) R.string.grant_files else R.string.grant_trash)

        val on = s != null && ready
        title.text = getString(if (on) R.string.title_on else R.string.title_off)
        dot.background = GradientDrawable().apply {
            shape = GradientDrawable.OVAL; setColor(color(if (on) R.color.accent else R.color.off))
        }
        status.text = getString(when {
            !ready -> R.string.status_no_access
            s == null -> R.string.status_off
            else -> R.string.status_on
        })
        // switched off elsewhere (the notification, or after long idle): the switch follows
        if (onOff.isChecked != (s != null) && System.currentTimeMillis() - toggledAt > 3000) {
            syncing = true
            onOff.isChecked = s != null
            syncing = false
        }

        // a new PC can be paired while the phone is on and has access
        addPc.visibility = if (on) View.VISIBLE else View.GONE
        pairing?.let { if (it.tokens !== s?.tokens) it.dialog.dismiss() else it.refresh() }

        val paired = tokens().paired()
        // rebuilt only on a change, so a tap on a button is not lost to the refresh each second
        if (paired != shownPcs) {
            shownPcs = paired
            pcs.removeAllViews()
            if (paired.isEmpty()) pcs.addView(text(16f, R.color.muted).apply { text = getString(R.string.no_pcs) })
            for (pc in paired) {
                val row = LinearLayout(this).apply {
                    orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(4), 0, dp(4))
                }
                val label = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
                label.addView(text(16f).apply { text = pc.name.ifEmpty { "PC" } })
                label.addView(text(13f, R.color.muted).apply {
                    text = if (pc.lastUsed > 0)
                        getString(R.string.last_used, android.text.format.DateFormat.getDateFormat(this@MainActivity).format(java.util.Date(pc.lastUsed)))
                    else getString(R.string.not_used)
                })
                row.addView(label, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
                row.addView(button(getString(R.string.rename), false) { rename(pc.token, pc.name) },
                    LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(40)).apply { marginEnd = dp(8) })
                row.addView(button(getString(R.string.remove), false) { confirmRemove(pc.token, pc.name) },
                    LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(40)))
                pcs.addView(row)
            }
        }
    }
}
