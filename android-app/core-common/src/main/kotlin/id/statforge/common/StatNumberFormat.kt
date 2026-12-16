package id.statforge.common

import java.text.DecimalFormat
import java.text.DecimalFormatSymbols
import java.util.Locale

/** APA-style number formatter; tabular figures are applied by StatForgeTypography. */
object StatNumberFormat {
    fun pValue(value: Double, decimals: Int = 3): String {
        if (!value.isFinite()) return "—"
        val rounded = ("%1.${decimals}f".format(Locale.US, value.coerceIn(0.0, 1.0))).removePrefix("0")
        return rounded
    }

    fun number(value: Double, decimals: Int = 2): String {
        if (!value.isFinite()) return "—"
        val pattern = if (decimals <= 0) "0" else "0." + "0".repeat(decimals)
        return DecimalFormat(pattern, DecimalFormatSymbols(Locale.US)).format(value)
    }
}
