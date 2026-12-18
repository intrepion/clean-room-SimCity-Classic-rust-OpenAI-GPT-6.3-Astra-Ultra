package org.ebbstreet.game

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import java.io.File
import java.nio.ByteBuffer
import java.util.concurrent.Executors
import org.json.JSONObject

private const val IMPORT_DOCUMENT = 1
private const val EXPORT_DOCUMENT = 2
private val ink = Color.rgb(21, 51, 59)
private val paper = Color.rgb(255, 247, 227)
private val gold = Color.rgb(255, 200, 100)
private val teal = Color.rgb(27, 98, 97)

class MainActivity : Activity() {
    private val clock = Clock()
    private val handler = Handler(Looper.getMainLooper())
    private val worker = Executors.newSingleThreadExecutor()
    private val directory by lazy { File(filesDir, "charts") }
    private val saves by lazy { SaveFiles(directory) }
    private var exportName: String? = null
    private var chartKey: String? = null
    private var drawing = false
    private var mapUnavailable = false
    private var tick = 0L
    private lateinit var title: TextView
    private lateinit var stock: TextView
    private lateinit var forecast: TextView
    private lateinit var caption: TextView
    private lateinit var outcome: TextView
    private lateinit var play: Button
    private lateinit var chart: ImageView
    private lateinit var column: LinearLayout

    private fun dp(value: Int) = (value * resources.displayMetrics.density + 0.5f).toInt()

    private fun line(text: String, size: Float, bold: Boolean = false): TextView =
        TextView(this).also {
            it.text = text
            it.textSize = size
            it.setTextColor(ink)
            it.setPadding(dp(4), dp(5), dp(4), dp(5))
            if (bold) it.typeface = Typeface.DEFAULT_BOLD
            column.addView(it)
        }

    private fun row(makeButtons: LinearLayout.() -> Unit) {
        column.addView(LinearLayout(this).apply(makeButtons))
    }

