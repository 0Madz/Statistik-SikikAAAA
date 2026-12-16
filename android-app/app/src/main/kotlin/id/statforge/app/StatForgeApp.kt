package id.statforge.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.weight
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Analytics
import androidx.compose.material.icons.filled.Dataset
import androidx.compose.material.icons.filled.Hub
import androidx.compose.material.icons.filled.InsertChart
import androidx.compose.material3.Button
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
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import id.statforge.engine.api.EngineJson
import id.statforge.engine.api.JobPoll
import id.statforge.engine.api.MethodCatalog
import id.statforge.engine.api.MethodSpec
import id.statforge.engine.api.RequestBuilder
import id.statforge.engine.api.SampleDataset
import id.statforge.engine.api.ValidationResult
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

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
    var wide by remember { mutableStateOf(false) }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        wide = maxWidth >= 700.dp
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
private fun WorkspaceScreen(index: Int, gateway: EngineGateway?, modifier: Modifier = Modifier) {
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

    when (index) {
        0 -> DataWorkspace(gateway, modifier)
        1 -> AnalyzeWorkspace(gateway, modifier)
        2 -> WorkspacePlaceholder("Model Canvas", "Konstruk, jalur, moderasi, dan model SEM akan ditampilkan dari proyek mesin.", modifier)
        else -> WorkspacePlaceholder("Output Studio", "Tabel, grafik, sitasi, dan ekspor akan ditampilkan dari hasil mesin.", modifier)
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
private fun DataWorkspace(gateway: EngineGateway, modifier: Modifier) {
    val scope = rememberCoroutineScope()
    var samples by remember { mutableStateOf<List<SampleDataset>>(emptyList()) }
    var data by remember { mutableStateOf<DatasetInfo?>(null) }
    var rowsJson by remember { mutableStateOf("") }
    var notice by remember { mutableStateOf("") }
    var session by remember(gateway) { mutableStateOf<EngineSession?>(null) }
    DisposableEffect(session, scope) {
        onDispose { session?.let { current -> scope.launch(Dispatchers.IO) { runCatching { current.close() } } } }
    }

    androidx.compose.runtime.LaunchedEffect(gateway) {
        val loaded = withContext(Dispatchers.IO) {
            val created = runCatching { gateway.newSession() }.getOrNull()
            val catalog = runCatching { EngineJson.decode<List<SampleDataset>>(gateway.listSampleDatasets()) }.getOrDefault(emptyList())
            created to catalog
        }
        session = loaded.first
        samples = loaded.second
    }
    Column(modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Text("STATFORGE / DATA STUDIO", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text("Data Studio", style = MaterialTheme.typography.headlineMedium)
        Text("Buka sample dataset bawaan untuk memulai. Data dimuat langsung dari engine.")
        if (samples.isEmpty()) Text("Katalog sample belum tersedia.", color = MaterialTheme.colorScheme.onSurfaceVariant)
        samples.forEach { sample ->
            OutlinedButton(
                onClick = {
                    scope.launch {
                        val result = withContext(Dispatchers.IO) {
                            runCatching { EngineJson.decode<DatasetInfo>(session!!.loadSampleDataset(sample.id)) }
                        }
                        result.onSuccess {
                            data = it
                            notice = "Dataset dimuat: ${it.name.ifBlank { sample.title_id }}"
                            rowsJson = runCatching { withContext(Dispatchers.IO) { session!!.datasetRows(it.dataset_id, 0, 30, IntArray(0)) } }.getOrDefault("")
                        }.onFailure { notice = "Sample belum dapat dibuka. Periksa dukungan mesin untuk format respons." }
                    }
                },
                enabled = session != null,
                modifier = Modifier.fillMaxWidth(),
            ) { Text(sample.title_id.ifBlank { sample.id }) }
        }
        data?.let { info ->
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(info.name, style = MaterialTheme.typography.titleLarge)
                    Text("${info.n_rows} baris · ${info.n_cols} kolom")
                    info.columns.take(8).forEach { column -> Text("${column.name} · ${column.dtype} · ${column.measure}") }
                    if (rowsJson.isNotBlank()) Text("Jendela data (30 baris) diterima dari engine.", color = MaterialTheme.colorScheme.primary)
                }
            }
        }
        if (notice.isNotBlank()) Text(notice)
    }
}

@Composable
private fun AnalyzeWorkspace(gateway: EngineGateway, modifier: Modifier) {
    val scope = rememberCoroutineScope()
    var catalog by remember { mutableStateOf<MethodCatalog?>(null) }
    var samples by remember { mutableStateOf<List<SampleDataset>>(emptyList()) }
    var dataset by remember { mutableStateOf<DatasetInfo?>(null) }
    var selectedMethod by remember { mutableStateOf<MethodSpec?>(null) }
    var profile by remember { mutableStateOf("neutral") }
    var running by remember { mutableStateOf(false) }
    var progress by remember { mutableIntStateOf(0) }
    var notice by remember { mutableStateOf("") }
    var resultJson by remember { mutableStateOf("") }
    var validation by remember { mutableStateOf<ValidationResult?>(null) }
    var session by remember(gateway) { mutableStateOf<EngineSession?>(null) }
    DisposableEffect(session, scope) {
        onDispose { session?.let { current -> scope.launch(Dispatchers.IO) { runCatching { current.close() } } } }
    }

    androidx.compose.runtime.LaunchedEffect(gateway) {
        val loaded = withContext(Dispatchers.IO) {
            val created = runCatching { gateway.newSession() }.getOrNull()
            val methods = runCatching { EngineJson.decode<MethodCatalog>(gateway.listMethods()) }.getOrNull()
            val availableSamples = runCatching { EngineJson.decode<List<SampleDataset>>(gateway.listSampleDatasets()) }.getOrDefault(emptyList())
            Triple(created, methods, availableSamples)
        }
        session = loaded.first
        catalog = loaded.second
        samples = loaded.third
    }

    Column(modifier, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("STATFORGE / ANALYZE & CONSOLE", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
        Text("Pilih metode. Jalankan saat dataset tersedia.", style = MaterialTheme.typography.headlineMedium)
        if (dataset == null) {
            Text("Langkah 1 · muat dataset sample", style = MaterialTheme.typography.titleLarge)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                samples.take(2).forEach { sample ->
                    OutlinedButton(
                        onClick = {
                            scope.launch {
                                val loaded = withContext(Dispatchers.IO) { runCatching { EngineJson.decode<DatasetInfo>(session!!.loadSampleDataset(sample.id)) } }
                                loaded.onSuccess { dataset = it; notice = "Dataset siap: ${it.name}" }
                                    .onFailure { notice = "Dataset sample tidak dapat dimuat dari mesin." }
                            }
                        }, enabled = session != null,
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
        Text("Langkah 2 · pilih prosedur dari katalog", style = MaterialTheme.typography.titleLarge)
        val methods = catalog?.methods.orEmpty()
        if (methods.isEmpty()) Text("Katalog metode belum tersedia dari mesin.")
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
                        TextButton(onClick = { selectedMethod = method }, enabled = active) { Text(if (selectedMethod?.id == method.id) "Dipilih" else "Pilih") }
                    }
                }
            }
        }
        selectedMethod?.let { method ->
            Text("Dipilih: ${method.title_id.ifBlank { method.id }} · ${dataset?.columns?.size ?: 0} variabel dataset")
            Button(
                enabled = !running && dataset != null,
                onClick = {
                    scope.launch {
                        running = true; progress = 0; resultJson = ""; notice = ""
                        try {
                            val ds = dataset!!
                            val roles = method.slots.associate { slot ->
                                slot.key to ds.columns.take(maxOf(slot.min, if (slot.required) 1 else 0)).map { it.name }
                            }
                            val request = RequestBuilder.build(method.id, ds.dataset_id, profile, roles, seed = 2026L)
                            val checked = withContext(Dispatchers.IO) { EngineJson.decode<ValidationResult>(session!!.validateRequest(request)) }
                            validation = checked
                            if (!checked.ok) {
                                notice = checked.issues.firstOrNull { it.severity == "error" }?.message_id ?: "Periksa pemetaan variabel sebelum menjalankan metode."
                            } else {
                                val job = withContext(Dispatchers.IO) { session!!.runMethod(request) }
                                try {
                                    var poll: JobPoll
                                    do {
                                        poll = withContext(Dispatchers.IO) { EngineJson.decode<JobPoll>(job.poll()) }
                                        progress = poll.progress.coerceIn(0, 100)
                                        if (poll.state == "running" || poll.state == "queued") delay(100)
                                    } while (poll.state == "running" || poll.state == "queued")
                                    if (poll.state == "succeeded") {
                                        resultJson = poll.result?.toString().orEmpty()
                                        notice = "Analisis selesai. Hasil berasal dari mesin statistik."
                                    } else if (poll.state == "failed") {
                                        val err = poll.error?.toString().orEmpty()
                                        notice = EngineErrorMapper.map(err, "id-ID").message
                                    } else notice = "Analisis dibatalkan."
                                } finally { withContext(Dispatchers.IO) { job.close() } }
                            }
                        } catch (failure: Exception) {
                            notice = EngineErrorMapper.map((failure as? id.statforge.engine.api.EngineException)?.errorJson ?: "{}", "id-ID").message
                        } finally { running = false }
                    }
                },
            ) { Text(if (running) "Menghitung… $progress%" else "Jalankan analisis") }
        }
        validation?.issues?.forEach { issue ->
            Text("${issue.severity.uppercase()}: ${issue.message_id}", color = MaterialTheme.colorScheme.tertiary)
        }
        if (running) CircularProgressIndicator(progress = { progress / 100f })
        if (notice.isNotBlank()) Text(notice)
        if (resultJson.isNotBlank()) Card(Modifier.fillMaxWidth()) { Text(resultJson, Modifier.padding(14.dp), style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"), maxLines = 12) }
    }
}
