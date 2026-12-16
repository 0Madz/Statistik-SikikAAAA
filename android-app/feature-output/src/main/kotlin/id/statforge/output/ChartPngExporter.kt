package id.statforge.output

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.net.Uri
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.doubleOrNull

/** Rasterizes the chart result block at 2x the interactive canvas resolution. */
internal fun writeChartPng(context: Context, uri: Uri, block: JsonObject) {
    val width = 1800
    val height = 1040
    val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    try {
        val canvas = Canvas(bitmap)
        canvas.drawColor(android.graphics.Color.WHITE)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = android.graphics.Color.rgb(35, 45, 58); textSize = 32f }
        val left = 150f; val right = 60f; val top = 92f; val bottom = 130f
        val plotRight = width - right; val plotBottom = height - bottom
        val series = block["series"] as? JsonArray ?: JsonArray(emptyList())
        val xValues = series.map { element ->
            (element as? JsonObject)?.get("x").jsonArrayOrEmpty().mapIndexed { index, value ->
                (value as? JsonPrimitive)?.doubleOrNull ?: index.toDouble()
            }
        }
        val allX = xValues.flatten()
        val allY = series.flatMap { element ->
            val entry = element as? JsonObject ?: return@flatMap emptyList()
            listOf("y", "lo", "hi").flatMap { key ->
                (entry[key] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.doubleOrNull }
            }
        }
        val minX = allX.minOrNull() ?: 0.0; val maxX = allX.maxOrNull() ?: 1.0
        val minY = allY.minOrNull() ?: 0.0; val maxY = allY.maxOrNull() ?: 1.0
        val spanX = (maxX - minX).takeIf { it != 0.0 } ?: 1.0
        val spanY = (maxY - minY).takeIf { it != 0.0 } ?: 1.0
        fun px(x: Double) = (left + (x - minX) / spanX * (plotRight - left)).toFloat()
        fun py(y: Double) = (top + (maxY - y) / spanY * (plotBottom - top)).toFloat()
        paint.textSize = 36f; paint.typeface = android.graphics.Typeface.create("sans-serif", android.graphics.Typeface.BOLD)
        canvas.drawText(block.text("title"), left, 48f, paint)
        paint.typeface = android.graphics.Typeface.DEFAULT; paint.textSize = 26f; paint.color = android.graphics.Color.GRAY
        canvas.drawLine(left, top, left, plotBottom, paint); canvas.drawLine(left, plotBottom, plotRight, plotBottom, paint)
        canvas.drawText(block["y_axis"].objectOrEmpty().text("label"), 24f, height / 2f, paint)
        canvas.drawText(block["x_axis"].objectOrEmpty().text("label"), width / 2f, height - 34f, paint)
        val colors = listOf(0xFF315D88.toInt(), 0xFF398276.toInt(), 0xFF9B6D32.toInt(), 0xFF765C9C.toInt(), 0xFFB05555.toInt())
        series.forEachIndexed { index, element ->
            val entry = element as? JsonObject ?: return@forEachIndexed
            val xs = xValues[index]
            val ys = entry["y"].jsonArrayOrEmpty().map { (it as? JsonPrimitive)?.doubleOrNull }
            val color = colors[index % colors.size]
            paint.color = color; paint.strokeWidth = 4f; paint.style = Paint.Style.STROKE
            val path = Path(); var started = false; var lastX = 0f; var lastY = 0f
            for (i in 0 until minOf(xs.size, ys.size)) {
                val y = ys[i] ?: continue
                val x = px(xs[i]); val yCoord = py(y)
                when (entry.text("kind")) {
                    "points" -> { paint.style = Paint.Style.FILL; canvas.drawCircle(x, yCoord, 8f, paint); paint.style = Paint.Style.STROKE }
                    "bars" -> {
                        val base = py(0.0.coerceIn(minY, maxY)); val barWidth = ((plotRight - left) / xs.size.coerceAtLeast(1) / 2f).coerceAtMost(36f)
                        paint.style = Paint.Style.FILL; canvas.drawRect(RectF(x - barWidth / 2, minOf(yCoord, base), x + barWidth / 2, maxOf(yCoord, base)), paint); paint.style = Paint.Style.STROKE
                    }
                    "step" -> if (!started) { path.moveTo(x, yCoord); started = true } else {
                        val mid = (lastX + x) / 2; path.lineTo(mid, lastY); path.lineTo(mid, yCoord); path.lineTo(x, yCoord)
                    }
                    else -> if (!started) { path.moveTo(x, yCoord); started = true } else path.lineTo(x, yCoord)
                }
                lastX = x; lastY = yCoord
            }
            if (entry.text("kind") != "points" && entry.text("kind") != "bars" && started) canvas.drawPath(path, paint)
            val low = entry["lo"].jsonArrayOrEmpty().map { (it as? JsonPrimitive)?.doubleOrNull }
            val high = entry["hi"].jsonArrayOrEmpty().map { (it as? JsonPrimitive)?.doubleOrNull }
            paint.strokeWidth = 2f
            for (i in 0 until minOf(xs.size, low.size, high.size)) {
                val lo = low[i] ?: continue; val hi = high[i] ?: continue
                canvas.drawLine(px(xs[i]), py(lo), px(xs[i]), py(hi), paint)
            }
            paint.style = Paint.Style.FILL; paint.textSize = 24f
            val legendX = left + (index % 4) * 390f; val legendY = height - 82f + (index / 4) * 32f
            canvas.drawCircle(legendX, legendY - 8f, 7f, paint); canvas.drawText(entry.text("name"), legendX + 17f, legendY, paint)
            paint.style = Paint.Style.STROKE
        }
        val output = context.contentResolver.openOutputStream(uri, "wt") ?: error("Cannot open PNG destination")
        output.use { stream -> check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, stream)) { "PNG encoding failed" } }
    } finally {
        bitmap.recycle()
    }
}

private fun JsonObject?.objectOrEmpty(): JsonObject = this ?: JsonObject(emptyMap())
private fun JsonObject.text(key: String): String = (this[key] as? JsonPrimitive)?.content.orEmpty()
private fun JsonElement?.jsonArrayOrEmpty(): JsonArray = this as? JsonArray ?: JsonArray(emptyList())