    private fun LinearLayout.action(label: String, color: Int = teal, run: () -> Unit): Button {
        val button = Button(this@MainActivity).apply {
            isAllCaps = false
            text = label
            textSize = 15f
            setTextColor(if (color == gold) ink else paper)
            backgroundTintList = ColorStateList.valueOf(color)
            minHeight = dp(52)
            setPadding(dp(4), 0, dp(4), 0)
            setOnClickListener { run() }
        }
        addView(button, LinearLayout.LayoutParams(0, -2, 1f))
        return button
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        exportName = savedInstanceState?.getString("exportName")
        column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(12), dp(12), dp(12), dp(24))
        }
        val page = ScrollView(this).apply {
            setBackgroundColor(paper)
            addView(column)
            if (android.os.Build.VERSION.SDK_INT >= 35) {
                setOnApplyWindowInsetsListener { view, insets ->
                    val bars = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                    view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
                    insets
                }
            }
        }
        line("EBBSTREET    /    BELLWETHER CUT", 14f, true).apply {
            letterSpacing = 0.09f
            setTextColor(teal)
            isAccessibilityHeading = true
        }
        title = line("", 24f, true)
        stock = line("", 17f)
        chart = ImageView(this).apply {
            adjustViewBounds = true
            maxHeight = dp(340)
            scaleType = ImageView.ScaleType.FIT_CENTER
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        column.addView(chart, -1, -2)
        caption = line("", 15f, true).apply { gravity = Gravity.CENTER }
        row {
            play = action("Play", gold) {
                clock.toggle(SystemClock.elapsedRealtime())
                updateClock()
            }
            action("Step") { pause(); send("advance 1") }
            action("Next tide") { send(clock.jump(tick)); updateClock() }
        }
        row {
            action("Slower", ink) { clock.slower(); updateClock() }
            action("Faster", ink) { clock.faster(); updateClock() }
        }
        outcome = line("", 17f, true).apply { accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE }
        forecast = line("", 16f)
        line("Preview a plan", 19f, true).isAccessibilityHeading = true
        val costs = query("state").getJSONObject("costs")
        fun LinearLayout.plan(name: String) {
            action("$name · ${costs.getInt(name.lowercase())}") { preview(name) }
        }
        row {
            plan("Lane")
            plan("Ferry")
        }
        row {
            plan("Causeway")
            plan("Bridge")
            plan("Homes")
        }
        line("By cycle 10, bake 100 loaves, staff 16 shifts and stay out of debt. At low tide bakers can walk across the lane. At high tide barges need a clear channel to deliver flour.", 16f)
        row {
            action("Save", ink) { pause(); snapshot()?.let { notice("Saved " + it.name) } }
            action("Load", ink) { loadMenu() }
            action("New", ink) { replaceCity("Start over?", "new") }
        }
        row {
            action("Import", ink) { document(IMPORT_DOCUMENT) }
            action("Export", ink) { document(EXPORT_DOCUMENT) }
        }
        setContentView(page)
        send("state")
    }

    override fun onPause() {
        pause()
        snapshot()
        super.onPause()
    }

    override fun onDestroy() {
        worker.shutdown()
        super.onDestroy()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        outState.putString("exportName", exportName)
        super.onSaveInstanceState(outState)
    }

    private val updateTime = object : Runnable {
        override fun run() {
            clock.advanceTo(SystemClock.elapsedRealtime(), tick)?.let(::send)
            if (clock.playing) handler.postDelayed(this, 100)
        }
    }

    private fun pause() {
        clock.pause()
        updateClock()
    }

    private fun updateClock() {
        handler.removeCallbacks(updateTime)
        if (clock.playing) handler.post(updateTime)
        val label = if (clock.playing) "Pause" else "Play"
        play.text = "$label ${clock.speed}×"
    }

    private fun notice(message: String) {
        Toast.makeText(this, message, Toast.LENGTH_LONG).show()
    }

    private fun query(command: String) = JSONObject(Native.command(command))

    private fun forecastText(state: JSONObject): String {
        val low = state.getInt("low")
        val high = state.getInt("high")
        val delivery = state.getInt("delivery")
        val upkeep = state.getInt("upkeep")
        val warning = when {
            high == 0 -> "\nThe bakery has no high tide workers."
            delivery == 0 -> "\nThe barge cannot reach the bakery."
            else -> ""
        }
        return "Workers at low tide  $low   ·   High tide  $high\nHigh tide flour  +$delivery   ·   Upkeep  $upkeep coins per shift$warning"
    }

    private fun preview(name: String) {
        pause()
        val plan = name.lowercase()
        val proposal = query("preview $plan")
        if (proposal.has("error")) return notice(proposal.getString("error"))
        val coins = proposal.getLong("money")
        AlertDialog.Builder(this).setTitle("$name  ·  $coins coins left")
            .setMessage(forecastText(proposal))
            .setPositiveButton("Build") { _, _ -> send(plan) }
            .setNegativeButton("Cancel", null).show()
    }

    private fun send(command: String) {
        val city = query(command)
        if (city.has("error")) {
            pause()
            notice(city.getString("error"))
        }
        tick = city.getLong("tick")
        val cycle = tick / 600 + 1
        val tide = city.getString("tide")
        val crossing = city.getString("crossing")
        val homes = if (city.getBoolean("homes")) " + new homes" else ""
        title.text = "$tide tide   ·   Cycle $cycle"
        stock.text = "${city.getLong("money")} coins    ·    ${city.getInt("flour")} flour    ·    ${300 - tick % 300} ticks left"
        val status = city.getString("status")
        val result = when (status) {
            "Won" -> "Bakery saved!   "
            "Lost" -> "Goal missed.   "
            else -> ""
        }
        outcome.text = "$result${city.getLong("loaves")}/100 loaves    ·    ${city.getLong("shifts")}/16 shifts"
        forecast.text = forecastText(city)
        caption.text = "Homes   —   $crossing   —   Bakery$homes"
        if (!clock.playing) updateClock()
        render("$tide/$crossing/$homes")
    }

    /** Coalesce chart changes while a single readback is pending. */
    private fun render(key: String) {
        if (mapUnavailable || chartKey == key) return
        chartKey = key
        if (drawing) return
        drawChart(key)
    }

    private fun drawChart(key: String) {
        drawing = true
        worker.execute {
            val pixels = runCatching { Native.rgba() }.getOrNull()
            val bitmap = pixels?.let {
                Bitmap.createBitmap(960, 600, Bitmap.Config.ARGB_8888).apply {
                    copyPixelsFromBuffer(ByteBuffer.wrap(it))
                }
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                drawing = false
                if (bitmap == null) {
                    mapUnavailable = true
                    chart.visibility = View.GONE
                    notice("Chart unavailable. Use the crossing description and forecast.")
                } else if (key != chartKey) {
                    drawChart(checkNotNull(chartKey))
                } else {
                    chart.setImageBitmap(bitmap)
                }
            }
        }
    }

    private fun snapshot(): File? = runCatching {
        val city = query("save")
        saves.store(city.getLong("tick"), city.getString("hash"), city.getString("save"))
    }.onFailure { notice("Save failed. ${it.message}") }.getOrNull()

    private fun loadMenu() {
        pause()
        val files = saves.list()
        if (files.isEmpty()) return notice("No saved charts yet")
        AlertDialog.Builder(this).setTitle("Saved charts • newest first")
            .setItems(files.map { it.name }.toTypedArray()) { _, n ->
                val file = files[n]
                runCatching { file.inputStream().use(SaveFiles::read) }
                    .onSuccess { replaceCity("Load ${file.name}?", "load $it") }
                    .onFailure { notice("Load failed. ${it.message}") }
            }.show()
    }

    private fun replaceCity(question: String, command: String) {
        pause()
        AlertDialog.Builder(this).setTitle(question).setMessage("Your current progress will be saved first.")
            .setPositiveButton("Continue") { _, _ -> if (snapshot() != null) send(command) }
            .setNegativeButton("Cancel", null).show()
    }

    private fun document(request: Int) {
        pause()
        val export = request == EXPORT_DOCUMENT
        if (export) exportName = snapshot()?.name ?: return
        val intent = Intent(if (export) Intent.ACTION_CREATE_DOCUMENT else Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE).setType(if (export) "application/json" else "*/*")
        if (export) intent.putExtra(Intent.EXTRA_TITLE, exportName)
        runCatching { startActivityForResult(intent, request) }
            .onFailure { notice("Cannot open the file picker. ${it.message}") }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        val name = exportName
        worker.execute {
            val result = runCatching {
                if (requestCode == IMPORT_DOCUMENT) {
                    checkNotNull(contentResolver.openInputStream(uri)).use(SaveFiles::read)
                } else {
                    val local = File(directory, checkNotNull(name))
                    checkNotNull(contentResolver.openOutputStream(uri)).use { out ->
                        local.inputStream().use { it.copyTo(out) }
                    }
                    null
                }
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                result.onSuccess {
                    if (it == null) notice("Chart exported")
                    else replaceCity("Import this chart?", "load $it")
                }.onFailure { notice("Document error. ${it.message}") }
            }
        }
    }
}
