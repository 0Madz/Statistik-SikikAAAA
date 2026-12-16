package id.statforge.datastudio

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewmodel.compose.viewModel
import id.statforge.engine.api.DatasetColumn
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import id.statforge.engine.api.RowsWindow
import id.statforge.engine.api.SampleDataset
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.util.Locale

private const val GRID_COLUMN_WIDTH = 144
@Composable
fun DataStudioRoute(gateway: EngineGateway, session: EngineSession, modifier: Modifier = Modifier) {
    val factory = remember(gateway, session) {
        object : ViewModelProvider.Factory {
            @Suppress("UNCHECKED_CAST")
            override fun <T : ViewModel> create(modelClass: Class<T>): T = DataStudioViewModel(gateway, session) as T
        }
    }
    val model: DataStudioViewModel = viewModel(factory = factory)
    val state by model.state.collectAsState()
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var operationEditor by remember { mutableStateOf(false) }

    val importLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) scope.launch {
            runCatching {
                withContext(Dispatchers.IO) { copySafFileToCache(context, uri) }
            }.onSuccess { imported -> model.openFile(imported.file.absolutePath, imported.format, imported.displayName) }
                .onFailure { model.reportNotice("Berkas tidak dapat dibaca dari penyimpanan perangkat.") }
        }
    }
    val exportLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/csv")) { uri ->
        if (uri != null) scope.launch {
            var temp: File? = null
            runCatching {
                temp = withContext(Dispatchers.IO) { File.createTempFile("statforge-export-", ".csv", context.cacheDir) }
                temp!!.delete()
                if (model.saveDataset(temp!!.absolutePath, "csv")) {
                    withContext(Dispatchers.IO) { copyCacheFileToSaf(context, temp!!, uri) }
                    model.reportNotice("Dataset diekspor sebagai CSV.")
                }
            }.onFailure { model.reportNotice("Berkas ekspor tidak dapat ditulis ke lokasi yang dipilih.") }
            temp?.let { withContext(Dispatchers.IO) { it.delete() } }
        }
    }

    Column(modifier.fillMaxSize().padding(horizontal = 18.dp, vertical = 14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("STATFORGE / DATA STUDIO", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text("Ruang kerja data", style = MaterialTheme.typography.headlineMedium)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedButton(onClick = { importLauncher.launch(arrayOf("*/*")) }, enabled = state.engineReady && !state.busy) {
                Text("Impor berkas")
            }
            OutlinedButton(onClick = { exportLauncher.launch("statforge-data.csv") }, enabled = state.dataset != null && !state.busy) {
                Text("Ekspor CSV")
            }
            Spacer(Modifier.weight(1f))
            if (state.busy) CircularProgressIndicator(Modifier.width(24.dp).height(24.dp), strokeWidth = 2.dp)
        }

        if (state.dataset == null) {
            Text("Buka berkas CSV, TSV, Parquet, SAV, ZSAV, atau DTA; atau mulai dengan sample bawaan.")
            Text("Sample dataset", style = MaterialTheme.typography.titleLarge)
            if (!state.engineReady) {
                Text("Menghubungkan mesin statistik…", color = MaterialTheme.colorScheme.onSurfaceVariant)
            } else if (state.samples.isEmpty()) {
                Text("Mesin belum menyediakan sample dataset.", color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items(state.samples, key = SampleDataset::id) { sample ->
                    SampleCard(sample = sample, enabled = !state.busy, onClick = { model.openSample(sample.id) })
                }
            }
        } else {
            DatasetWorkspace(state = state, onUndo = model::undo, onRedo = model::redo,
                onPrevious = model::loadPrevious, onNext = model::loadNext, onInspect = model::inspectColumn,
                onOperations = { operationEditor = true })
        }

        state.notice?.let { message ->
            Surface(color = MaterialTheme.colorScheme.secondaryContainer, shape = RoundedCornerShape(12.dp)) {
                Text(message, Modifier.fillMaxWidth().padding(12.dp), color = MaterialTheme.colorScheme.onSecondaryContainer)
            }
        }
    }

    if (operationEditor && state.dataset != null) {
        DatasetOperationDialog(
            dataset = state.dataset,
            busy = state.busy,
            onDismiss = { operationEditor = false },
            onSubmit = { kind, input ->
                runCatching { DatasetOperationFactory.build(kind, state.dataset.revision, input, state.dataset) }
                    .onSuccess { request -> model.applyOperation(request); operationEditor = false }
                    .onFailure { failure -> model.reportNotice(failure.message ?: "Periksa kembali isian operasi dataset.") }
            },
        )
    }

    val selected = state.selectedColumn?.let { index -> state.dataset?.columns?.firstOrNull { it.index == index } }
    if (selected != null) {
        ColumnInspectorSheet(
            column = selected,
            profile = state.selectedProfile,
            onDismiss = model::dismissInspector,
        )
    }
}

@Composable
private fun SampleCard(sample: SampleDataset, enabled: Boolean, onClick: () -> Unit) {
    Card(
        onClick = onClick,
        enabled = enabled,
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
    ) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(sample.title_id.ifBlank { sample.id }, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
            Text(sample.description_id.ifBlank { "Dataset contoh tersemat pada mesin statistik." }, style = MaterialTheme.typography.bodyMedium)
            if (sample.suitable_for.isNotEmpty()) Text("Cocok untuk ${sample.suitable_for.size} metode", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
        }
    }
}

@Composable
private fun DatasetWorkspace(
    state: DataStudioState,
    onUndo: () -> Unit,
    onRedo: () -> Unit,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
    onInspect: (Int) -> Unit,
    onOperations: () -> Unit,
) {
    val dataset = state.dataset ?: return
    val horizontal = rememberScrollState()
    Card(Modifier.fillMaxWidth(), colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
            Text(dataset.name, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.SemiBold)
            Text("${dataset.n_rows} baris · ${dataset.n_cols} kolom · revisi ${dataset.revision}", style = MaterialTheme.typography.bodyMedium)
            Text("${dataset.columns.count { it.n_missing > 0 }} kolom memiliki nilai hilang", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            TextButton(onClick = onUndo, enabled = dataset.can_undo && !state.busy) { Text("Undo") }
            TextButton(onClick = onRedo, enabled = dataset.can_redo && !state.busy) { Text("Redo") }
            TextButton(onClick = onOperations, enabled = !state.busy) { Text("Transformasi") }
        }
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text("Baris ${state.offset + 1}–${(state.offset + (state.rows?.row_count ?: 0)).coerceAtMost(dataset.n_rows)}", style = MaterialTheme.typography.labelMedium)
            Spacer(Modifier.weight(1f))
            TextButton(onClick = onPrevious, enabled = state.canLoadPrevious && !state.busy) { Text("Sebelumnya") }
            TextButton(onClick = onNext, enabled = state.canLoadNext && !state.busy) { Text("Berikutnya") }
        }
    }

    if (dataset.columns.isNotEmpty()) {
        Column(Modifier.fillMaxWidth()) {
            Row(Modifier.fillMaxWidth().horizontalScroll(horizontal)) {
                GridCell("Baris", width = 58, header = true)
                dataset.columns.forEach { column ->
                    ColumnHeader(column = column, onClick = { onInspect(column.index) })
                }
            }
            val window = state.rows
            if (window == null) {
                Box(Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) {
                    Text("Memuat jendela data…")
                }
            } else if (window.row_count == 0) {
                Box(Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) {
                    Text("Dataset tidak memiliki baris pada jendela ini.")
                }
            } else {
                PagedDataGrid(window = window, columns = dataset.columns.map { it.index }, horizontal = horizontal,
                    modifier = Modifier.fillMaxWidth().weight(1f))
            }
        }
    } else {
        Card(Modifier.fillMaxWidth()) { Text("Dataset tidak memiliki kolom untuk ditampilkan.", Modifier.padding(16.dp)) }
    }
}

