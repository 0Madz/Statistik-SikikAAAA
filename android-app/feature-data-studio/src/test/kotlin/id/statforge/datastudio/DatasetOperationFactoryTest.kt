package id.statforge.datastudio

import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.EngineJson
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test

class DatasetOperationFactoryTest {
    private val dataset = DatasetInfo(
        dataset_id = "ds-1",
        revision = 7,
        columns = listOf(
            id.statforge.engine.api.DatasetColumn(index = 0, name = "score", dtype = "f64", measure = "scale"),
            id.statforge.engine.api.DatasetColumn(index = 1, name = "group", dtype = "str", measure = "nominal"),
        ),
    )

    @Test fun emitsRevisionGuardedSetMeasureRequest() {
        val request = EngineJson.codec.parseToJsonElement(
            DatasetOperationFactory.build(DatasetOperationKind.SET_MEASURE, 7, mapOf("column" to "score", "measure" to "scale"), dataset),
        ).jsonObject
        assertEquals("1.0", request.getValue("contract").jsonPrimitive.content)
        assertEquals("set_measure", request.getValue("op").jsonPrimitive.content)
        assertEquals("7", request.getValue("expected_revision").jsonPrimitive.content)
    }

    @Test fun computeBuildsAstInsteadOfEvaluatingUserCode() {
        val request = EngineJson.codec.parseToJsonElement(
            DatasetOperationFactory.build(
                DatasetOperationKind.COMPUTE, 7,
                mapOf("new_column" to "score2", "source_column" to "score", "operator" to "mul", "value" to "2"),
                dataset,
            ),
        ).jsonObject
        val expression = request.getValue("args").jsonObject.getValue("expression").jsonObject
        assertEquals("binary", expression.getValue("op").jsonPrimitive.content)
        assertEquals("mul", expression.getValue("operator").jsonPrimitive.content)
    }

    @Test fun clearFilterUsesNullAstAndHistoryGuardRevision() {
        val request = EngineJson.codec.parseToJsonElement(
            DatasetOperationFactory.build(DatasetOperationKind.CLEAR_FILTER, 7, emptyMap(), dataset),
        ).jsonObject
        assertEquals("filter", request.getValue("op").jsonPrimitive.content)
        assertEquals("null", request.getValue("args").jsonObject.getValue("expression").toString())
    }

    @Test fun userMissingUsesColumnTypedJsonValues() {
        val request = EngineJson.codec.parseToJsonElement(
            DatasetOperationFactory.build(DatasetOperationKind.SET_USER_MISSING, 7, mapOf("column" to "score", "value" to "-99, 999", "mode" to "merge"), dataset),
        ).jsonObject
        val values = request.getValue("args").jsonObject.getValue("values") as kotlinx.serialization.json.JsonArray
        assertEquals("-99.0", values[0].jsonPrimitive.content)
        assertEquals("999.0", values[1].jsonPrimitive.content)
    }

    @Test fun refusesUnequalDummyCategoryAndNameLists() {
        val failure = runCatching {
            DatasetOperationFactory.build(
                DatasetOperationKind.MAKE_DUMMIES, 7,
                mapOf("column" to "group", "categories" to "A,B", "new_names" to "group_a", "drop_original" to "false"),
                dataset,
            )
        }.exceptionOrNull()
        assertEquals(true, failure is IllegalArgumentException)
    }
}
