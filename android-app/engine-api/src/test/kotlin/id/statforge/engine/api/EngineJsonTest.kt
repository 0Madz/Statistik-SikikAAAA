package id.statforge.engine.api

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class EngineJsonTest {
    @Test fun ignoresUnknownFieldsAndKeepsMethodDefaults() {
        val catalog = EngineJson.decode<MethodCatalog>("""{"contract":"1.0","extra":true,"methods":[{"id":"general.ttest.paired","status":"implemented","new_field":42}]}""")
        assertEquals("general.ttest.paired", catalog.methods.single().id)
        assertEquals("implemented", catalog.methods.single().status)
        assertFalse(catalog.methods.single().supports_canvas)
    }

    @Test fun mapsErrorsWithoutExposingTechnicalDetails() {
        val mapped = EngineErrorMapper.map("""{"code":"E_NO_CONVERGENCE","message_id":"Model belum konvergen","message_en":"Model did not converge","technical":"secret stack trace"}""", "id-ID")
        assertEquals("Model belum konvergen", mapped.message)
        assertFalse(mapped.message.contains("secret"))
    }
}