@Composable
private fun PagedDataGrid(window: RowsWindow, columns: List<Int>, horizontal: androidx.compose.foundation.ScrollState, modifier: Modifier) {
    val columnWindows = remember(window) { window.columns.associateBy { it.index } }
    LazyColumn(modifier) {
        items(window.row_count, key = { index -> window.offset + index }) { localRow ->
            Row(Modifier.fillMaxWidth().horizontalScroll(horizontal)) {
                GridCell((window.offset + localRow + 1).toString(), width = 58, header = false)
                columns.forEach { columnIndex ->
                    val columnWindow = columnWindows[columnIndex]
                    val raw = columnWindow?.values?.getOrNull(localRow)
                    GridCell(raw.toDisplayString(), width = GRID_COLUMN_WIDTH, header = false)
                }
            }
        }
    }
}

@Composable
private fun ColumnHeader(column: DatasetColumn, onClick: () -> Unit) {
    Card(
        onClick = onClick,
        modifier = Modifier.width(GRID_COLUMN_WIDTH.dp).heightIn(min = 48.dp).padding(end = 1.dp),
        shape = RoundedCornerShape(topStart = 10.dp, topEnd = 10.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
        border = BorderStroke(0.5.dp, MaterialTheme.colorScheme.outlineVariant),
    ) {
        Column(Modifier.padding(horizontal = 10.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(column.name, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.labelLarge)
            Text("${column.dtype} · ${column.measure}", maxLines = 1, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun GridCell(value: String, width: Int, header: Boolean) {
    Surface(
        modifier = Modifier.width(width.dp).padding(end = 1.dp, bottom = 1.dp),
        color = if (header) MaterialTheme.colorScheme.surfaceContainerHigh else MaterialTheme.colorScheme.surface,
        border = BorderStroke(0.5.dp, MaterialTheme.colorScheme.outlineVariant),
    ) {
        Text(
            value,
            Modifier.padding(horizontal = 9.dp, vertical = 8.dp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = if (header) MaterialTheme.typography.labelMedium else MaterialTheme.typography.bodySmall.copy(fontFeatureSettings = "tnum"),
        )
    }
}

@Composable
private fun ColumnInspectorSheet(
    column: DatasetColumn,
    profile: id.statforge.engine.api.ColumnProfile?,
    onDismiss: () -> Unit,
) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 22.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text("Column Inspector", style = MaterialTheme.typography.headlineSmall)
            Text(column.name, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.SemiBold)
            Text("${column.dtype} · ${column.measure} · ${column.n_missing} missing", style = MaterialTheme.typography.bodyMedium)
            if (profile == null) {
                Text("Menghitung profil kolom…", color = MaterialTheme.colorScheme.onSurfaceVariant)
            } else {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    ProfileMetric("Nilai hilang", profile.missing_count.toString(), Modifier.weight(1f))
                    ProfileMetric("Nilai unik", profile.n_unique.toString(), Modifier.weight(1f))
                }
                if (profile.stats.isNotEmpty()) {
                    Text("Ringkasan deskriptif", style = MaterialTheme.typography.titleMedium)
                    profile.stats.entries.forEach { (name, value) ->
                        Text("$name  ${value?.let { "%.3f".format(Locale.US, it) } ?: "—"}", style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"))
                    }
                }
                if (profile.sparkline_bins.isNotEmpty()) {
                    Text("Distribusi ringkas", style = MaterialTheme.typography.titleMedium)
                    Row(Modifier.fillMaxWidth().height(48.dp), horizontalArrangement = Arrangement.spacedBy(2.dp), verticalAlignment = Alignment.Bottom) {
                        val maximum = profile.sparkline_bins.maxOrNull()?.coerceAtLeast(1.0) ?: 1.0
                        profile.sparkline_bins.take(48).forEach { bin ->
                            Surface(
                                Modifier.weight(1f).height((8 + 36 * (bin / maximum)).dp),
                                color = MaterialTheme.colorScheme.tertiaryContainer,
                                shape = RoundedCornerShape(topStart = 2.dp, topEnd = 2.dp),
                            ) {}
                        }
                    }
                }
            }
            Text("Operasi kolom akan tersedia setelah format operasi dataset v1 dibekukan oleh mesin.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun ProfileMetric(label: String, value: String, modifier: Modifier = Modifier) {
    Card(modifier, colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh)) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(label, style = MaterialTheme.typography.labelMedium)
            Text(value, style = MaterialTheme.typography.titleLarge.copy(fontFeatureSettings = "tnum"))
        }
    }
}

private data class ImportedFile(val file: File, val displayName: String, val format: String)

private fun copySafFileToCache(context: Context, uri: Uri): ImportedFile {
    val displayName = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
        if (cursor.moveToFirst()) cursor.getString(0).orEmpty() else ""
    }.orEmpty()
    val extension = DatasetFileFormats.fromDisplayName(displayName) ?: error("Unsupported dataset format")
    val target = File.createTempFile("statforge-import-", ".$extension", context.cacheDir)
    val input = context.contentResolver.openInputStream(uri) ?: error("Cannot open selected file")
    input.use { source -> target.outputStream().buffered().use(source::copyTo) }
    return ImportedFile(target, displayName, extension)
}

private fun copyCacheFileToSaf(context: Context, source: File, destination: Uri) {
    val output = context.contentResolver.openOutputStream(destination, "wt") ?: error("Cannot open destination")
    source.inputStream().buffered().use { input -> output.buffered().use(input::copyTo) }
}

private fun kotlinx.serialization.json.JsonElement?.toDisplayString(): String = when {
    this == null || this is kotlinx.serialization.json.JsonNull -> "—"
    this is kotlinx.serialization.json.JsonPrimitive && isString -> content
    this is kotlinx.serialization.json.JsonPrimitive -> content
    else -> toString()
}

@OptIn(androidx.compose.material3.ExperimentalMaterial3Api::class)
@Composable
private fun DatasetOperationDialog(
    dataset: id.statforge.engine.api.DatasetInfo,
    busy: Boolean,
    onDismiss: () -> Unit,
    onSubmit: (DatasetOperationKind, Map<String, String>) -> Unit,
) {
    var kind by remember { mutableStateOf(DatasetOperationKind.SET_MEASURE) }
    var values by remember { mutableStateOf(operationDefaults(kind)) }
    var menuExpanded by remember { mutableStateOf(false) }
    var confirmDrop by remember { mutableStateOf(false) }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Operasi dataset · revisi ${dataset.revision}") },
        text = {
            Column(Modifier.heightIn(max = 440.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Box {
                    OutlinedButton(onClick = { menuExpanded = true }) { Text(kind.label) }
                    DropdownMenu(expanded = menuExpanded, onDismissRequest = { menuExpanded = false }) {
                        DatasetOperationKind.entries.forEach { item ->
                            DropdownMenuItem(
                                text = { Text(item.label) },
                                onClick = {
                                    kind = item
                                    values = operationDefaults(item)
                                    menuExpanded = false
                                },
                            )
                        }
                    }
                }
                if (kind.fields.isEmpty()) {
                    Text("Filter aktif akan dibersihkan tanpa menghapus baris.", style = MaterialTheme.typography.bodyMedium)
                }
                kind.fields.forEach { (field, label) ->
                    OutlinedTextField(
                        value = values[field].orEmpty(),
                        onValueChange = { next -> values = values + (field to next) },
                        modifier = Modifier.fillMaxWidth(),
                        label = { Text(label) },
                        singleLine = true,
                    )
                }
                Text(
                    "Ekspresi compute/filter dibangun sebagai AST terbatas; teks tidak dieksekusi sebagai kode. Tiap operasi memakai revision guard.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        confirmButton = {
            TextButton(
                enabled = !busy,
                onClick = {
                    if (kind == DatasetOperationKind.DROP_COLUMN) confirmDrop = true else onSubmit(kind, values)
                },
            ) { Text(if (kind == DatasetOperationKind.DROP_COLUMN) "Lanjutkan" else "Terapkan") }
        },
        dismissButton = { TextButton(onClick = onDismiss, enabled = !busy) { Text("Batal") } },
    )
    if (confirmDrop) {
        AlertDialog(
            onDismissRequest = { confirmDrop = false },
            title = { Text("Hapus kolom secara permanen?") },
            text = { Text("Kolom yang dihapus akan berubah pada dataset aktif. Undo tersedia bila mesin mendukung history.") },
            confirmButton = {
                TextButton(onClick = { confirmDrop = false; onSubmit(kind, values) }, enabled = !busy) { Text("Hapus kolom") }
            },
            dismissButton = { TextButton(onClick = { confirmDrop = false }) { Text("Kembali") } },
        )
    }
}

private fun operationDefaults(kind: DatasetOperationKind): Map<String, String> = kind.fields.associate { (field, _) ->
    field to when (field) {
        "measure" -> "scale"
        "operator" -> if (kind == DatasetOperationKind.COMPUTE) "add" else "eq"
        "value" -> if (kind == DatasetOperationKind.COMPUTE) "0" else ""
        "unmatched" -> "keep"
        "mode" -> "merge"
        "direction" -> "asc"
        "drop_original" -> "false"
        else -> ""
    }
}
