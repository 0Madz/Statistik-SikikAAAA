package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import id.statforge.designsystem.StatForgeTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val gateway = id.statforge.engine.api.EngineGatewayLoader.load()
        setContent {
            StatForgeTheme {
                StatForgeApp(gateway = gateway)
            }
        }
    }
}
