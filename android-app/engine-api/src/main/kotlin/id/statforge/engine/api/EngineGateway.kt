package id.statforge.engine.api

interface EngineGateway {
    fun engineInfo(): String
    fun listMethods(): String
    fun listSampleDatasets(): String
    fun newSession(): EngineSession
}

interface EngineSession : AutoCloseable {
    fun datasetOpen(path: String, format: String, optionsJson: String): String
    fun loadSampleDataset(sampleId: String): String
    fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String
    fun datasetColumnProfile(datasetId: String, col: Int): String
    fun datasetApply(datasetId: String, opJson: String): String
    fun datasetUndo(datasetId: String): String
    fun datasetRedo(datasetId: String): String
    fun datasetSave(datasetId: String, path: String, format: String): String
    fun validateRequest(requestJson: String): String
    fun runMethod(requestJson: String): EngineJob
    fun runScript(language: String, source: String, datasetId: String?): EngineJob
    fun modelImport(path: String, format: String): String
    fun projectSave(path: String, projectJson: String): String
    fun projectOpen(path: String): String
    fun exportTable(tableJson: String, format: String): String
}

interface EngineJob : AutoCloseable {
    fun poll(): String
    fun cancel()
}

class EngineException(val errorJson: String) : Exception(errorJson)

/** Loads PLATFORM's implementation without coupling this module to engine-bridge. */
object EngineGatewayLoader {
    private const val IMPLEMENTATION = "id.statforge.bridge.NativeEngineGateway"

    fun load(): EngineGateway? = try {
        val implementation = Class.forName(IMPLEMENTATION)
        implementation.getDeclaredConstructor().newInstance() as? EngineGateway
    } catch (_: ClassNotFoundException) {
        null
    } catch (_: NoSuchMethodException) {
        null
    } catch (_: ReflectiveOperationException) {
        null
    } catch (_: LinkageError) {
        null
    }
}
}
