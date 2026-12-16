package id.statforge.datastudio

import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.DatasetOperationRequest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject

internal enum class DatasetOperationKind(val wireName: String, val label: String, val fields: List<Pair<String, String>>) {
    SET_MEASURE("set_measure", "Ubah Measure", listOf("column" to "Nama kolom", "measure" to "nominal / ordinal / scale")),
    RENAME("rename", "Ubah nama kolom", listOf("column" to "Nama kolom", "new_name" to "Nama baru")),
    COMPUTE("compute", "Compute", listOf("new_column" to "Kolom baru", "source_column" to "Kolom angka", "operator" to "add / sub / mul / div / pow", "value" to "Nilai angka")),
    RECODE("recode", "Recode", listOf("source_column" to "Kolom sumber", "target_column" to "Kolom target", "from" to "Nilai asal", "to" to "Nilai pengganti", "unmatched" to "keep / missing")),
    FILTER("filter", "Filter", listOf("column" to "Nama kolom", "operator" to "eq / ne / lt / le / gt / ge", "value" to "Nilai pembanding")),
    CLEAR_FILTER("filter", "Hapus filter aktif", emptyList()),
    SET_VALUE_LABELS("set_value_labels", "Label nilai", listOf("column" to "Nama kolom", "value" to "Kode nilai", "label" to "Label", "mode" to "replace / merge")),
    SET_USER_MISSING("set_user_missing", "User-missing", listOf("column" to "Nama kolom", "value" to "Nilai missing", "mode" to "replace / merge")),
    EDIT_CELL("edit_cell", "Edit sel", listOf("row_index" to "Indeks baris fisik (mulai 0)", "column" to "Nama kolom", "value" to "Nilai baru (null untuk kosong)")),
    SORT("sort", "Urutkan", listOf("column" to "Nama kolom", "direction" to "asc / desc")),
    DROP_COLUMN("drop_column", "Hapus kolom", listOf("column" to "Nama kolom")),
    MAKE_DUMMIES("make_dummies", "Buat dummy", listOf("column" to "Kolom kategori", "categories" to "Kategori, dipisahkan koma", "new_names" to "Nama dummy, dipisahkan koma", "drop_original" to "true / false")),
    SPLIT("split", "Split file", listOf("columns" to "Kolom, dipisahkan koma (kosong untuk hapus)")),
    WEIGHT("weight", "Weight", listOf("column" to "Kolom bobot (kosong untuk hapus)")),
}

