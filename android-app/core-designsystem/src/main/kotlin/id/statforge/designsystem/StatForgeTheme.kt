package id.statforge.designsystem

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.ui.platform.LocalContext
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

private val AcademicLight = lightColorScheme(
    primary = Color(0xFF244B72), onPrimary = Color.White,
    secondary = Color(0xFF356B68), onSecondary = Color.White,
    tertiary = Color(0xFF785A32), onTertiary = Color.White,
    background = Color(0xFFF8F9FC), surface = Color(0xFFF8F9FC),
    surfaceContainer = Color(0xFFEFF2F7), surfaceContainerHigh = Color(0xFFE6EAF1),
)

private val AcademicDark = darkColorScheme(
    primary = Color(0xFFA9C7EA), onPrimary = Color(0xFF103451),
    secondary = Color(0xFFA4D0C9), onSecondary = Color(0xFF153B37),
    tertiary = Color(0xFFE4C18F), onTertiary = Color(0xFF402D12),
    background = Color(0xFF111318), surface = Color(0xFF111318),
    surfaceContainer = Color(0xFF1C2027), surfaceContainerHigh = Color(0xFF262B33),
)

private val StatForgeType = Typography(
    headlineMedium = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.4).sp),
    titleLarge = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.SemiBold),
    bodyLarge = TextStyle(fontFamily = FontFamily.SansSerif, fontSize = 16.sp),
    bodyMedium = TextStyle(fontFamily = FontFamily.SansSerif, fontSize = 14.sp),
    labelLarge = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.Medium),
)

@Composable
fun StatForgeTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    pureBlack: Boolean = false,
    dynamicColor: Boolean = true,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val systemColors = if (dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    } else if (darkTheme) AcademicDark else AcademicLight
    val colors = when {
        darkTheme && pureBlack -> systemColors.copy(background = Color.Black, surface = Color.Black, surfaceContainer = Color(0xFF101216))
        else -> systemColors
    }
    MaterialTheme(colorScheme = colors, typography = StatForgeType, shapes = Shapes(), content = content)
}

/** Apply this style to all numeric cells/axes so changing values do not jitter. */
val TabularFigures = TextStyle(fontFeatureSettings = "tnum")
