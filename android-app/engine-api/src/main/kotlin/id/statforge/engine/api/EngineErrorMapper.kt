package id.statforge.engine.api

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject

@Serializable
data class EngineErrorPayload(
    val code: String = "E_INTERNAL",
    val message_id: String = "",
    val message_en: String = "",
    val suggested_actions: List<SuggestedAction> = emptyList(),
    val details: JsonObject = JsonObject(emptyMap()),
    val technical: String? = null,
)

data class HumanError(val message: String, val actions: List<SuggestedAction> = emptyList())

/** Converts bridge errors into safe, human-readable text; technical diagnostics are never surfaced here. */
object EngineErrorMapper {
    fun map(errorJson: String, languageTag: String): HumanError {
        val payload = runCatching { EngineJson.decode<EngineErrorPayload>(errorJson) }.getOrNull()
            ?: return HumanError(if (languageTag.startsWith("en"))
                "The analysis could not be completed. Please check your inputs and try again."
            else "Analisis belum dapat diselesaikan. Periksa masukan Anda, lalu coba lagi.")
        val isEnglish = languageTag.startsWith("en")
        val message = if (isEnglish) payload.message_en else payload.message_id
        val fallback = if (isEnglish) "The analysis could not be completed." else "Analisis belum dapat diselesaikan."
        return HumanError(message.ifBlank { fallback }, payload.suggested_actions)
    }
}
