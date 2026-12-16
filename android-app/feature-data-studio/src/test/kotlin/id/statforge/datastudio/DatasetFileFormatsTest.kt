package id.statforge.datastudio

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class DatasetFileFormatsTest {
    @Test fun acceptsOnlyBridgeDatasetFormatsCaseInsensitively() {
        listOf("survey.CSV" to "csv", "panel.tsv" to "tsv", "model.sforge" to "sforge", "data.zsav" to "zsav")
            .forEach { (name, format) -> assertEquals(format, DatasetFileFormats.fromDisplayName(name)) }
        assertNull(DatasetFileFormats.fromDisplayName("data.xlsx"))
        assertNull(DatasetFileFormats.fromDisplayName("missing-extension"))
    }
}
