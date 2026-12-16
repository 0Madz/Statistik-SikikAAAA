package id.statforge.canvas

import android.content.Context
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.weight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.jsonObject
import kotlin.math.roundToInt

private data class Construct(
    val id: String,
    val name: String,
    val mode: String = "reflective",
    val indicators: List<String> = emptyList(),
    val x: Float = 80f,
    val y: Float = 80f,
)
private data class StructuralPath(val from: String, val to: String)
private data class CanvasDraft(val constructs: List<Construct> = emptyList(), val paths: List<StructuralPath> = emptyList())
private val draftPrefs = "statforge_model_canvas"

@Composable
fun ModelCanvasRoute(modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val prefs = remember(context) { context.getSharedPreferences(draftPrefs, Context.MODE_PRIVATE) }
    var draft by remember { mutableStateOf(readDraft(prefs.getString("draft", null))) }
    var undoStack by remember { mutableStateOf<List<CanvasDraft>>(emptyList()) }
    var redoStack by remember { mutableStateOf<List<CanvasDraft>>(emptyList()) }
    var nextId by remember { mutableStateOf(nextConstructNumber(draft)) }
    var connectFrom by remember { mutableStateOf<String?>(null) }
    var zoom by remember { mutableStateOf(1f) }
    var notice by remember { mutableStateOf("") }
    var pendingExport by remember { mutableStateOf("") }

    LaunchedEffect(draft) {
        prefs.edit().putString("draft", encodeDraft(draft)).apply()
    }

    fun change(transform: (CanvasDraft) -> CanvasDraft) {
        undoStack = (undoStack + draft).takeLast(40)
        redoStack = emptyList()
        draft = transform(draft)
    }
    fun undo() {
        val previous = undoStack.lastOrNull() ?: return
        redoStack = (redoStack + draft).takeLast(40)
        undoStack = undoStack.dropLast(1)
        draft = previous
    }
    fun redo() {
        val next = redoStack.lastOrNull() ?: return
        undoStack = (undoStack + draft).takeLast(40)
        redoStack = redoStack.dropLast(1)
        draft = next
    }

    val saveLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { uri ->
        if (uri != null && pendingExport.isNotBlank()) scope.launch {
            val result = runCatching { withContext(Dispatchers.IO) { writeText(context, uri, pendingExport) } }
            notice = if (result.isSuccess) "Model tersimpan sebagai JSON." else "Model tidak dapat disimpan ke lokasi yang dipilih."
            pendingExport = ""
        }
    }
    val openLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) scope.launch {
            val result = runCatching {
                withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }
                        ?: error("Tidak dapat membuka file")
                }.let(::decodeDraft)
            }
            result.onSuccess { imported -> change { imported }; nextId = nextConstructNumber(imported); notice = "Model JSON dimuat." }
                .onFailure { notice = "File tidak cocok dengan format model StatForge." }
        }
    }

    val pathColor = MaterialTheme.colorScheme.primary
    Column(modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text("STATFORGE / MODEL CANVAS", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text("Rancang model pengukuran dan jalur struktural.", style = MaterialTheme.typography.headlineSmall)
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Button(onClick = {
                val id = "construct_${nextId}"
                val position = draft.constructs.size
                change { it.copy(constructs = it.constructs + Construct(id, "Konstruk ${nextId}", x = 80f + (position % 3) * 310f, y = 70f + (position / 3) * 260f)) }
                nextId += 1
            }) { Text("Tambah konstruk") }
            OutlinedButton(onClick = {
                change { model -> model.copy(constructs = model.constructs.mapIndexed { index, node -> node.copy(x = 80f + (index % 3) * 310f, y = 70f + (index / 3) * 260f) }) }
            }, enabled = draft.constructs.isNotEmpty()) { Text("Auto-layout") }
            OutlinedButton(onClick = ::undo, enabled = undoStack.isNotEmpty()) { Text("Undo") }
            OutlinedButton(onClick = ::redo, enabled = redoStack.isNotEmpty()) { Text("Redo") }
            OutlinedButton(onClick = {
                pendingExport = encodeModel(draft)
                saveLauncher.launch("statforge-model.json")
            }, enabled = draft.constructs.isNotEmpty()) { Text("Ekspor JSON") }
            OutlinedButton(onClick = { openLauncher.launch(arrayOf("application/json", "text/json")) }) { Text("Impor JSON") }
            TextButton(onClick = { zoom = (zoom - 0.1f).coerceAtLeast(0.55f) }) { Text("−") }
            Text("${(zoom * 100).roundToInt()}%", style = MaterialTheme.typography.labelMedium)
            TextButton(onClick = { zoom = (zoom + 0.1f).coerceAtMost(1.5f) }) { Text("+") }
        }
        if (draft.paths.isNotEmpty()) Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            draft.paths.forEach { edge ->
                val from = draft.constructs.firstOrNull { it.id == edge.from }?.name ?: edge.from
                val to = draft.constructs.firstOrNull { it.id == edge.to }?.name ?: edge.to
                TextButton(onClick = { change { it.copy(paths = it.paths - edge) } }) { Text("$from → $to ×") }
            }
        }
        if (notice.isNotBlank()) Text(notice, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodySmall)
        if (connectFrom != null) Text("Pilih konstruk tujuan untuk jalur dari ${draft.constructs.firstOrNull { it.id == connectFrom }?.name.orEmpty()}.", color = MaterialTheme.colorScheme.primary)
        if (draft.constructs.isEmpty()) {
            Card(Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)) {
                Text("Tambahkan konstruk untuk mulai. Posisi dan jalur disimpan otomatis di perangkat.", Modifier.padding(18.dp))
            }
        } else {
            Row(Modifier.weight(1f).fillMaxWidth().horizontalScroll(rememberScrollState()).verticalScroll(rememberScrollState())) {
                Box(Modifier.width(1500.dp).height(1100.dp).clip(RoundedCornerShape(20.dp)).background(MaterialTheme.colorScheme.surfaceContainerLow)) {
                    Canvas(Modifier.fillMaxSize()) {
                        val gap = 28.dp.toPx()
                        for (x in 0..(size.width / gap).toInt()) for (y in 0..(size.height / gap).toInt()) {
                            drawCircle(Color.LightGray.copy(alpha = 0.48f), radius = 1.1.dp.toPx(), center = androidx.compose.ui.geometry.Offset(x * gap, y * gap))
                        }
                        draft.paths.forEach { edge ->
                            val source = draft.constructs.firstOrNull { it.id == edge.from } ?: return@forEach
                            val target = draft.constructs.firstOrNull { it.id == edge.to } ?: return@forEach
                            val start = androidx.compose.ui.geometry.Offset((source.x + 105f).dp.toPx() * zoom, (source.y + 80f).dp.toPx() * zoom)
                            val end = androidx.compose.ui.geometry.Offset((target.x + 105f).dp.toPx() * zoom, (target.y + 80f).dp.toPx() * zoom)
                            val curve = Path().apply {
                                moveTo(start.x, start.y)
                                cubicTo(start.x + 90.dp.toPx(), start.y, end.x - 90.dp.toPx(), end.y, end.x, end.y)
                            }
                            drawPath(curve, pathColor.copy(alpha = 0.8f), style = Stroke(width = 2.2.dp.toPx()))
                            val angle = kotlin.math.atan2(end.y - start.y, end.x - start.x)
                            val tip = end
                            val arrow = Path().apply {
                                moveTo(tip.x, tip.y)
                                lineTo(tip.x - 12.dp.toPx() * kotlin.math.cos(angle - 0.45f), tip.y - 12.dp.toPx() * kotlin.math.sin(angle - 0.45f))
                                lineTo(tip.x - 12.dp.toPx() * kotlin.math.cos(angle + 0.45f), tip.y - 12.dp.toPx() * kotlin.math.sin(angle + 0.45f))
                                close()
                            }
                            drawPath(arrow, pathColor)
                        }
                    }
                    draft.constructs.forEach { node ->
                        ConstructEditor(
                            node = node,
                            zoom = zoom,
                            onDragStart = { undoStack = (undoStack + draft).takeLast(40); redoStack = emptyList() },
                            onMove = { dx, dy -> draft = draft.copy(constructs = draft.constructs.map { if (it.id == node.id) it.copy(x = (it.x + dx).coerceAtLeast(0f), y = (it.y + dy).coerceAtLeast(0f)) else it }) },
                            onUpdate = { edited -> change { model -> model.copy(constructs = model.constructs.map { if (it.id == node.id) edited else it }) } },
                            onDelete = {
                                if (connectFrom == node.id) connectFrom = null
                                val remainingNodes = draft.constructs.filterNot { candidate -> candidate.id == node.id }
                                val remainingPaths = draft.paths.filterNot { edge -> edge.from == node.id || edge.to == node.id }
                                change { it.copy(constructs = remainingNodes, paths = remainingPaths) }
                            },
                            onConnect = {
                                val source = connectFrom
                                if (source == null) connectFrom = node.id
                                else if (source == node.id) connectFrom = null
                                else {
                                    if (draft.paths.none { it.from == source && it.to == node.id }) change { model -> model.copy(paths = model.paths + StructuralPath(source, node.id)) }
                                    connectFrom = null
                                }
                            },
                            connectLabel = if (connectFrom == null) "Jalur dari" else if (connectFrom == node.id) "Batal jalur" else "Jadikan tujuan",
                            modifier = Modifier.offset { IntOffset((node.x * zoom).roundToInt(), (node.y * zoom).roundToInt()) }
                                .graphicsLayer(scaleX = zoom, scaleY = zoom, transformOrigin = TransformOrigin(0f, 0f)),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ConstructEditor(
    node: Construct,
    zoom: Float,
    onDragStart: () -> Unit,
    onMove: (Float, Float) -> Unit,
    onUpdate: (Construct) -> Unit,
    onDelete: () -> Unit,
    onConnect: () -> Unit,
    connectLabel: String,
    modifier: Modifier = Modifier,
) {
    var indicatorInput by remember(node.id) { mutableStateOf("") }
    Card(
        modifier.width(230.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        elevation = CardDefaults.cardElevation(defaultElevation = 5.dp),
    ) {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(7.dp)) {
            Text(
                "↕  ${node.id}",
                Modifier.fillMaxWidth().pointerInput(node.id, zoom) {
                    detectDragGestures(onDragStart = { onDragStart() }) { change, amount ->
                        change.consume()
                        onMove(amount.x / zoom, amount.y / zoom)
                    }
                },
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.primary,
            )
            OutlinedTextField(value = node.name, onValueChange = { onUpdate(node.copy(name = it)) }, modifier = Modifier.fillMaxWidth(), label = { Text("Nama konstruk") }, singleLine = true)
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                listOf("reflective", "formative", "composite").forEach { mode ->
                    TextButton(onClick = { onUpdate(node.copy(mode = mode)) }) { Text(if (node.mode == mode) "• ${mode.take(4)}" else mode.take(4), fontSize = 11.sp) }
                }
            }
            Text("Indikator · ${node.indicators.size}", style = MaterialTheme.typography.labelMedium)
            node.indicators.forEach { indicator ->
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text(indicator, Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                    TextButton(onClick = { onUpdate(node.copy(indicators = node.indicators - indicator)) }) { Text("×") }
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                OutlinedTextField(value = indicatorInput, onValueChange = { indicatorInput = it }, modifier = Modifier.weight(1f), label = { Text("Indikator") }, singleLine = true)
                TextButton(onClick = {
                    val value = indicatorInput.trim()
                    if (value.isNotEmpty() && value !in node.indicators) onUpdate(node.copy(indicators = node.indicators + value))
                    indicatorInput = ""
                }) { Text("Tambah") }
            }
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                TextButton(onClick = onConnect) { Text(connectLabel) }
                TextButton(onClick = onDelete) { Text("Hapus", color = MaterialTheme.colorScheme.error) }
            }
        }
    }
}

private fun nextConstructNumber(draft: CanvasDraft): Int = (draft.constructs.mapNotNull { it.id.removePrefix("construct_").toIntOrNull() }.maxOrNull() ?: 0) + 1

private fun encodeModel(draft: CanvasDraft): String = buildJsonObject {
    put("constructs", buildJsonArray {
        draft.constructs.forEach { node -> add(buildJsonObject {
            put("id", node.id); put("name", node.name); put("mode", node.mode)
            put("indicators", JsonArray(node.indicators.map { JsonPrimitive(it) }))
        }) }
    })
    put("paths", buildJsonArray { draft.paths.forEach { edge -> add(buildJsonObject { put("from", edge.from); put("to", edge.to) }) } })
    put("layout", buildJsonObject { draft.constructs.forEach { node -> put(node.id, buildJsonObject { put("x", node.x); put("y", node.y) }) } })
}.toString()

private fun encodeDraft(draft: CanvasDraft): String = encodeModel(draft)
private fun readDraft(text: String?): CanvasDraft = text?.let { runCatching { decodeDraft(it) }.getOrNull() } ?: CanvasDraft()
private fun decodeDraft(text: String): CanvasDraft {
    val root = Json.parseToJsonElement(text).jsonObject
    val sourceConstructs = root["constructs"] as? JsonArray ?: error("constructs field missing")
    val layout = root["layout"] as? JsonObject ?: JsonObject(emptyMap())
    val constructs = sourceConstructs.mapNotNull { element ->
        val value = element as? JsonObject ?: return@mapNotNull null
        val id = value.text("id"); if (id.isBlank()) return@mapNotNull null
        val position = layout[id] as? JsonObject
        Construct(
            id = id,
            name = value.text("name").ifBlank { id },
            mode = value.text("mode").takeIf { it in setOf("reflective", "formative", "composite") } ?: "reflective",
            indicators = (value["indicators"] as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull },
            x = position?.number("x")?.toFloat() ?: 80f,
            y = position?.number("y")?.toFloat() ?: 80f,
        )
    }
    require(constructs.map { it.id }.distinct().size == constructs.size) { "construct IDs must be unique" }
    val ids = constructs.map { it.id }.toSet()
    val paths = (root["paths"] as? JsonArray ?: JsonArray(emptyList())).mapNotNull { element ->
        val edge = element as? JsonObject ?: return@mapNotNull null
        val from = edge.text("from"); val to = edge.text("to")
        if (from in ids && to in ids && from != to) StructuralPath(from, to) else null
    }
    return CanvasDraft(constructs, paths)
}

private fun JsonObject.text(key: String): String = (this[key] as? JsonPrimitive)?.contentOrNull.orEmpty()
private fun JsonObject.number(key: String): Double? = (this[key] as? JsonPrimitive)?.doubleOrNull
private fun writeText(context: Context, uri: Uri, text: String) {
    val output = context.contentResolver.openOutputStream(uri, "wt") ?: error("Cannot open destination")
    output.bufferedWriter(Charsets.UTF_8).use { it.write(text) }
}
