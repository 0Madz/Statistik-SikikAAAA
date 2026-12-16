package id.statforge.engine.api

import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

/** Builds only the frozen v1 envelope; each caller supplies schema-shaped args. */
object DatasetOperationRequest {
    val supportedOperations = setOf(
        "set_measure", "rename", "compute", "recode", "filter", "set_value_labels",
        "set_user_missing", "edit_cell", "sort", "drop_column", "make_dummies", "split", "weight",
    )

    fun encode(operation: String, expectedRevision: Long, args: JsonObject): String {
        require(operation in supportedOperations) { "Unknown DatasetOperation v1 operation" }
        require(expectedRevision >= 0) { "expected_revision must be non-negative" }
        return EngineJson.codec.encodeToString(
            buildJsonObject {
                put("contract", "1.0")
                put("op", operation)
                put("expected_revision", expectedRevision)
                putJsonObject("args") { args.forEach { (key, value) -> put(key, value) } }
            },
        )
    }
}

@Serializable
data class DatasetOperationResult(
    val contract: String = "",
    val op: String = "",
    val changed: Boolean = false,
    val revision_before: Long = 0,
    val revision_after: Long = 0,
    val affected_rows: Long? = null,
    val affected_columns: List<String> = emptyList(),
    val dataset_info: DatasetInfo,
    val warnings: List<DatasetOperationWarning> = emptyList(),
)

@Serializable
data class DatasetOperationWarning(
    val code: String,
    val message_id: String = "",
    val message_en: String = "",
)
