package id.statforge.engine.api

import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

/** Contract-v1 request constructor used by UI and unit tests. */
object RequestBuilder {
    fun build(
        methodId: String,
        datasetId: String,
        profile: String,
        roles: Map<String, List<String>>,
        options: JsonObject = JsonObject(emptyMap()),
        seed: Long,
    ): String = EngineJson.codec.encodeToString(
        buildJsonObject {
            put("contract", "1.0")
            put("method_id", methodId)
            put("dataset_id", datasetId)
            put("profile", profile)
            putJsonObject("roles") {
                roles.forEach { (slot, columns) ->
                    put(slot, kotlinx.serialization.json.JsonArray(columns.map { kotlinx.serialization.json.JsonPrimitive(it) }))
                }
            }
            put("options", options)
            put("seed", seed)
        },
    )
}
