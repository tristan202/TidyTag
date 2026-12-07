package dk.tidytag.companion

import android.app.Activity
import android.content.res.ColorStateList
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Switch
import android.widget.TextView

/** The app's look, shared by its screens: cards of text, buttons and switches. */
abstract class Screen : Activity() {
    protected fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
    protected fun color(id: Int) = getColor(id)

    protected fun text(size: Float, colorId: Int = R.color.text, bold: Boolean = false) = TextView(this).apply {
        textSize = size
        setTextColor(color(colorId))
        if (bold) typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
    }

    protected fun card(parent: LinearLayout) = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(20), dp(18), dp(20), dp(18))
        background = GradientDrawable().apply { cornerRadius = dp(20).toFloat(); setColor(color(R.color.card)) }
        parent.addView(this, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) })
    }

    protected fun heading(parent: LinearLayout, id: Int) =
        parent.addView(text(14f, R.color.muted, true).apply { text = getString(id); setPadding(0, 0, 0, dp(8)) })

    protected fun button(label: String, filled: Boolean, onClick: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        stateListAnimator = null
        setTextColor(color(if (filled) R.color.on_accent else R.color.accent))
        background = GradientDrawable().apply {
            cornerRadius = dp(24).toFloat()
            if (filled) setColor(color(R.color.accent)) else setColor(color(R.color.accent_soft))
        }
        setPadding(dp(20), 0, dp(20), 0)
        setOnClickListener { onClick() }
    }

    protected fun switch() = Switch(this).apply {
        val states = arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf())
        thumbTintList = ColorStateList(states, intArrayOf(color(R.color.accent), color(R.color.card)))
        trackTintList = ColorStateList(states, intArrayOf((color(R.color.accent) and 0xFFFFFF) or 0x66000000.toInt(), color(R.color.off)))
    }

    protected fun page() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), dp(8), dp(16), dp(24)) }

    /** Shows the page scrollable; Android 15 draws apps edge to edge, so it keeps clear of the system bars. */
    protected fun show(root: View) {
        val scroll = ScrollView(this).apply { addView(root) }
        scroll.setOnApplyWindowInsetsListener { v, insets ->
            val bars = insets.getInsets(WindowInsets.Type.systemBars())
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            insets
        }
        setContentView(scroll)
    }
}
