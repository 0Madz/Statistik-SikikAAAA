package id.statforge.engine.api

import kotlinx.serialization.json.parseToJsonElement
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test

class RequestBuilderTest {
    @Test fun encodesContractRequestWithNumericSeed() {
        val request = EngineJson.codec.parseToJsonElement(
            RequestBuilder.build("general.ttest.paired", "ds-1", "neutral", mapOf("pair" to listOf("before", "after")), seed = 42L),
        ).jsonObject
        assertEquals("1.0", request.getValue("contract").jsonPrimitive.content)
        assertEquals("general.ttest.paired", request.getValue("method_id").jsonPrimitive.content)
        assertEquals("42", request.getValue("seed").jsonPrimitive.content)
    }
}
