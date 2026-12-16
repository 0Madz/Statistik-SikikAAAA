package id.statforge.common

import org.junit.Assert.assertEquals
import org.junit.Test

class StatNumberFormatTest {
    @Test fun formatsApaPValuesWithoutLeadingZero() {
        assertEquals(".032", StatNumberFormat.pValue(0.0321))
        assertEquals("—", StatNumberFormat.pValue(Double.NaN))
    }
}
