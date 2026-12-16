package id.statforge.engine.api

/** Small contract-shaped test double. This file intentionally lives under src/test only. */
class FakeEngineGateway : EngineGateway {
    override fun engineInfo() = """{"engine_version":"test","contract_version":"1.0","git_sha":"test","methods_implemented":["general.descriptives.summary"],"methods_planned":[]}"""
    override fun listMethods() = """{"contract":"1.0","methods":[{"id":"general.descriptives.summary","tier":"general","family":"descriptives","title_id":"Ringkasan","title_en":"Summary","status":"implemented","slots":[],"options":[]},{"id":"econ.ts.arima","status":"planned"}]}"""
    override fun listSampleDatasets() = """[{"id":"sample.survey_likert_pls","title_id":"Survei Likert","title_en":"Likert survey","suitable_for":["general.descriptives.summary"]}]"""
    override fun newSession(): EngineSession = FakeEngineSession()
}

private class FakeEngineSession : EngineSession {
    override fun datasetOpen(path: String, format: String, optionsJson: String) = error("Unused in this test")
    override fun loadSampleDataset(sampleId: String) = """{"dataset_id":"fake-1","name":"Dataset tes","n_rows":3,"n_cols":1,"columns":[{"index":0,"name":"score","dtype":"f64","measure":"scale"}]}"""
    override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray) = """{"dataset_id":"fake-1","offset":0,"row_count":3,"columns":[{"index":0,"name":"score","values":[1.0,2.0,3.0]}]}"""
    override fun datasetColumnProfile(datasetId: String, col: Int) = """{"missing_count":0,"n_unique":3,"sparkline_bins":[1.0,2.0,3.0]}"""
    override fun datasetApply(datasetId: String, opJson: String) = loadSampleDataset(sampleId = "")
    override fun datasetUndo(datasetId: String) = loadSampleDataset(sampleId = "")
    override fun datasetRedo(datasetId: String) = loadSampleDataset(sampleId = "")
    override fun datasetSave(datasetId: String, path: String, format: String) = "{}"
    override fun validateRequest(requestJson: String) = """{"ok":true,"issues":[]}"""
    override fun runMethod(requestJson: String): EngineJob = FakeEngineJob()
    override fun runScript(language: String, source: String, datasetId: String?) = FakeEngineJob()
    override fun modelImport(path: String, format: String) = "{}"
    override fun projectSave(path: String, projectJson: String) = "{}"
    override fun projectOpen(path: String) = "{}"
    override fun exportTable(tableJson: String, format: String) = "{}"
    override fun close() = Unit
}

private class FakeEngineJob : EngineJob {
    override fun poll() = """{"state":"succeeded","progress":100,"stage":"complete","result":{"contract":"1.0","method_id":"general.descriptives.summary","blocks":[]}}"""
    override fun cancel() = Unit
    override fun close() = Unit
}
