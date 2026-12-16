package id.statforge.datastudio

import java.util.Locale

/** Explicit whitelist for bridge formats; extension strings map 1:1 to Charter A.7.1. */
object DatasetFileFormats {
    private val supported = setOf("csv", "tsv", "parquet", "sav", "zsav", "dta", "sforge")

    fun fromDisplayName(displayName: String): String? {
        val extension = displayName.substringAfterLast('.', "").lowercase(Locale.ROOT)
        return extension.takeIf(supported::contains)
    }
}
