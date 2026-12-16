package id.statforge.output

import android.content.Context
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.weight
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.EngineErrorMapper
import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineSession
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.jsonObject
import java.util.Locale

private val seriesColors = listOf(Color(0xFF315D88), Color(0xFF398276), Color(0xFF9B6D32), Color(0xFF765C9C), Color(0xFFB05555))

@Composable
fun OutputStudioRoute(
    results: List<String>,
    session: EngineSession,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var pendingTable by remember { mutableStateOf("") }
    var pendingFormat by remember { mutableStateOf("csv") }
    var pendingSvg by remember { mutableStateOf("") }
    var pendingPng by remember { mutableStateOf<JsonObject?>(null) }
    var exportNotice by remember { mutableStateOf<String?>(null) }
    var selectedResults by remember(results) { mutableStateOf(emptySet<Int>()) }
    val exportLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/plain")) { uri ->
        if (uri != null && pendingTable.isNotBlank()) scope.launch {
            val result = runCatching {
                withContext(Dispatchers.IO) {
                    val content = session.exportTable(pendingTable, pendingFormat)
                    writeToSaf(context, uri, content)
                }
            }
            result.onSuccess { exportNotice = "Tabel diekspor sebagai ${pendingFormat.uppercase(Locale.ROOT)}." }
                .onFailure { failure ->
                    val errorJson = (failure as? EngineException)?.errorJson.orEmpty()
                    exportNotice = if (errorJson.isNotBlank()) EngineErrorMapper.map(errorJson, "id-ID").message
                    else "Ekspor belum dapat diselesaikan. Periksa dukungan format dari mesin."
                }
        }
    }
    val svgLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/svg+xml")) { uri ->
        if (uri != null && pendingSvg.isNotBlank()) scope.launch {
            val saved = runCatching { withContext(Dispatchers.IO) { writeToSaf(context, uri, pendingSvg) } }
            saved.onSuccess { exportNotice = "Grafik diekspor sebagai SVG." }
                .onFailure { exportNotice = "SVG belum dapat disimpan ke lokasi yang dipilih." }
            pendingSvg = ""
        }
    }
    val pngLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/png")) { uri ->
        val chart = pendingPng
        if (uri != null && chart != null) scope.launch {
            val saved = runCatching { withContext(Dispatchers.IO) { writeChartPng(context, uri, chart) } }
            saved.onSuccess { exportNotice = "Grafik diekspor sebagai PNG resolusi tinggi." }
                .onFailure { exportNotice = "PNG belum dapat disimpan ke lokasi yang dipilih." }
            pendingPng = null
        } else pendingPng = null
    }
    val parsed = remember(results) { results.mapNotNull { text -> runCatching { id.statforge.engine.api.EngineJson.codec.parseToJsonElement(text).jsonObject }.getOrNull() } }

    Column(modifier.fillMaxSize().padding(horizontal = 18.dp, vertical = 14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("STATFORGE / OUTPUT STUDIO", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text("Hasil analisis", style = MaterialTheme.typography.headlineMedium)
        Text("Tabel, grafik, dan sitasi dirender dari blok hasil yang dikirim mesin statistik.", style = MaterialTheme.typography.bodyMedium)
        exportNotice?.let { Surface(color = MaterialTheme.colorScheme.secondaryContainer, shape = RoundedCornerShape(12.dp)) {
            Text(it, Modifier.fillMaxWidth().padding(12.dp), color = MaterialTheme.colorScheme.onSecondaryContainer)
        } }
        val compareItems = selectedResults.sorted().take(2).mapNotNull(parsed::getOrNull)
        if (compareItems.size == 2) {
            Text("Bandingkan hasil", style = MaterialTheme.typography.titleLarge)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                compareItems.forEach { ComparisonCard(it) }
            }
            CompareResultTables(compareItems[0], compareItems[1])
        }
        if (parsed.isEmpty()) {
            Card(Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)) {
                Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Belum ada hasil", style = MaterialTheme.typography.titleLarge)
                    Text("Jalankan metode pada Analyze. Hasil akan tersimpan di workspace ini selama aplikasi terbuka.")
                }
            }
        } else {
            LazyColumn(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                itemsIndexed(parsed) { resultIndex, result ->
                    ResultCard(result = result, selectedForComparison = resultIndex in selectedResults,
                        onToggleComparison = {
                            selectedResults = when {
                                resultIndex in selectedResults -> selectedResults - resultIndex
                                selectedResults.size < 2 -> selectedResults + resultIndex
                                else -> (selectedResults - selectedResults.minOrNull()!!) + resultIndex
                            }
                        },
                        onExport = { table, format ->
                            pendingTable = table.toString()
                            pendingFormat = format
                            val suffix = when (format) { "latex_booktabs" -> "tex"; "html" -> "html"; else -> "csv" }
                            exportLauncher.launch("statforge-table.$suffix")
                        },
                        onExportSvg = { chart ->
                            pendingSvg = buildChartSvg(chart)
                            svgLauncher.launch("statforge-chart.svg")
                        },
                        onExportPng = { chart ->
                            pendingPng = chart
                            pngLauncher.launch("statforge-chart.png")
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun ResultCard(result: JsonObject, selectedForComparison: Boolean, onToggleComparison: () -> Unit, onExport: (JsonObject, String) -> Unit, onExportSvg: (JsonObject) -> Unit, onExportPng: (JsonObject) -> Unit) {
    val methodId = result["method_id"].asDisplay()
    val methodTitle = result.optionalText("title_id").ifBlank { methodId }
    val profile = result["profile"].asDisplay()
    val seed = result["seed"].asDisplay()
    val blocks = result["blocks"] as? JsonArray ?: JsonArray(emptyList())
    val warnings = result["warnings"] as? JsonArray ?: JsonArray(emptyList())
    val references = result["references"] as? JsonArray ?: JsonArray(emptyList())
    var expanded by remember(result) { mutableStateOf(true) }

    Card(Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text(methodTitle, Modifier.weight(1f), style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.SemiBold)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Checkbox(checked = selectedForComparison, onCheckedChange = { onToggleComparison() })
                    Text("Bandingkan", style = MaterialTheme.typography.labelSmall)
                }
                TextButton(onClick = { expanded = !expanded }) { Text(if (expanded) "Ciutkan" else "Buka") }
            }
            if (expanded) {
            Text("${profile.uppercase(Locale.ROOT)} · seed $seed · ${result["engine_version"].asDisplay()}", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            warnings.forEach { warning ->
                Text("${warning.jsonObject["message_id"].asDisplay()}", color = MaterialTheme.colorScheme.tertiary, style = MaterialTheme.typography.bodySmall)
            }
            blocks.forEach { element ->
                val block = element as? JsonObject ?: return@forEach
                when (block["type"].asDisplay()) {
                    "table" -> TableBlock(block, onExport)
                    "chart" -> ChartBlock(block, onExportSvg, onExportPng)
                    "text" -> TextBlock(block)
                    "model_result" -> ModelResultBlock(block)
                    else -> Unit // Forward-compatible: unknown block types are ignored.
                }
            }
            if (references.isNotEmpty()) {
                Text("Method & Journal Reference", style = MaterialTheme.typography.titleMedium)
                val uriHandler = LocalUriHandler.current
                references.forEach { element ->
                    val reference = element as? JsonObject ?: return@forEach
                    Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                        Text(reference["citation_text"].asDisplay(), style = MaterialTheme.typography.bodySmall)
                        val doi = reference.optionalText("doi")
                        val url = reference.optionalText("url")
                        val link = if (doi.isNotBlank()) "https://doi.org/$doi" else url
                        if (link.startsWith("https://")) {
                            OutlinedButton(onClick = { runCatching { uriHandler.openUri(link) } }) { Text(if (doi.isNotBlank()) "DOI: $doi" else "Buka sumber") }
                        }
                        Text(reference["why_id"].asDisplay(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
            }
        }
    }
}

@Composable
private fun ComparisonCard(result: JsonObject) {
    val blocks = result["blocks"] as? JsonArray ?: JsonArray(emptyList())
    val tables = blocks.count { (it as? JsonObject)?.get("type").asDisplay() == "table" }
    val charts = blocks.count { (it as? JsonObject)?.get("type").asDisplay() == "chart" }
    Card(Modifier.width(220.dp), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.secondaryContainer)) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
            Text(result.optionalText("title_id").ifBlank { result["method_id"].asDisplay() }, style = MaterialTheme.typography.titleMedium)
            Text("Profil: ${result["profile"].asDisplay()} · seed ${result["seed"].asDisplay()}", style = MaterialTheme.typography.bodySmall)
            Text("Tabel $tables · grafik $charts · peringatan ${(result["warnings"] as? JsonArray)?.size ?: 0}", style = MaterialTheme.typography.bodySmall)
            Text("Tabel dengan ID dan key kolom sama dibandingkan di bawah.", style = MaterialTheme.typography.labelSmall)
        }
    }
}

@Composable
private fun CompareResultTables(left: JsonObject, right: JsonObject) {
    fun tables(result: JsonObject): List<JsonObject> = (result["blocks"] as? JsonArray).orEmpty().mapNotNull { element ->
        (element as? JsonObject)?.takeIf { it["type"].asDisplay() == "table" }
    }
    val leftTables = tables(left)
    val rightById = tables(right).associateBy { it.optionalText("id") }
    val matched = leftTables.mapNotNull { table -> rightById[table.optionalText("id")]?.let { table to it } }
    if (matched.isEmpty()) {
        Text("Tidak ada tabel dengan ID yang sama untuk disejajarkan.", style = MaterialTheme.typography.bodySmall)
        return
    }
    matched.forEach { (leftTable, rightTable) ->
        val leftColumns = (leftTable["columns"] as? JsonArray).orEmpty().mapNotNull { it as? JsonObject }
        val rightColumns = (rightTable["columns"] as? JsonArray).orEmpty().mapNotNull { it as? JsonObject }
        val leftIndexByKey = leftColumns.mapIndexed { index, col -> col.optionalText("key") to index }.toMap()
        val rightIndexByKey = rightColumns.mapIndexed { index, col -> col.optionalText("key") to index }.toMap()
        val rightColumnByKey = rightColumns.associateBy { it.optionalText("key") }
        val commonColumns = leftColumns.mapNotNull { column ->
            val key = column.optionalText("key")
            rightColumnByKey[key]?.let { Triple(key, column, it) }
        }
        val leftRows = (leftTable["rows"] as? JsonArray).orEmpty().mapNotNull { it as? JsonArray }
        val rightRows = (rightTable["rows"] as? JsonArray).orEmpty().mapNotNull { it as? JsonArray }
        val rowLabelKey = commonColumns.firstOrNull { it.first in setOf("term", "variable", "name", "parameter", "effect", "key") }?.first
        val leftLabelIndex = rowLabelKey?.let { leftIndexByKey[it] }
        val rightLabelIndex = rowLabelKey?.let { rightIndexByKey[it] }
        val leftLabels = leftLabelIndex?.let { index -> leftRows.map { it.getOrNull(index)?.asDisplay() } }.orEmpty()
        val rightLabels = rightLabelIndex?.let { index -> rightRows.map { it.getOrNull(index)?.asDisplay() } }.orEmpty()
        val useKeyedRows = leftLabelIndex != null && rightLabelIndex != null &&
            leftLabels.size == leftRows.size && rightLabels.size == rightRows.size &&
            leftLabels.all { it != "—" } && rightLabels.all { it != "—" } &&
            leftLabels.toSet().size == leftLabels.size && rightLabels.toSet().size == rightLabels.size
        val pairs: List<Pair<Int, Int>>
        if (useKeyedRows) {
            val rightIndexByLabel = rightLabels.mapIndexed { index, label -> label to index }.toMap()
            pairs = leftLabels.mapIndexedNotNull { index, label -> rightIndexByLabel[label]?.let { index to it } }
        } else {
            pairs = (0 until minOf(leftRows.size, rightRows.size)).map { it to it }
        }
        Card(Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)) {
            Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(leftTable.optionalText("title").ifBlank { leftTable.optionalText("id") }, style = MaterialTheme.typography.titleMedium)
                Text(
                    if (useKeyedRows) "Baris disejajarkan berdasarkan ‘$rowLabelKey’ unik; kolom dicocokkan menggunakan key kontrak."
                    else "Kolom dicocokkan menggunakan key kontrak; label baris tidak unik/tersedia, jadi baris dipasangkan menurut urutan.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (commonColumns.isEmpty()) Text("Tidak ada kolom bersama untuk dibandingkan.")
                else if (pairs.isEmpty()) Text("Tidak ditemukan baris yang dapat dipasangkan.")
                else Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    commonColumns.forEach { (key, leftColumn, _) ->
                        val leftColumnIndex = leftIndexByKey[key] ?: return@forEach
                        val rightColumnIndex = rightIndexByKey[key] ?: return@forEach
                        Column(Modifier.width(210.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                            Text(leftColumn.optionalText("label").ifBlank { key }, style = MaterialTheme.typography.labelLarge)
                            pairs.take(30).forEachIndexed { rowNumber, (leftRowIndex, rightRowIndex) ->
                                val leftValue = leftRows[leftRowIndex].getOrNull(leftColumnIndex).asDisplay()
                                val rightValue = rightRows[rightRowIndex].getOrNull(rightColumnIndex).asDisplay()
                                val delta = if (key == rowLabelKey || leftValue == "—" || rightValue == "—") "" else {
                                    val a = leftValue.toDoubleOrNull(); val b = rightValue.toDoubleOrNull()
                                    if (a != null && b != null) " · Δ ${"%.4f".format(Locale.ROOT, b - a)}" else ""
                                }
                                Text("${rowNumber + 1}. $leftValue → $rightValue$delta", style = MaterialTheme.typography.bodySmall.copy(fontFeatureSettings = "tnum"))
                            }
                        }
                    }
                }
                if (pairs.size > 30) Text("Menampilkan 30 dari ${pairs.size} baris yang cocok.", style = MaterialTheme.typography.labelSmall)
            }
        }
    }
}

@Composable
private fun TableBlock(table: JsonObject, onExport: (JsonObject, String) -> Unit) {
    val columns = table["columns"] as? JsonArray ?: JsonArray(emptyList())
    val rows = table["rows"] as? JsonArray ?: JsonArray(emptyList())
    val scroll = rememberScrollState()
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(table["title"].asDisplay().ifBlank { table["id"].asDisplay() }, style = MaterialTheme.typography.titleMedium)
        Row(Modifier.fillMaxWidth().horizontalScroll(scroll)) {
            columns.forEach { element ->
                val column = element as? JsonObject ?: JsonObject(emptyMap())
                ResultCell(column["label"].asDisplay().ifBlank { column["key"].asDisplay() }, header = true)
            }
        }
        LazyColumn(Modifier.fillMaxWidth().height(260.dp)) {
            items(rows.size) { rowIndex ->
                val row = rows[rowIndex] as? JsonArray ?: JsonArray(emptyList())
                Row(Modifier.fillMaxWidth().horizontalScroll(scroll)) {
                    columns.indices.forEach { columnIndex ->
                        ResultCell(row.getOrNull(columnIndex).asDisplay(), header = false)
                    }
                }
            }
        }
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { onExport(table, "csv") }) { Text("CSV") }
            OutlinedButton(onClick = { onExport(table, "html") }) { Text("HTML") }
            OutlinedButton(onClick = { onExport(table, "latex_booktabs") }) { Text("LaTeX booktabs") }
        }
        val notes = table["notes"] as? JsonArray ?: JsonArray(emptyList())
        notes.forEach { Text(it.asDisplay(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant) }
    }
}

@Composable
private fun ResultCell(value: String, header: Boolean) {
    Surface(
        Modifier.width(132.dp).padding(end = 1.dp, bottom = 1.dp),
        color = if (header) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surface,
        border = BorderStroke(0.5.dp, MaterialTheme.colorScheme.outlineVariant),
    ) {
        Text(value, Modifier.padding(horizontal = 9.dp, vertical = 8.dp), maxLines = 2, overflow = TextOverflow.Ellipsis,
            style = (if (header) MaterialTheme.typography.labelMedium else MaterialTheme.typography.bodySmall).copy(fontFeatureSettings = "tnum"))
    }
}

@Composable
private fun TextBlock(block: JsonObject) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(block["id"].asDisplay(), style = MaterialTheme.typography.titleMedium)
        Text(block["markdown"].asDisplay(), style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
private fun ModelResultBlock(block: JsonObject) {
    val nodes = block["node_stats"] as? JsonObject ?: JsonObject(emptyMap())
    val edges = block["edge_stats"] as? JsonObject ?: JsonObject(emptyMap())
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("Model results", style = MaterialTheme.typography.titleMedium)
        nodes.forEach { (name, stats) -> Text("$name · ${stats}", style = MaterialTheme.typography.bodySmall.copy(fontFeatureSettings = "tnum")) }
        edges.forEach { (path, stats) -> Text("$path · ${stats}", style = MaterialTheme.typography.bodySmall.copy(fontFeatureSettings = "tnum")) }
        Text("Flags: ${block["flags"].asDisplay()}", style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun ChartBlock(block: JsonObject, onExportSvg: (JsonObject) -> Unit, onExportPng: (JsonObject) -> Unit) {
    val series = block["series"] as? JsonArray ?: JsonArray(emptyList())
    var tooltipText by remember(block) { mutableStateOf<String?>(null) }
    var tooltipPoint by remember(block) { mutableStateOf<Offset?>(null) }
    val crosshairColor = MaterialTheme.colorScheme.primary
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text("${block["title"].asDisplay()} · ${block["chart_kind"].asDisplay()}", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
        TextButton(onClick = { onExportSvg(block) }) { Text("SVG") }
        TextButton(onClick = { onExportPng(block) }) { Text("PNG") }
    }
    Text("${block["x_axis"].jsonObject["label"].asDisplay()}  /  ${block["y_axis"].jsonObject["label"].asDisplay()}", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    Canvas(Modifier.fillMaxWidth().height(230.dp).padding(8.dp).pointerInput(series) {
        detectTapGestures { tap ->
            val coordinates = series.map { (it as? JsonObject)?.chartXValues().orEmpty() }
            val xs = coordinates.flatten()
            val ys = series.flatMap { element ->
                val entry = element as? JsonObject
                entry?.let { it.numberList("y") + it.numberList("lo") + it.numberList("hi") }.orEmpty()
            }
            if (xs.isEmpty() || ys.isEmpty()) return@detectTapGestures
            val minX = xs.minOrNull() ?: 0.0; val maxX = xs.maxOrNull() ?: 1.0
            val minY = ys.minOrNull() ?: 0.0; val maxY = ys.maxOrNull() ?: 1.0
            val spanX = (maxX - minX).takeIf { it != 0.0 } ?: 1.0
            val spanY = (maxY - minY).takeIf { it != 0.0 } ?: 1.0
            val left = 34.dp.toPx(); val top = 8.dp.toPx(); val right = size.width - 8.dp.toPx(); val bottom = size.height - 24.dp.toPx()
            var closest = Float.MAX_VALUE
            var label: String? = null
            var closestPoint: Offset? = null
            series.forEachIndexed { seriesIndex, element ->
                val entry = element as? JsonObject ?: return@forEachIndexed
                val chartX = coordinates[seriesIndex]
                val chartY = entry.nullableNumberList("y")
                for (index in 0 until minOf(chartX.size, chartY.size)) {
                    val y = chartY[index] ?: continue
                    val px = left + ((chartX[index] - minX) / spanX * (right - left)).toFloat()
                    val py = bottom - ((y - minY) / spanY * (bottom - top)).toFloat()
                    val distance = kotlin.math.hypot((px - tap.x).toDouble(), (py - tap.y).toDouble()).toFloat()
                    if (distance < closest) {
                        closest = distance
                        closestPoint = Offset(px, py)
                        val originalX = (entry["x"] as? JsonArray)?.getOrNull(index).asDisplay()
                        label = "${entry["name"].asDisplay()} · x=$originalX · y=$y"
                    }
                }
            }
            if (closest <= 48.dp.toPx()) {
                tooltipText = label
                tooltipPoint = closestPoint
            } else {
                tooltipText = null
                tooltipPoint = null
            }
        }
    }) {
        val xBySeries = series.map { element -> element.jsonObject.chartXValues() }
        val allX = xBySeries.flatten()
        val allY = series.flatMap { element ->
            val entry = element.jsonObject
            entry.numberList("y") + entry.numberList("lo") + entry.numberList("hi")
        }
        if (allX.isEmpty() || allY.isEmpty()) return@Canvas
        val minX = allX.minOrNull() ?: 0.0; val maxX = allX.maxOrNull() ?: 1.0
        val minY = allY.minOrNull() ?: 0.0; val maxY = allY.maxOrNull() ?: 1.0
        val spanX = (maxX - minX).takeIf { it != 0.0 } ?: 1.0
        val spanY = (maxY - minY).takeIf { it != 0.0 } ?: 1.0
        val left = 34.dp.toPx(); val top = 8.dp.toPx(); val right = size.width - 8.dp.toPx(); val bottom = size.height - 24.dp.toPx()
        drawLine(Color.Gray, androidx.compose.ui.geometry.Offset(left, bottom), androidx.compose.ui.geometry.Offset(right, bottom), strokeWidth = 1.dp.toPx())
        drawLine(Color.Gray, androidx.compose.ui.geometry.Offset(left, top), androidx.compose.ui.geometry.Offset(left, bottom), strokeWidth = 1.dp.toPx())
        series.forEachIndexed { seriesIndex, element ->
            val entry = element as? JsonObject ?: return@forEachIndexed
            val xs = xBySeries[seriesIndex]
            val ys = entry.nullableNumberList("y")
            val color = seriesColors[seriesIndex % seriesColors.size]
            val count = minOf(xs.size, ys.size)
            if (count < 1) return@forEachIndexed
            val points = (0 until count).mapNotNull { i ->
                val value = ys[i] ?: return@mapNotNull null
                val x = left + ((xs[i] - minX) / spanX * (right - left)).toFloat()
                val y = bottom - ((value - minY) / spanY * (bottom - top)).toFloat()
                androidx.compose.ui.geometry.Offset(x, y)
            }
            val kind = entry["kind"].asDisplay()
            when (kind) {
                "points" -> points.forEach { drawCircle(color, radius = 4.dp.toPx(), center = it) }
                "bars" -> {
                    val baselineValue = 0.0.coerceIn(minY, maxY)
                    val baseline = bottom - ((baselineValue - minY) / spanY * (bottom - top)).toFloat()
                    val barWidth = ((right - left) / (count.coerceAtLeast(1) * 2f)).coerceAtMost(18.dp.toPx())
                    points.forEach { point ->
                        drawRect(color.copy(alpha = 0.82f), androidx.compose.ui.geometry.Offset(point.x - barWidth / 2f, minOf(point.y, baseline)), androidx.compose.ui.geometry.Size(barWidth, kotlin.math.abs(baseline - point.y)))
                    }
                }
                "step" -> {
                    val path = Path()
                    points.forEachIndexed { i, point ->
                        if (i == 0) path.moveTo(point.x, point.y) else {
                            val previous = points[i - 1]
                            val middle = (previous.x + point.x) / 2f
                            path.lineTo(middle, previous.y); path.lineTo(middle, point.y); path.lineTo(point.x, point.y)
                        }
                    }
                    drawPath(path, color = color, style = Stroke(width = 2.dp.toPx()))
                }
                else -> {
                    val path = Path()
                    points.forEachIndexed { i, point -> if (i == 0) path.moveTo(point.x, point.y) else path.lineTo(point.x, point.y) }
                    drawPath(path, color = color, style = Stroke(width = 2.dp.toPx()))
                    if (kind == "band") points.forEach { drawCircle(color, radius = 2.dp.toPx(), center = it) }
                }
            }
            val low = entry.nullableNumberList("lo"); val high = entry.nullableNumberList("hi")
            for (i in 0 until minOf(count, low.size, high.size)) {
                val lo = low[i] ?: continue; val hi = high[i] ?: continue
                val x = left + ((xs[i] - minX) / spanX * (right - left)).toFloat()
                val y1 = bottom - ((lo - minY) / spanY * (bottom - top)).toFloat()
                val y2 = bottom - ((hi - minY) / spanY * (bottom - top)).toFloat()
                drawLine(color.copy(alpha = 0.45f), androidx.compose.ui.geometry.Offset(x, y1), androidx.compose.ui.geometry.Offset(x, y2), strokeWidth = 1.dp.toPx())
            }
        }
        tooltipPoint?.let { point ->
            val dash = PathEffect.dashPathEffect(floatArrayOf(5.dp.toPx(), 4.dp.toPx()))
            drawLine(Color.Gray.copy(alpha = 0.7f), Offset(point.x, top), Offset(point.x, bottom), strokeWidth = 1.dp.toPx(), pathEffect = dash)
            drawLine(Color.Gray.copy(alpha = 0.7f), Offset(left, point.y), Offset(right, point.y), strokeWidth = 1.dp.toPx(), pathEffect = dash)
            drawCircle(crosshairColor, radius = 5.dp.toPx(), center = point)
        }
    }
    tooltipText?.let { tooltip ->
        Surface(color = MaterialTheme.colorScheme.inverseSurface, shape = RoundedCornerShape(8.dp)) {
            Text(tooltip, Modifier.padding(horizontal = 10.dp, vertical = 7.dp), color = MaterialTheme.colorScheme.inverseOnSurface, style = MaterialTheme.typography.labelMedium)
        }
    }
    series.forEachIndexed { index, element ->
        Text("● ${element.jsonObject["name"].asDisplay()}", color = seriesColors[index % seriesColors.size], style = MaterialTheme.typography.labelSmall)
    }
}

private fun buildChartSvg(block: JsonObject): String {
    val series = block["series"] as? JsonArray ?: JsonArray(emptyList())
    val xSets = series.map { (it as? JsonObject)?.chartXValues().orEmpty() }
    val allX = xSets.flatten()
    val allY = series.flatMap { element ->
        val entry = element as? JsonObject
        entry?.let { it.numberList("y") + it.numberList("lo") + it.numberList("hi") }.orEmpty()
    }
    val width = 900.0; val height = 520.0; val left = 78.0; val right = 30.0; val top = 42.0; val bottom = 64.0
    val plotWidth = width - left - right; val plotHeight = height - top - bottom
    val minX = allX.minOrNull() ?: 0.0; val maxX = allX.maxOrNull() ?: 1.0
    val minY = allY.minOrNull() ?: 0.0; val maxY = allY.maxOrNull() ?: 1.0
    val spanX = (maxX - minX).takeIf { it != 0.0 } ?: 1.0
    val spanY = (maxY - minY).takeIf { it != 0.0 } ?: 1.0
    fun px(x: Double) = left + (x - minX) / spanX * plotWidth
    fun py(y: Double) = top + (maxY - y) / spanY * plotHeight
    val colors = listOf("#315D88", "#398276", "#9B6D32", "#765C9C", "#B05555")
    val svg = StringBuilder()
    svg.append("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"520\" viewBox=\"0 0 900 520\">\n")
    svg.append("<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n")
    svg.append("<text x=\"78\" y=\"25\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"600\">${block.optionalText("title").xmlEscape()}</text>\n")
    svg.append("<path d=\"M $left ${top} V ${height - bottom} H ${width - right}\" fill=\"none\" stroke=\"#64748B\" stroke-width=\"1.5\"/>\n")
    svg.append("<text x=\"${width / 2}\" y=\"${height - 16}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"13\">${block["x_axis"]?.jsonObject?.get("label").asDisplay().xmlEscape()}</text>\n")
    svg.append("<text transform=\"translate(20 ${height / 2}) rotate(-90)\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"13\">${block["y_axis"]?.jsonObject?.get("label").asDisplay().xmlEscape()}</text>\n")
    series.forEachIndexed { seriesIndex, element ->
        val entry = element as? JsonObject ?: return@forEachIndexed
        val xs = xSets[seriesIndex]; val ys = entry.nullableNumberList("y"); val count = minOf(xs.size, ys.size)
        val color = colors[seriesIndex % colors.size]; val kind = entry.optionalText("kind")
        val path = StringBuilder(); var started = false; var previousX = 0.0; var previousY = 0.0
        for (i in 0 until count) {
            val value = ys[i] ?: continue
            val x = px(xs[i]); val y = py(value)
            when {
                kind == "points" -> svg.append("<circle cx=\"$x\" cy=\"$y\" r=\"4\" fill=\"$color\"/>\n")
                kind == "bars" -> {
                    val zero = 0.0.coerceIn(minY, maxY); val base = py(zero); val barWidth = (plotWidth / count.coerceAtLeast(1) / 2).coerceAtMost(18.0)
                    svg.append("<rect x=\"${x - barWidth / 2}\" y=\"${minOf(y, base)}\" width=\"$barWidth\" height=\"${kotlin.math.abs(base - y)}\" fill=\"$color\" opacity=\"0.82\"/>\n")
                }
                kind == "step" -> {
                    if (!started) { path.append("M $x $y"); started = true }
                    else { val middle = (previousX + x) / 2; path.append(" L $middle $previousY L $middle $y L $x $y") }
                    previousX = x; previousY = y
                }
                else -> { path.append(if (started) " L $x $y" else "M $x $y"); started = true }
            }
        }
        if (path.isNotEmpty()) svg.append("<path d=\"$path\" fill=\"none\" stroke=\"$color\" stroke-width=\"2.5\"/>\n")
        val low = entry.nullableNumberList("lo"); val high = entry.nullableNumberList("hi")
        for (i in 0 until minOf(count, low.size, high.size)) {
            val lo = low[i] ?: continue; val hi = high[i] ?: continue
            svg.append("<line x1=\"${px(xs[i])}\" y1=\"${py(lo)}\" x2=\"${px(xs[i])}\" y2=\"${py(hi)}\" stroke=\"$color\" opacity=\"0.5\"/>\n")
        }
        val legendY = height - 42.0 + (seriesIndex / 4) * 17
        val legendX = left + (seriesIndex % 4) * 190.0
        svg.append("<circle cx=\"$legendX\" cy=\"$legendY\" r=\"4\" fill=\"$color\"/><text x=\"${legendX + 9}\" y=\"${legendY + 4}\" font-family=\"sans-serif\" font-size=\"12\">${entry.optionalText("name").xmlEscape()}</text>\n")
    }
    svg.append("</svg>")
    return svg.toString()
}

private fun String.xmlEscape(): String = replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;").replace("'", "&apos;")

private fun JsonObject.optionalText(key: String): String = this[key].takeUnless { it == null || it is JsonNull }?.asDisplay().orEmpty()
private fun JsonObject.numberList(key: String): List<Double> = nullableNumberList(key).filterNotNull()
private fun JsonObject.nullableNumberList(key: String): List<Double?> = (this[key] as? JsonArray).orEmpty().map { (it as? JsonPrimitive)?.doubleOrNull }
private fun JsonObject.chartXValues(): List<Double> = ((this["x"] as? JsonArray).orEmpty()).mapIndexed { index, value ->
    (value as? JsonPrimitive)?.doubleOrNull ?: index.toDouble()
}
private fun JsonArray?.orEmpty(): JsonArray = this ?: JsonArray(emptyList())
private fun JsonElement?.asDisplay(): String = when {
    this == null || this is JsonNull -> "—"
    this is JsonPrimitive && isString -> content
    this is JsonPrimitive -> content
    else -> toString()
}

private fun writeToSaf(context: Context, uri: Uri, content: String) {
    val output = context.contentResolver.openOutputStream(uri, "wt") ?: error("Cannot open destination")
    output.bufferedWriter(Charsets.UTF_8).use { it.write(content) }
}
