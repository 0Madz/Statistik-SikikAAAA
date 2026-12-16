package id.statforge.datastudio

import id.statforge.engine.api.DatasetInfo
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DataStudioStateTest {
    @Test fun pageNavigationStopsAtDatasetBounds() {
        val info = DatasetInfo(dataset_id = "ds", n_rows = 401)
        val first = DataStudioState(dataset = info)
        assertTrue(first.canLoadNext)
        assertFalse(first.canLoadPrevious)

        val last = first.copy(offset = 400)
        assertFalse(last.canLoadNext)
        assertTrue(last.canLoadPrevious)

        val empty = DataStudioState(dataset = info.copy(n_rows = 0))
        assertFalse(empty.canLoadNext)
        assertFalse(empty.canLoadPrevious)
    }
}
