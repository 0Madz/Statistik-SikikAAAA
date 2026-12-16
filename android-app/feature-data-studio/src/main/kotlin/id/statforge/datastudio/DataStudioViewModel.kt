package id.statforge.datastudio

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import id.statforge.engine.api.ColumnProfile
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.DatasetOperationResult
import id.statforge.engine.api.EngineErrorMapper
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJson
import id.statforge.engine.api.EngineSession
import id.statforge.engine.api.RowsWindow
import java.io.File
import id.statforge.engine.api.SampleDataset
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** MVI state for the paged Data Studio workspace. Engine calls are always off the main thread. */
data class DataStudioState(
    val samples: List<SampleDataset> = emptyList(),
    val dataset: DatasetInfo? = null,
    val rows: RowsWindow? = null,
    val selectedColumn: Int? = null,
    val selectedProfile: ColumnProfile? = null,
    val offset: Long = 0,
    val pageSize: Int = 200,
    val busy: Boolean = false,
    val engineReady: Boolean = false,
    val notice: String? = null,
) {
    val canLoadNext: Boolean get() = dataset != null && offset + pageSize < dataset.n_rows
    val canLoadPrevious: Boolean get() = dataset != null && offset > 0
}

class DataStudioViewModel(
    private val gateway: EngineGateway,
    /** Borrowed from the app-level owner so every workspace sees the same open datasets. */
    private val session: EngineSession,
) : ViewModel() {
    private val _state = MutableStateFlow(DataStudioState())
    val state: StateFlow<DataStudioState> = _state.asStateFlow()

    init {
        _state.value = _state.value.copy(engineReady = true)
        viewModelScope.launch {
            runCatching {
                withContext(Dispatchers.IO) {
                    EngineJson.decode<List<SampleDataset>>(gateway.listSampleDatasets())
                }
            }.onSuccess { samples ->
                _state.value = _state.value.copy(samples = samples)
            }.onFailure { showFailure(it) }
        }
    }

    fun openSample(sampleId: String) = execute {
        val info = EngineJson.decode<DatasetInfo>(sessionOrThrow().loadSampleDataset(sampleId))
        _state.value = _state.value.copy(dataset = info, rows = null, offset = 0, selectedColumn = null, selectedProfile = null)
        refreshRows(0)
        _state.value = _state.value.copy(notice = "Dataset berhasil dimuat: ${info.name}")
    }

    /** Opens a cache-copied file using a format explicitly inferred by the SAF route. */
    fun openFile(path: String, format: String, displayName: String) = execute {
        val info = try {
            EngineJson.decode<DatasetInfo>(sessionOrThrow().datasetOpen(path, format, "{}"))
        } finally {
            // SAF's temporary copy is only an input buffer; the engine owns its loaded dataset afterward.
            withContext(Dispatchers.IO) { File(path).delete() }
        }
        _state.value = _state.value.copy(dataset = info, rows = null, offset = 0, selectedColumn = null, selectedProfile = null)
        refreshRows(0)
        _state.value = _state.value.copy(notice = "Dataset berhasil dibuka: ${displayName.ifBlank { info.name }}")
    }

    fun loadNext() {
        val current = _state.value
        if (current.canLoadNext && !current.busy) loadWindow(current.offset + current.pageSize)
    }

    fun loadPrevious() {
        val current = _state.value
        if (current.canLoadPrevious && !current.busy) loadWindow((current.offset - current.pageSize).coerceAtLeast(0))
    }

    fun loadWindow(offset: Long) = execute {
        refreshRows(offset.coerceAtLeast(0))
    }

    fun inspectColumn(index: Int) = execute {
        val ds = _state.value.dataset ?: return@execute
        val profile = EngineJson.decode<ColumnProfile>(sessionOrThrow().datasetColumnProfile(ds.dataset_id, index))
        _state.value = _state.value.copy(selectedColumn = index, selectedProfile = profile)
    }

    fun dismissInspector() {
        _state.value = _state.value.copy(selectedColumn = null, selectedProfile = null)
    }

    fun undo() = applyHistory(redo = false)
    fun redo() = applyHistory(redo = true)

    fun applyOperation(requestJson: String) = execute {
        val before = _state.value.dataset ?: return@execute
        val result = EngineJson.decode<DatasetOperationResult>(session.datasetApply(before.dataset_id, requestJson))
        require(result.contract == "1.0") { "Unsupported dataset operation response contract" }
        require(result.revision_before == before.revision) { "Dataset operation revision mismatch" }
        require(result.dataset_info.revision == result.revision_after) { "Dataset operation response is internally inconsistent" }
        require(if (result.changed) result.revision_after == result.revision_before + 1 else result.revision_after == result.revision_before) {
            "Dataset operation violated revision semantics"
        }
        val safeOffset = _state.value.offset.coerceAtMost((result.dataset_info.n_rows - 1).coerceAtLeast(0))
        _state.value = _state.value.copy(dataset = result.dataset_info)
        refreshRows(safeOffset)
        val warning = result.warnings.firstOrNull()?.message_id
        _state.value = _state.value.copy(
            notice = when {
                warning != null -> warning
                result.changed -> "Perubahan tersimpan. Revisi data ${result.revision_after}."
                else -> "Tidak ada perubahan pada data."
            },
        )
    }

    /** Writes through the engine to a cache path; the SAF route streams it to user storage. */
    suspend fun saveDataset(path: String, format: String): Boolean {
        if (_state.value.busy || !_state.value.engineReady) return false
        val ds = _state.value.dataset ?: return false
        _state.value = _state.value.copy(busy = true, notice = null)
        val saved = runCatching {
            withContext(Dispatchers.IO) { sessionOrThrow().datasetSave(ds.dataset_id, path, format) }
        }
        _state.value = _state.value.copy(busy = false)
        saved.onSuccess { _state.value = _state.value.copy(notice = "Salinan dataset berhasil disiapkan.") }
            .onFailure { showFailure(it) }
        return saved.isSuccess
    }

    fun reportNotice(message: String) {
        _state.value = _state.value.copy(notice = message)
    }

    private fun applyHistory(redo: Boolean) = execute {
        val ds = _state.value.dataset ?: return@execute
        val response = if (redo) sessionOrThrow().datasetRedo(ds.dataset_id) else sessionOrThrow().datasetUndo(ds.dataset_id)
        val updated = EngineJson.decode<DatasetInfo>(response)
        _state.value = _state.value.copy(dataset = updated)
        refreshRows(_state.value.offset)
        _state.value = _state.value.copy(notice = if (redo) "Perubahan diulang." else "Perubahan dibatalkan.")
    }

    private fun refreshRows(offset: Long) {
        val ds = _state.value.dataset ?: return
        val indices = ds.columns.map { it.index }.toIntArray()
        val result = sessionOrThrow().datasetRows(ds.dataset_id, offset, _state.value.pageSize, indices)
        val window = EngineJson.decode<RowsWindow>(result)
        _state.value = _state.value.copy(rows = window, offset = window.offset)
    }

    private fun execute(action: suspend () -> Unit) {
        if (_state.value.busy || !_state.value.engineReady) return
        viewModelScope.launch {
            _state.value = _state.value.copy(busy = true, notice = null)
            runCatching { withContext(Dispatchers.IO) { action() } }
                .onFailure { showFailure(it) }
            _state.value = _state.value.copy(busy = false)
        }
    }

    private fun sessionOrThrow(): EngineSession = session
        ?: throw IllegalStateException("Engine session is not available")

    private fun showFailure(failure: Throwable) {
        val errorJson = (failure as? id.statforge.engine.api.EngineException)?.errorJson.orEmpty()
        val message = if (errorJson.isNotBlank()) {
            EngineErrorMapper.map(errorJson, "id-ID").message
        } else {
            "Permintaan belum dapat diselesaikan. Periksa berkas atau koneksi ke mesin, lalu coba lagi."
        }
        _state.value = _state.value.copy(notice = message)
    }

    // The app-level session owner closes the borrowed EngineSession once all workspaces leave.
}