/** Creates schema-shaped DatasetOperation v1 JSON; no user-provided code is evaluated. */
internal object DatasetOperationFactory {
    fun build(kind: DatasetOperationKind, revision: Long, input: Map<String, String>, dataset: DatasetInfo): String {
        val args = when (kind) {
            DatasetOperationKind.SET_MEASURE -> buildJsonObject {
                put("column", required(input, "column")); put("measure", enumValue(input, "measure", setOf("nominal", "ordinal", "scale")))
            }
            DatasetOperationKind.RENAME -> buildJsonObject {
                put("column", required(input, "column")); put("new_name", required(input, "new_name"))
            }
            DatasetOperationKind.COMPUTE -> {
                val column = required(input, "source_column")
                val operator = required(input, "operator").lowercase()
                require(operator in setOf("add", "sub", "mul", "div", "pow")) { "Operator compute tidak didukung" }
                val numeric = required(input, "value").toDoubleOrNull()?.takeIf { it.isFinite() }
                    ?: error("Nilai compute harus angka finite")
                buildJsonObject {
                    put("new_column", required(input, "new_column"))
                    putJsonObject("expression") {
                        put("op", "binary"); put("operator", operator)
                        putJsonObject("left") { put("op", "column"); put("column", column) }
                        putJsonObject("right") { put("op", "literal"); put("value", numeric) }
                    }
                }
            }
            DatasetOperationKind.RECODE -> {
                val source = required(input, "source_column")
                val target = required(input, "target_column")
                val sourceType = dataset.column(source).dtype
                val targetType = dataset.columns.firstOrNull { it.name == target }?.dtype ?: sourceType
                buildJsonObject {
                    put("source_column", source); put("target_column", target)
                    putJsonArray("mappings") {
                        add(buildJsonObject {
                            put("from", scalar(required(input, "from"), sourceType))
                            put("to", scalar(required(input, "to"), targetType))
                        })
                    }
                    put("unmatched", enumValue(input, "unmatched", setOf("keep", "missing")))
                }
            }
            DatasetOperationKind.FILTER -> {
                val name = required(input, "column")
                val op = enumValue(input, "operator", setOf("eq", "ne", "lt", "le", "gt", "ge"))
                buildJsonObject {
                    putJsonObject("expression") {
                        put("op", "binary"); put("operator", op)
                        putJsonObject("left") { put("op", "column"); put("column", name) }
                        putJsonObject("right") { put("op", "literal"); put("value", scalar(required(input, "value"), dataset.column(name).dtype)) }
                    }
                }
            }
            DatasetOperationKind.CLEAR_FILTER -> buildJsonObject { put("expression", JsonNull) }
            DatasetOperationKind.SET_VALUE_LABELS -> {
                val name = required(input, "column")
                buildJsonObject {
                    put("column", name)
                    putJsonArray("labels") { add(buildJsonObject {
                        put("value", scalar(required(input, "value"), dataset.column(name).dtype))
                        put("label", required(input, "label"))
                    }) }
                    put("mode", enumValue(input, "mode", setOf("replace", "merge")))
                }
            }
            DatasetOperationKind.SET_USER_MISSING -> {
                val name = required(input, "column")
                val dtype = dataset.column(name).dtype
                val values = csvValues(required(input, "value")).map { scalar(it, dtype) }
                require(values.isNotEmpty() && values.none { it == JsonNull }) { "Isi satu atau beberapa nilai non-null yang dipisahkan koma" }
                buildJsonObject {
                    put("column", name); putJsonArray("values") { values.forEach { add(it) } }
                    put("mode", enumValue(input, "mode", setOf("replace", "merge")))
                }
            }
            DatasetOperationKind.EDIT_CELL -> {
                val name = required(input, "column")
                val row = required(input, "row_index").toLongOrNull()?.takeIf { it >= 0 }
                    ?: error("Indeks baris harus integer nol atau lebih")
                buildJsonObject {
                    put("row_index", row); put("column", name)
                    put("value", scalar(required(input, "value"), dataset.column(name).dtype))
                }
            }
            DatasetOperationKind.SORT -> {
                val name = required(input, "column")
                buildJsonObject {
                    putJsonArray("keys") { add(buildJsonObject {
                        put("column", name); put("direction", enumValue(input, "direction", setOf("asc", "desc"))); put("nulls", "last")
                    }) }
                    put("stable", true)
                }
            }
            DatasetOperationKind.DROP_COLUMN -> buildJsonObject { put("column", required(input, "column")) }
            DatasetOperationKind.MAKE_DUMMIES -> {
                val source = required(input, "column")
                val categories = csvValues(required(input, "categories"))
                val names = csvValues(required(input, "new_names"))
                require(categories.isNotEmpty() && categories.size == names.size) { "Jumlah kategori dan nama dummy harus sama dan minimal satu" }
                buildJsonObject {
                    put("column", source)
                    putJsonArray("categories") { categories.forEach { add(scalar(it, dataset.column(source).dtype)) } }
                    putJsonArray("new_names") { names.forEach { add(JsonPrimitive(it)) } }
                    put("drop_original", required(input, "drop_original").toBooleanStrictOrNull() ?: error("drop_original harus true atau false"))
                }
            }
            DatasetOperationKind.SPLIT -> buildJsonObject {
                putJsonArray("columns") { csvValues(input["columns"].orEmpty()).forEach { add(JsonPrimitive(it)) } }
            }
            DatasetOperationKind.WEIGHT -> buildJsonObject {
                val name = input["column"].orEmpty().trim()
                if (name.isBlank()) put("column", JsonNull) else {
                    val column = dataset.column(name)
                    require(column.dtype == "f64" || column.dtype == "i64") { "Kolom weight harus numerik" }
                    put("column", name)
                }
            }
        }
        return id.statforge.engine.api.DatasetOperationRequest.encode(kind.wireName, revision, args)
    }

    private fun required(input: Map<String, String>, key: String): String = input[key]?.trim()?.takeIf(String::isNotEmpty)
        ?: error("Lengkapi kolom ${key.replace('_', ' ')}")

    private fun enumValue(input: Map<String, String>, key: String, allowed: Set<String>): String =
        required(input, key).lowercase().also { require(it in allowed) { "Nilai $key tidak valid" } }

    private fun csvValues(value: String): List<String> = value.split(',').map(String::trim).filter(String::isNotEmpty)

    private fun scalar(raw: String, dtype: String): JsonElement {
        if (raw.equals("null", ignoreCase = true)) return JsonNull
        return when (dtype) {
            "i64" -> JsonPrimitive(raw.toLongOrNull() ?: error("Nilai kolom harus bilangan bulat"))
            "f64" -> JsonPrimitive(raw.toDoubleOrNull()?.takeIf { it.isFinite() } ?: error("Nilai kolom harus angka finite"))
            "bool" -> JsonPrimitive(raw.toBooleanStrictOrNull() ?: error("Nilai kolom harus true atau false"))
            else -> JsonPrimitive(raw)
        }
    }

    private fun DatasetInfo.column(name: String) = columns.firstOrNull { it.name == name }
        ?: error("Kolom '$name' tidak ditemukan dalam dataset")
}
