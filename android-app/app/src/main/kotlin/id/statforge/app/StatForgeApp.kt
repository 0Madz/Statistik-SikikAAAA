package id.statforge.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.weight
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Analytics
import androidx.compose.material.icons.filled.Dataset
import androidx.compose.material.icons.filled.Hub
import androidx.compose.material.icons.filled.InsertChart
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.produceState
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.EngineErrorMapper
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import id.statforge.engine.api.EngineJson
import id.statforge.engine.api.JobPoll
import id.statforge.engine.api.MethodCatalog
import id.statforge.engine.api.MethodOption
import id.statforge.engine.api.MethodSlot
import id.statforge.engine.api.MethodSpec
import id.statforge.engine.api.RequestBuilder
import id.statforge.engine.api.SampleDataset
import id.statforge.engine.api.ValidationResult
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

private data class Workspace(val title: String, val description: String)
private val workspaces = listOf(
    Workspace("Data Studio", "Kelola dataset dan tinjau data."),
    Workspace("Analyze", "Pilih prosedur dari katalog mesin."),
    Workspace("Model Canvas", "Susun model statistik dan SEM."),
    Workspace("Output Studio", "Tinjau tabel dan hasil analisis."),
)

@Composable
fun StatForgeApp(gateway: EngineGateway?) {
    var selectedWorkspace by remember { mutableIntStateOf(1) }
    var resultHistory by remember { mutableStateOf<List<String>>(emptyList()) }
    var sessionGeneration by remember { mutableIntStateOf(0) }
    val sharedSession by produceState<EngineSession?>(initialValue = null, key1 = gateway, key2 = sessionGeneration) {
        value = gateway?.let { active ->
            withContext(Dispatchers.IO) { runCatching { active.newSession() }.getOrNull() }
        }
    }
    DisposableEffect(sharedSession) {
        onDispose { runCatching { sharedSession?.close() } }
    }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val wide = maxWidth >= 700.dp
        Scaffold(
            bottomBar = {
                if (!wide) {
                    NavigationBar {
                        workspaces.forEachIndexed { index, item ->
                            NavigationBarItem(
                                selected = selectedWorkspace == index,
                                onClick = { selectedWorkspace = index },
                                icon = { WorkspaceIcon(index) },
                                label = { Text(item.title) },
                            )
                        }
                    }
                }
            },
        ) { padding ->
            Row(Modifier.fillMaxSize().padding(padding)) {
                if (wide) {
                    NavigationRail {
                        workspaces.forEachIndexed { index, item ->
                            NavigationRailItem(
                                selected = selectedWorkspace == index,
                                onClick = { selectedWorkspace = index },
                                icon = { WorkspaceIcon(index) },
                                label = { Text(item.title) },
                            )
                        }
                    }
                }
                Surface(Modifier.weight(1f).fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                    WorkspaceScreen(
                        index = selectedWorkspace,
                        gateway = gateway,
                        session = sharedSession,
                        onRetrySession = { sessionGeneration += 1 },
                        results = resultHistory,
                        onResult = { result -> resultHistory = (listOf(result) + resultHistory).take(20) },
                        onViewResults = { selectedWorkspace = 3 },
                        modifier = Modifier.fillMaxSize().padding(horizontal = 20.dp, vertical = 16.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun WorkspaceIcon(index: Int) {
    when (index) {
        0 -> androidx.compose.material3.Icon(Icons.Default.Dataset, contentDescription = "Data Studio")
        1 -> androidx.compose.material3.Icon(Icons.Default.Analytics, contentDescription = "Analyze")
        2 -> androidx.compose.material3.Icon(Icons.Default.Hub, contentDescription = "Model Canvas")
        else -> androidx.compose.material3.Icon(Icons.Default.InsertChart, contentDescription = "Output Studio")
    }
}

@Composable
private fun WorkspaceScreen(index: Int, gateway: EngineGateway?, session: EngineSession?, onRetrySession: () -> Unit, results: List<String>, onResult: (String) -> Unit, onViewResults: () -> Unit, modifier: Modifier = Modifier) {
    if (index == 2) {
        id.statforge.canvas.ModelCanvasRoute(modifier)
        return
    }
    if (gateway == null) {
        Column(modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Text("StatForge", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
            Text("Mesin statistik belum terpasang", style = MaterialTheme.typography.headlineMedium)
            Text("Build ini belum menyertakan engine-bridge. StatForge tidak membuat data atau hasil analisis palsu.")
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(workspaces[index].title, style = MaterialTheme.typography.titleLarge)
                    Text(workspaces[index].description)
                    Text("Workspace siap menampilkan fungsi setelah mesin statistik tersedia.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        return
    }

    if (session == null) {
        Column(modifier, verticalArrangement = Arrangement.spacedBy(12.dp)) {
            CircularProgressIndicator()
            Text("Sesi mesin statistik belum tersedia.")
            Text("Mencoba kembali akan membuka sesi baru untuk seluruh workspace.", style = MaterialTheme.typography.bodySmall)
            Button(onClick = onRetrySession) { Text("Coba buka sesi lagi") }
        }
        return
    }
    when (index) {
        0 -> id.statforge.datastudio.DataStudioRoute(gateway, session, modifier)
        1 -> AnalyzeWorkspace(gateway, session, onResult, onViewResults, modifier)
        2 -> id.statforge.canvas.ModelCanvasRoute(modifier)
        else -> id.statforge.output.OutputStudioRoute(results = results, session = session, modifier = modifier)
    }
}

@Composable
private fun WorkspacePlaceholder(title: String, detail: String, modifier: Modifier) {
    Column(modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Text("STATFORGE / WORKSPACE", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text(title, style = MaterialTheme.typography.headlineMedium)
        Card(Modifier.fillMaxWidth()) { Text(detail, Modifier.padding(20.dp)) }
        Text("Kerangka A1", color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun AnalyzeWorkspace(gateway: EngineGateway, session: EngineSession, onResult: (String) -> Unit, onViewResults: () -> Unit, modifier: Modifier) {
    val scope = rememberCoroutineScope()
    var catalog by remember { mutableStateOf<MethodCatalog?>(null) }
    var samples by remember { mutableStateOf<List<SampleDataset>>(emptyList()) }
    var dataset by remember { mutableStateOf<DatasetInfo?>(null) }
    var selectedMethod by remember { mutableStateOf<MethodSpec?>(null) }
    var profile by remember { mutableStateOf("neutral") }
    var running by remember { mutableStateOf(false) }
    var activeJob by remember { mutableStateOf<EngineJob?>(null) }
    var progress by remember { mutableIntStateOf(0) }
    var notice by remember { mutableStateOf("") }
    var resultJson by remember { mutableStateOf("") }
    var validation by remember { mutableStateOf<ValidationResult?>(null) }
    var validationBusy by remember { mutableStateOf(false) }
    var validationGeneration by remember { mutableIntStateOf(0) }
    var expertMode by remember { mutableStateOf(false) }
    var search by remember { mutableStateOf("") }
    var selectedRoles by remember { mutableStateOf<Map<String, List<String>>>(emptyMap()) }
    var selectedOptions by remember { mutableStateOf<Map<String, JsonElement>>(emptyMap()) }
    var activeSlot by remember { mutableStateOf<MethodSlot?>(null) }

    androidx.compose.runtime.LaunchedEffect(gateway) {
        val loaded = withContext(Dispatchers.IO) {
            val methods = runCatching { EngineJson.decode<MethodCatalog>(gateway.listMethods()) }.getOrNull()
            val availableSamples = runCatching { EngineJson.decode<List<SampleDataset>>(gateway.listSampleDatasets()) }.getOrDefault(emptyList())
            methods to availableSamples
        }
        catalog = loaded.first
        samples = loaded.second
    }

    androidx.compose.runtime.LaunchedEffect(selectedMethod?.id, profile) {
        val method = selectedMethod
        selectedOptions = method?.options.orEmpty().mapNotNull { option ->
            val value = option.default_by_profile[profile] ?: option.default
            value?.let { option.key to it }
        }.toMap()
    }

    androidx.compose.runtime.LaunchedEffect(dataset?.dataset_id, selectedMethod?.id, profile, selectedRoles, selectedOptions, session) {
        val generation = ++validationGeneration
        val ds = dataset
        val method = selectedMethod
        val activeSession = session
        if (ds == null || method == null || activeSession == null) {
            validation = null
            validationBusy = false
            return@LaunchedEffect
        }
        if (method.slots.any { it.required && selectedRoles[it.key].orEmpty().size < maxOf(1, it.min) }) {
            validation = null
            validationBusy = false
            notice = "Lengkapi pemetaan variabel wajib sebelum menjalankan metode."
            return@LaunchedEffect
        }
        val request = RequestBuilder.build(method.id, ds.dataset_id, profile, selectedRoles, JsonObject(selectedOptions), seed = 2026L)
        validationBusy = true
        try {
            validation = withContext(Dispatchers.IO) {
                EngineJson.decode<ValidationResult>(activeSession.validateRequest(request))
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            validation = null
            notice = "Validasi prasyarat dari mesin belum dapat diselesaikan."
        } finally {
            if (generation == validationGeneration) validationBusy = false
        }
    }

    Column(modifier, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("STATFORGE / ANALYZE & CONSOLE", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text("Pilih metode. Jalankan saat dataset tersedia.", style = MaterialTheme.typography.headlineMedium)
        if (dataset == null) {
            Text("Langkah 1 · muat dataset sample", style = MaterialTheme.typography.titleLarge)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                samples.forEach { sample ->
                    OutlinedButton(
                        onClick = {
                            scope.launch {
                                val loaded = withContext(Dispatchers.IO) { runCatching { EngineJson.decode<DatasetInfo>(session.loadSampleDataset(sample.id)) } }
                                loaded.onSuccess {
                                    dataset = it
                                    selectedRoles = selectedMethod?.let { method -> defaultRoles(method, it) }.orEmpty()
                                    notice = "Dataset siap: ${it.name}"
                                }
                                    .onFailure { notice = "Dataset sample tidak dapat dimuat dari mesin." }
                            }
                        },
                    ) { Text(sample.title_id.ifBlank { sample.id }, maxLines = 1) }
                }
            }
        } else {
            Text("Dataset: ${dataset!!.name} · ${dataset!!.n_rows} baris", color = MaterialTheme.colorScheme.primary)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("neutral", "spss", "stata", "eviews", "smartpls").forEach { item ->
                TextButton(onClick = { profile = item }) { Text(if (profile == item) "• ${item.uppercase()}" else item.uppercase()) }
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Text("Mode:", style = MaterialTheme.typography.labelLarge)
            TextButton(onClick = { expertMode = false }) { Text(if (!expertMode) "• Guided" else "Guided") }
            TextButton(onClick = { expertMode = true }) { Text(if (expertMode) "• Expert" else "Expert") }
        }
        Text("Langkah 2 · pilih prosedur dari katalog", style = MaterialTheme.typography.titleLarge)
        OutlinedTextField(
            value = search,
            onValueChange = { search = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Cari metode") },
            singleLine = true,
        )
        val methods = catalog?.methods.orEmpty().filter {
            search.isBlank() || it.id.contains(search, ignoreCase = true) || it.title_id.contains(search, ignoreCase = true) || it.title_en.contains(search, ignoreCase = true) || it.family.contains(search, ignoreCase = true)
        }
        if (methods.isEmpty()) Text("Tidak ada metode yang cocok di katalog mesin.")
        LazyColumn(Modifier.weight(1f, fill = false), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            items(methods, key = { it.id }) { method ->
                val active = method.status == "implemented"
                Card(Modifier.fillMaxWidth()) {
                    Row(Modifier.fillMaxWidth().padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(method.title_id.ifBlank { method.id }, fontWeight = FontWeight.SemiBold)
                            Text(method.description_id.ifBlank { method.family }, style = MaterialTheme.typography.bodySmall)
                            Text(if (active) "Tersedia" else "Segera hadir", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
                        }
                        TextButton(onClick = {
                            selectedMethod = method
                            selectedRoles = dataset?.let { defaultRoles(method, it) }.orEmpty()
                            validation = null
                        }, enabled = active) { Text(if (selectedMethod?.id == method.id) "Dipilih" else "Pilih") }
                    }
                }
            }
        }
        selectedMethod?.let { method ->
            Text("Dipilih: ${method.title_id.ifBlank { method.id }}", style = MaterialTheme.typography.titleLarge)
            method.slots.forEach { slot ->
                val chosen = selectedRoles[slot.key].orEmpty()
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(slot.label_id.ifBlank { slot.key }, style = MaterialTheme.typography.labelLarge)
                        Text(chosen.joinToString().ifBlank { if (slot.required) "Pilih variabel wajib" else "Opsional" }, style = MaterialTheme.typography.bodySmall)
                    }
                    TextButton(onClick = { activeSlot = slot }, enabled = dataset != null) { Text("Petakan") }
                }
            }
            if (method.options.isNotEmpty()) {
                Text("Opsi metode", style = MaterialTheme.typography.titleMedium)
                method.options.filter { expertMode || !it.advanced }.forEach { option ->
                    OptionEditor(option = option, profile = profile, value = selectedOptions[option.key], onValueChange = { value ->
                        selectedOptions = selectedOptions + (option.key to value)
                    })
                }
                if (!expertMode && method.options.any { it.advanced }) {
                    Text("Opsi lanjutan tersembunyi dalam Guided Mode.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Button(
                enabled = !running && !validationBusy && dataset != null && validation?.ok == true,
                onClick = {
                    scope.launch {
                        running = true; progress = 0; resultJson = ""; notice = ""
                        try {
                            val ds = dataset!!
                            val roles = selectedRoles
                            val request = RequestBuilder.build(method.id, ds.dataset_id, profile, roles, JsonObject(selectedOptions), seed = 2026L)
                            val checked = withContext(Dispatchers.IO) { EngineJson.decode<ValidationResult>(session.validateRequest(request)) }
                            validation = checked
                            if (!checked.ok) {
                                notice = checked.issues.firstOrNull { it.severity == "error" }?.message_id ?: "Periksa pemetaan variabel sebelum menjalankan metode."
                            } else {
                                val job = withContext(Dispatchers.IO) { session.runMethod(request) }
                                activeJob = job
                                try {
                                    var poll: JobPoll
                                    do {
                                        poll = withContext(Dispatchers.IO) { EngineJson.decode<JobPoll>(job.poll()) }
                                        progress = poll.progress.coerceIn(0, 100)
                                        if (poll.state == "running" || poll.state == "queued") delay(100)
                                    } while (poll.state == "running" || poll.state == "queued")
                                    if (poll.state == "succeeded") {
                                        resultJson = poll.result?.toString().orEmpty()
                                        if (resultJson.isNotBlank()) onResult(resultJson)
                                        notice = "Analisis selesai. Hasil berasal dari mesin statistik."
                                    } else if (poll.state == "failed") {
                                        val err = poll.error?.toString().orEmpty()
                                        notice = EngineErrorMapper.map(err, "id-ID").message
                                    } else notice = "Analisis dibatalkan."
                                } finally {
                                    activeJob = null
                                    withContext(Dispatchers.IO) { job.close() }
                                }
                            }
                        } catch (failure: Exception) {
                            notice = EngineErrorMapper.map((failure as? id.statforge.engine.api.EngineException)?.errorJson ?: "{}", "id-ID").message
                        } finally { running = false }
                    }
                },
            ) { Text(when { running -> "Menghitung… $progress%"; validationBusy -> "Memeriksa variabel…"; else -> "Jalankan analisis" }) }
            if (running) OutlinedButton(enabled = activeJob != null, onClick = {
                scope.launch { withContext(Dispatchers.IO) { runCatching { activeJob?.cancel() } } }
            }) { Text(if (activeJob == null) "Menyiapkan job…" else "Batalkan") }
            }
        }
        validation?.issues?.forEach { issue ->
            Text("${issue.severity.uppercase()}: ${issue.message_id.ifBlank { issue.code }}", color = MaterialTheme.colorScheme.tertiary)
            issue.fix?.let { fix ->
                Text("Saran mesin: ${fix.label_id.ifBlank { fix.action_id }} · otomatisasi menunggu kontrak aksi dataset v1.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        if (running) CircularProgressIndicator(progress = { progress / 100f })
        if (notice.isNotBlank()) Text(notice)
        if (resultJson.isNotBlank()) {
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Hasil diterima dan disimpan di Output Studio.", style = MaterialTheme.typography.bodyMedium)
                    OutlinedButton(onClick = onViewResults) { Text("Buka Output Studio") }
                }
            }
        }
    }

    val slot = activeSlot
    val ds = dataset
    if (slot != null && ds != null) {
        AlertDialog(
            onDismissRequest = { activeSlot = null },
            title = { Text("Pemetaan ${slot.label_id.ifBlank { slot.key }}") },
            text = {
                Column(Modifier.heightIn(max = 360.dp).verticalScroll(rememberScrollState())) {
                    ds.columns.filter { column -> slot.accepts.dtypes.isEmpty() || column.dtype in slot.accepts.dtypes }
                        .filter { column -> slot.accepts.measures.isEmpty() || column.measure in slot.accepts.measures }
                        .forEach { column ->
                            val current = selectedRoles[slot.key].orEmpty()
                            val checked = column.name in current
                            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                                Checkbox(
                                    checked = checked,
                                    onCheckedChange = { next ->
                                        val nextValues = if (!next) current - column.name else if (current.size < slot.max) current + column.name else current
                                        selectedRoles = selectedRoles + (slot.key to nextValues)
                                        validation = null
                                    },
                                )
                                Column {
                                    Text(column.name)
                                    Text("${column.measure} · ${column.dtype}", style = MaterialTheme.typography.bodySmall)
                                }
                            }
                        }
                }
            },
            confirmButton = { TextButton(onClick = { activeSlot = null }) { Text("Selesai") } },
        )
    }
}

@Composable
private fun OptionEditor(
    option: MethodOption,
    profile: String,
    value: JsonElement?,
    onValueChange: (JsonElement) -> Unit,
) {
    val label = option.label_id.ifBlank { option.key }
    val initial = value ?: option.default_by_profile[profile] ?: option.default
    when (option.type) {
        "bool" -> {
            val checked = (initial as? JsonPrimitive)?.content?.toBooleanStrictOrNull() ?: false
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text(label, Modifier.weight(1f))
                Switch(checked = checked, onCheckedChange = { onValueChange(JsonPrimitive(it)) })
            }
        }
        "enum" -> {
            val choices = option.choices
            val current = initial?.toString()
            val selected = choices.firstOrNull { it.toString() == current } ?: choices.firstOrNull()
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(label)
                    Text(selected?.toString()?.removeSurrounding("\"") ?: "Belum dipilih", style = MaterialTheme.typography.bodySmall)
                }
                TextButton(onClick = {
                    if (choices.isNotEmpty()) {
                        val currentIndex = choices.indexOfFirst { it.toString() == current }
                        onValueChange(choices[(currentIndex + 1).mod(choices.size)])
                    }
                }, enabled = choices.size > 1) { Text("Ubah") }
            }
        }
        else -> {
            var text by remember(option.key, value, profile) {
                mutableStateOf((initial as? JsonPrimitive)?.content ?: "")
            }
            OutlinedTextField(
                value = text,
                onValueChange = { next ->
                    text = next
                    parseOptionValue(option.type, next)?.let(onValueChange)
                },
                modifier = Modifier.fillMaxWidth(),
                label = { Text(label) },
                singleLine = true,
            )
        }
    }
}

private fun parseOptionValue(type: String, text: String): JsonElement? = when (type) {
    "int" -> text.toLongOrNull()?.let(::JsonPrimitive)
    "float" -> text.toDoubleOrNull()?.takeIf { it.isFinite() }?.let(::JsonPrimitive)
    "string" -> JsonPrimitive(text)
    else -> null
}

private fun defaultRoles(method: MethodSpec, dataset: DatasetInfo): Map<String, List<String>> =
    method.slots.associate { slot ->
        val compatible = dataset.columns.filter { column ->
            (slot.accepts.dtypes.isEmpty() || column.dtype in slot.accepts.dtypes) &&
                (slot.accepts.measures.isEmpty() || column.measure in slot.accepts.measures)
        }
        val count = maxOf(slot.min, if (slot.required) 1 else 0).coerceAtMost(slot.max).coerceAtMost(compatible.size)
        slot.key to compatible.take(count).map { it.name }
    }
