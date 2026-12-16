package id.statforge.engine.api

import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json

/** Forward-compatible contract parser: unknown keys are ignored, absent optional fields retain defaults. */
object EngineJson {
    val codec: Json = Json {
        ignoreUnknownKeys = true
        isLenient = false
        explicitNulls = false
    }

    inline fun <reified T> decode(text: String): T = codec.decodeFromString(text)
}

@Serializable
data class EngineInfo(
    val engine_version: String = "",
    val contract_version: String = "",
    val git_sha: String = "",
    val methods_implemented: List<String> = emptyList(),
    val methods_planned: List<String> = emptyList(),
)

@Serializable
data class MethodCatalog(val contract: String = "", val methods: List<MethodSpec> = emptyList())

@Serializable
data class MethodSpec(
    val id: String,
    val tier: String = "general",
    val family: String = "",
    val title_id: String = "",
    val title_en: String = "",
    val description_id: String = "",
    val description_en: String = "",
    val status: String = "planned",
    val profiles_supported: List<String> = emptyList(),
    val slots: List<MethodSlot> = emptyList(),
    val options: List<MethodOption> = emptyList(),
    val references: List<MethodReference> = emptyList(),
    val supports_canvas: Boolean = false,
)

@Serializable
data class MethodSlot(
    val key: String,
    val label_id: String = "",
    val label_en: String = "",
    val accepts: SlotAccepts = SlotAccepts(),
    val min: Int = 0,
    val max: Int = Int.MAX_VALUE,
    val required: Boolean = false,
)

@Serializable
data class SlotAccepts(val measures: List<String> = emptyList(), val dtypes: List<String> = emptyList())

@Serializable
data class MethodOption(
    val key: String,
    val type: String = "string",
    val default: kotlinx.serialization.json.JsonElement? = null,
    val default_by_profile: Map<String, kotlinx.serialization.json.JsonElement> = emptyMap(),
    val advanced: Boolean = false,
    val choices: List<kotlinx.serialization.json.JsonElement> = emptyList(),
    val min: Double? = null,
    val max: Double? = null,
    val label_id: String = "",
    val label_en: String = "",
)

@Serializable
data class MethodReference(
    val id: String = "",
    val citation_text: String = "",
    val doi: String? = null,
    val url: String? = null,
    val why_id: String = "",
    val why_en: String = "",
    val verified: Boolean = false,
)

@Serializable
data class SampleDataset(
    val id: String,
    val title_id: String = "",
    val title_en: String = "",
    val description_id: String = "",
    val description_en: String = "",
    val suitable_for: List<String> = emptyList(),
)

@Serializable
data class DatasetInfo(
    val dataset_id: String,
    val name: String = "",
    val n_rows: Long = 0,
    val n_cols: Int = 0,
    val revision: Long = 0,
    val can_undo: Boolean = false,
    val can_redo: Boolean = false,
    val filter_active: Boolean = false,
    val weight_col: Int? = null,
    val split_cols: List<Int> = emptyList(),
    val columns: List<DatasetColumn> = emptyList(),
)

@Serializable
data class DatasetColumn(
    val index: Int,
    val name: String,
    val label: String? = null,
    val dtype: String = "str",
    val measure: String = "nominal",
    val value_labels: Map<String, String> = emptyMap(),
    val user_missing: List<kotlinx.serialization.json.JsonElement> = emptyList(),
    val n_missing: Long = 0,
)

@Serializable
data class RowsWindow(
    val dataset_id: String,
    val revision: Long = 0,
    val offset: Long = 0,
    val row_count: Int = 0,
    val columns: List<RowColumn> = emptyList(),
)

@Serializable
data class RowColumn(
    val index: Int,
    val name: String = "",
    val values: List<kotlinx.serialization.json.JsonElement?> = emptyList(),
    val user_missing_flags: List<Boolean> = emptyList(),
)

@Serializable
data class ColumnProfile(
    val missing_count: Long = 0,
    val n_unique: Long = 0,
    val stats: Map<String, Double?> = emptyMap(),
    val sparkline_bins: List<Double> = emptyList(),
)

@Serializable
data class ValidationResult(val ok: Boolean, val issues: List<ValidationIssue> = emptyList())

@Serializable
data class ValidationIssue(
    val severity: String,
    val slot: String = "",
    val column: String = "",
    val code: String = "",
    val message_id: String = "",
    val message_en: String = "",
    val fix: SuggestedAction? = null,
)

@Serializable
data class SuggestedAction(
    val action_id: String,
    val label_id: String = "",
    val label_en: String = "",
    val payload: kotlinx.serialization.json.JsonElement? = null,
)

@Serializable
data class JobPoll(
    val state: String,
    val progress: Int = 0,
    val stage: String = "",
    val result: kotlinx.serialization.json.JsonObject? = null,
    val error: kotlinx.serialization.json.JsonObject? = null,
)
