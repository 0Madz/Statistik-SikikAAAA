mod latex;

use crate::latex::escape_latex;
use stat_data::json::{parse_json, JsonValue};
use stat_data::{sample_catalog, sample_dataset, Column, ColumnData, DataError, Dataset};
use stat_engine::{EngineError, validate_request as engine_validate_request};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::CString;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_ROWS_PER_WINDOW: u32 = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeError {
    pub error_json: String,
}

impl BridgeError {
    fn new(code: &str, message_id: &str, message_en: &str, technical: &str) -> Self {
        error_json(code, message_id, message_en, technical, Vec::new())
    }

    fn from_engine(error: EngineError) -> Self {
        Self { error_json: error.to_json().to_json() }
    }

    fn to_value(&self) -> JsonValue {
        parse_json(&self.error_json).unwrap_or_else(|_| JsonValue::object())
    }
}

pub fn engine_info() -> String {
    let mut info = JsonValue::object();
    info.insert("engine_version", JsonValue::from(env!("CARGO_PKG_VERSION")));
    info.insert("contract_version", JsonValue::from("1.0"));
    info.insert("git_sha", JsonValue::from(option_env!("GIT_SHA").unwrap_or("unknown")));
    info.insert("methods_implemented", string_array(stat_engine::implemented_methods()));
    info.insert("methods_planned", string_array(stat_engine::planned_methods()));
    info.to_json()
}

pub fn list_methods() -> String {
    stat_engine::method_catalog().to_json()
}

pub fn list_sample_datasets() -> String {
    let datasets = sample_catalog()
        .iter()
        .map(|(id, title_id, title_en)| {
            let mut value = JsonValue::object();
            value.insert("id", JsonValue::from(*id));
            value.insert("title_id", JsonValue::from(*title_id));
            value.insert("title_en", JsonValue::from(*title_en));
            value.insert("description_id", JsonValue::from(sample_description_id(id)));
            value.insert("description_en", JsonValue::from(sample_description_en(id)));
            value.insert("suitable_for", string_array(sample_methods(id)));
            value
        })
        .collect::<Vec<_>>();
    JsonValue::Array(datasets).to_json()
}

pub fn new_session() -> Arc<Session> {
    Arc::new(Session::default())
}

#[derive(Default)]
struct SessionState {
    datasets: HashMap<String, Dataset>,
    next_dataset_id: u64,
}

#[derive(Default)]
pub struct Session {
    state: Mutex<SessionState>,
}

impl Session {
    pub fn dataset_open(&self, path: &str, format: &str, options_json: &str) -> Result<String, BridgeError> {
        protect(|| {
            let options = parse_json(options_json).map_err(|error| invalid_json_error(error.to_string()))?;
            if options.as_object().is_none() {
                return Err(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Opsi impor harus berupa objek JSON.",
                    "Import options must be a JSON object.",
                    "options_json is not an object",
                ));
            }
            let normalized_format = format.to_ascii_lowercase();
            let delimiter = match normalized_format.as_str() {
                "csv" => ',',
                "tsv" => '\t',
                _ => return Err(unsupported_format(format)),
            };
            let source = fs::read_to_string(path).map_err(|error| file_io_error("read", path, &error.to_string()))?;
            let mut state = self.lock_state()?;
            let dataset_id = next_dataset_id(&mut state);
            let name = Path::new(path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("dataset")
                .to_owned();
            let dataset = stat_data::parse_delimited(dataset_id.clone(), name, &source, delimiter)
                .map_err(data_error)?;
            let output = dataset_info(&dataset).to_json();
            state.datasets.insert(dataset_id, dataset);
            Ok(output)
        })
    }

    pub fn load_sample_dataset(&self, sample_id: &str) -> Result<String, BridgeError> {
        protect(|| {
            let mut state = self.lock_state()?;
            let dataset_id = next_dataset_id(&mut state);
            let dataset = sample_dataset(sample_id, dataset_id.clone()).map_err(data_error)?;
            let output = dataset_info(&dataset).to_json();
            state.datasets.insert(dataset_id, dataset);
            Ok(output)
        })
    }

    pub fn dataset_rows(
        &self,
        dataset_id: &str,
        offset: u64,
        limit: u32,
        columns: Vec<u32>,
    ) -> Result<String, BridgeError> {
        protect(|| {
            let state = self.lock_state()?;
            let dataset = state.datasets.get(dataset_id).ok_or_else(dataset_not_found)?;
            let selected = if columns.is_empty() {
                (0..dataset.columns().len()).collect::<Vec<_>>()
            } else {
                columns.iter().map(|index| *index as usize).collect::<Vec<_>>()
            };
            if selected.iter().any(|index| *index >= dataset.columns().len()) {
                return Err(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Indeks kolom berada di luar rentang.",
                    "A column index is out of range.",
                    "dataset_rows received an invalid column index",
                ));
            }
            let start = usize::try_from(offset).unwrap_or(usize::MAX).min(dataset.row_count());
            let effective_limit = limit.min(MAX_ROWS_PER_WINDOW) as usize;
            let end = start.saturating_add(effective_limit).min(dataset.row_count());
            let window_columns = selected
                .iter()
                .map(|index| {
                    let column = &dataset.columns()[*index];
                    let mut values = Vec::with_capacity(end - start);
                    let mut user_missing_flags = Vec::with_capacity(end - start);
                    for row in start..end {
                        values.push(cell_json(column, row));
                        user_missing_flags.push(JsonValue::Bool(false));
                    }
                    let mut value = JsonValue::object();
                    value.insert("index", JsonValue::from(*index));
                    value.insert("name", JsonValue::from(column.name.clone()));
                    value.insert("values", JsonValue::Array(values));
                    value.insert("user_missing_flags", JsonValue::Array(user_missing_flags));
                    value
                })
                .collect::<Vec<_>>();
            let mut result = JsonValue::object();
            result.insert("dataset_id", JsonValue::from(dataset.id()));
            result.insert("revision", JsonValue::from(dataset.revision()));
            result.insert("offset", JsonValue::from(start));
            result.insert("row_count", JsonValue::from(end - start));
            result.insert("columns", JsonValue::Array(window_columns));
            Ok(result.to_json())
        })
    }

    pub fn dataset_column_profile(&self, dataset_id: &str, column_index: u32) -> Result<String, BridgeError> {
        protect(|| {
            let state = self.lock_state()?;
            let dataset = state.datasets.get(dataset_id).ok_or_else(dataset_not_found)?;
            let index = column_index as usize;
            let column = dataset.column(index).ok_or_else(|| {
                BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Indeks kolom berada di luar rentang.",
                    "The column index is out of range.",
                    "dataset_column_profile received an invalid column index",
                )
            })?;
            let mut unique_numbers = BTreeSet::new();
            let mut unique_text = BTreeSet::new();
            let mut numeric_values = Vec::new();
            match &column.data {
                ColumnData::Numeric(values) => {
                    for value in values.iter().flatten() {
                        let normalized = if *value == 0.0 { 0.0 } else { *value };
                        unique_numbers.insert(normalized.to_bits());
                        numeric_values.push(Some(*value));
                    }
                }
                ColumnData::Text(values) => {
                    for value in values.iter().flatten() {
                        unique_text.insert(value.as_str());
                    }
                }
            }
            let n_unique = if column.numeric_values().is_some() {
                unique_numbers.len()
            } else {
                unique_text.len()
            };
            let mut sparkline_bins = vec![0_u64; 10];
            if !numeric_values.is_empty() {
                let minimum = numeric_values.iter().flatten().copied().fold(f64::INFINITY, f64::min);
                let maximum = numeric_values.iter().flatten().copied().fold(f64::NEG_INFINITY, f64::max);
                for value in numeric_values.iter().flatten() {
                    let bin = if maximum <= minimum {
                        0
                    } else {
                        (((*value - minimum) / (maximum - minimum) * 10.0).floor() as usize).min(9)
                    };
                    sparkline_bins[bin] += 1;
                }
            }
            let stats = if column.numeric_values().is_some() {
                let summary = stat_engine::stats::describe(&numeric_values);
                let mut value = JsonValue::object();
                value.insert("n", JsonValue::from(summary.n));
                value.insert("mean", optional_number(summary.mean));
                value.insert("sd", optional_number(summary.standard_deviation));
                value.insert("min", optional_number(summary.minimum));
                value.insert("max", optional_number(summary.maximum));
                value
            } else {
                JsonValue::object()
            };
            let mut result = JsonValue::object();
            result.insert("dataset_id", JsonValue::from(dataset.id()));
            result.insert("revision", JsonValue::from(dataset.revision()));
            result.insert("column", JsonValue::from(column_index));
            result.insert("missing_count", JsonValue::from(column.missing_count()));
            result.insert("n_unique", JsonValue::from(n_unique));
            result.insert("stats", stats);
            result.insert("sparkline_bins", JsonValue::Array(sparkline_bins.into_iter().map(JsonValue::from).collect()));
            Ok(result.to_json())
        })
    }

    pub fn dataset_apply(&self, dataset_id: &str, op_json: &str) -> Result<String, BridgeError> {
        protect(|| {
            let operation = parse_json(op_json).map_err(|error| invalid_json_error(error.to_string()))?;
            if operation.as_object().is_none() {
                return Err(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Operasi dataset harus berupa objek JSON.",
                    "A dataset operation must be a JSON object.",
                    "op_json is not an object",
                ));
            }
            let mut state = self.lock_state()?;
            let dataset = state.datasets.get_mut(dataset_id).ok_or_else(dataset_not_found)?;
            apply_dataset_operation(dataset, &operation)?;
            Ok(dataset_info(dataset).to_json())
        })
    }

    pub fn dataset_undo(&self, dataset_id: &str) -> Result<String, BridgeError> {
        protect(|| {
            let mut state = self.lock_state()?;
            let dataset = state.datasets.get_mut(dataset_id).ok_or_else(dataset_not_found)?;
            dataset.undo();
            Ok(dataset_info(dataset).to_json())
        })
    }

    pub fn dataset_redo(&self, dataset_id: &str) -> Result<String, BridgeError> {
        protect(|| {
            let mut state = self.lock_state()?;
            let dataset = state.datasets.get_mut(dataset_id).ok_or_else(dataset_not_found)?;
            dataset.redo();
            Ok(dataset_info(dataset).to_json())
        })
    }

    pub fn dataset_save(&self, dataset_id: &str, path: &str, format: &str) -> Result<String, BridgeError> {
        protect(|| {
            let state = self.lock_state()?;
            let dataset = state.datasets.get(dataset_id).ok_or_else(dataset_not_found)?;
            let normalized_format = format.to_ascii_lowercase();
            let delimiter = match normalized_format.as_str() {
                "csv" => ',',
                "tsv" => '\t',
                _ => return Err(unsupported_format(format)),
            };
            let content = dataset_to_delimited(dataset, delimiter);
            fs::write(path, content.as_bytes()).map_err(|error| file_io_error("write", path, &error.to_string()))?;
            let mut result = JsonValue::object();
            result.insert("path", JsonValue::from(path));
            result.insert("format", JsonValue::from(normalized_format));
            result.insert("bytes_written", JsonValue::from(content.len()));
            Ok(result.to_json())
        })
    }

    pub fn validate_request(&self, request_json: &str) -> Result<String, BridgeError> {
        protect(|| {
            let request = parse_json(request_json).map_err(|error| invalid_json_error(error.to_string()))?;
            let dataset_id = request
                .get("dataset_id")
                .and_then(JsonValue::as_str)
                .ok_or_else(|| BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Permintaan harus menyertakan dataset_id.",
                    "The request must include dataset_id.",
                    "dataset_id is missing or not a string",
                ))?;
            let state = self.lock_state()?;
            let dataset = state.datasets.get(dataset_id).ok_or_else(dataset_not_found)?;
            Ok(engine_validate_request(&request, dataset).to_json())
        })
    }

    pub fn run_method(&self, request_json: &str) -> Arc<Job> {
        protect(|| {
            let request = parse_json(request_json).map_err(|error| invalid_json_error(error.to_string()))?;
            Ok(self.create_method_job(request))
        })
        .unwrap_or_else(|error| Arc::new(Job::failed(error)))
    }

    pub fn run_script(&self, language: &str, source: &str, dataset_id: &str) -> Arc<Job> {
        protect(|| {
            let command = stat_lang::parse(language, source).map_err(script_error)?;
            if dataset_id.is_empty() {
                return Err(BridgeError::new(
                    "E_DATASET_NOT_FOUND",
                    "Pilih dataset sebelum menjalankan perintah skrip.",
                    "Select a dataset before running a script command.",
                    "run_script received an empty dataset id",
                ));
            }
            let mut request = JsonValue::object();
            request.insert("contract", JsonValue::from("1.0"));
            request.insert("method_id", JsonValue::from(command.method_id));
            request.insert("dataset_id", JsonValue::from(dataset_id));
            request.insert("profile", JsonValue::from("neutral"));
            let mut roles = JsonValue::object();
            for (key, names) in command.roles {
                roles.insert(key, JsonValue::Array(names.into_iter().map(JsonValue::from).collect()));
            }
            request.insert("roles", roles);
            let mut options = JsonValue::object();
            for (key, value) in command.options {
                options.insert(key, JsonValue::Bool(value));
            }
            request.insert("options", options);
            request.insert("seed", JsonValue::from(0_u64));
            Ok(self.create_method_job(request))
        })
        .unwrap_or_else(|error| Arc::new(Job::failed(error)))
    }

    pub fn model_import(&self, path: &str, format: &str) -> Result<String, BridgeError> {
        protect(|| {
            let normalized = format.to_ascii_lowercase();
            if !matches!(normalized.as_str(), "splsm" | "wf1") {
                return Err(unsupported_format(format));
            }
            let technical = format!("{} model parser is not implemented yet for {path}", normalized);
            Err(BridgeError::new(
                "E_METHOD_NOT_IMPLEMENTED",
                "Impor model akan tersedia setelah parser format model ditambahkan.",
                "Model import will be available when a model-format parser is added.",
                &technical,
            ))
        })
    }

    pub fn project_save(&self, path: &str, project_json: &str) -> Result<String, BridgeError> {
        protect(|| {
            let project = parse_json(project_json).map_err(|error| invalid_json_error(error.to_string()))?;
            if project.as_object().is_none() {
                return Err(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Dokumen proyek harus berupa objek JSON.",
                    "A project document must be a JSON object.",
                    "project_json is not an object",
                ));
            }
            let technical = format!("native .sforge ZIP/Parquet serializer is not implemented for {path}");
            Err(BridgeError::new(
                "E_METHOD_NOT_IMPLEMENTED",
                "Penyimpanan proyek .sforge belum tersedia; tidak ada file yang ditulis.",
                "Native .sforge project saving is not available; no file was written.",
                &technical,
            ))
        })
    }

    pub fn project_open(&self, path: &str) -> Result<String, BridgeError> {
        protect(|| {
            let technical = format!("native .sforge ZIP/Parquet reader is not implemented for {path}");
            Err(BridgeError::new(
                "E_METHOD_NOT_IMPLEMENTED",
                "Pembukaan proyek .sforge belum tersedia.",
                "Native .sforge project opening is not available yet.",
                &technical,
            ))
        })
    }

    pub fn export_table(&self, table_json: &str, format: &str) -> Result<String, BridgeError> {
        protect(|| {
            let parsed = parse_json(table_json).map_err(|error| invalid_json_error(error.to_string()))?;
            let table = find_table(&parsed).ok_or_else(|| BridgeError::new(
                "E_INVALID_REQUEST",
                "JSON tidak memuat blok tabel yang dapat diekspor.",
                "The JSON does not contain an exportable table block.",
                "table_json has no columns/rows table",
            ))?;
            let normalized_format = format.to_ascii_lowercase();
            let content = match normalized_format.as_str() {
                "csv" => export_csv(table)?,
                "html" => export_html(table)?,
                "latex_booktabs" => export_latex(table)?,
                _ => return Err(unsupported_format(format)),
            };
            let mut result = JsonValue::object();
            result.insert("format", JsonValue::from(normalized_format));
            result.insert("content", JsonValue::from(content));
            Ok(result.to_json())
        })
    }

    fn create_method_job(&self, request: JsonValue) -> Arc<Job> {
        let dataset_id = match request.get("dataset_id").and_then(JsonValue::as_str) {
            Some(dataset_id) => dataset_id.to_owned(),
            None => {
                return Arc::new(Job::failed(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Permintaan harus menyertakan dataset_id.",
                    "The request must include dataset_id.",
                    "dataset_id is missing or not a string",
                )))
            }
        };
        let dataset = match self.lock_state() {
            Ok(state) => match state.datasets.get(&dataset_id) {
                Some(dataset) => dataset.clone(),
                None => return Arc::new(Job::failed(dataset_not_found())),
            },
            Err(error) => return Arc::new(Job::failed(error)),
        };
        Job::spawn(move |cancelled| {
            if cancelled.load(Ordering::SeqCst) {
                return Err(BridgeError::new(
                    "E_CANCELLED",
                    "Analisis dibatalkan.",
                    "The analysis was cancelled.",
                    "cancellation requested before execution",
                ));
            }
            let result = stat_engine::run_method(&request, &dataset).map_err(BridgeError::from_engine)?;
            if cancelled.load(Ordering::SeqCst) {
                return Err(BridgeError::new(
                    "E_CANCELLED",
                    "Analisis dibatalkan.",
                    "The analysis was cancelled.",
                    "cancellation requested during execution",
                ));
            }
            Ok(result)
        })
    }

    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, SessionState>, BridgeError> {
        self.state.lock().map_err(|_| internal_error("session mutex is poisoned"))
    }
}

#[derive(Clone)]
struct JobSnapshot {
    state: &'static str,
    progress: u8,
    stage: String,
    result: Option<JsonValue>,
    error: Option<JsonValue>,
}

pub struct Job {
    snapshot: Arc<Mutex<JobSnapshot>>,
    cancelled: Arc<AtomicBool>,
}

impl Job {
    fn spawn<F>(work: F) -> Self
    where
        F: FnOnce(&AtomicBool) -> Result<JsonValue, BridgeError> + Send + 'static,
    {
        let snapshot = Arc::new(Mutex::new(JobSnapshot {
            state: "queued",
            progress: 0,
            stage: "queued".to_owned(),
            result: None,
            error: None,
        }));
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_snapshot = Arc::clone(&snapshot);
        let worker_cancelled = Arc::clone(&cancelled);
        let spawn_result = thread::Builder::new()
            .name("statforge-job".to_owned())
            .spawn(move || {
                update_job(&worker_snapshot, "running", 5, "running", None, None);
                let outcome = catch_unwind(AssertUnwindSafe(|| work(&worker_cancelled)));
                match outcome {
                    Ok(Ok(result)) if !worker_cancelled.load(Ordering::SeqCst) => {
                        update_job(&worker_snapshot, "succeeded", 100, "complete", Some(result), None);
                    }
                    Ok(Ok(_)) | Ok(Err(_)) if worker_cancelled.load(Ordering::SeqCst) => {
                        let error = BridgeError::new(
                            "E_CANCELLED",
                            "Analisis dibatalkan.",
                            "The analysis was cancelled.",
                            "cooperative cancellation observed by the job boundary",
                        );
                        update_job(&worker_snapshot, "cancelled", 100, "cancelled", None, Some(error.to_value()));
                    }
                    Ok(Err(error)) => {
                        let state = if error.to_value().get("code").and_then(JsonValue::as_str) == Some("E_CANCELLED") {
                            "cancelled"
                        } else {
                            "failed"
                        };
                        update_job(&worker_snapshot, state, 100, state, None, Some(error.to_value()));
                    }
                    Err(payload) => {
                        let error = panic_error(payload);
                        update_job(&worker_snapshot, "failed", 100, "failed", None, Some(error.to_value()));
                    }
                }
            });
        if let Err(error) = spawn_result {
            let bridge_error = internal_error(&format!("could not start analysis worker: {error}"));
            update_job(&snapshot, "failed", 100, "failed", None, Some(bridge_error.to_value()));
        }
        Self { snapshot, cancelled }
    }

    fn failed(error: BridgeError) -> Self {
        Self {
            snapshot: Arc::new(Mutex::new(JobSnapshot {
                state: "failed",
                progress: 100,
                stage: "failed".to_owned(),
                result: None,
                error: Some(error.to_value()),
            })),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn poll(&self) -> String {
        match self.snapshot.lock() {
            Ok(snapshot) => job_snapshot_json(&snapshot).to_json(),
            Err(_) => internal_error("job mutex is poisoned").error_json,
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}

fn update_job(
    snapshot: &Arc<Mutex<JobSnapshot>>,
    state: &'static str,
    progress: u8,
    stage: &str,
    result: Option<JsonValue>,
    error: Option<JsonValue>,
) {
    if let Ok(mut snapshot) = snapshot.lock() {
        snapshot.state = state;
        snapshot.progress = progress;
        snapshot.stage = stage.to_owned();
        snapshot.result = result;
        snapshot.error = error;
    }
}

fn job_snapshot_json(snapshot: &JobSnapshot) -> JsonValue {
    let mut value = JsonValue::object();
    value.insert("state", JsonValue::from(snapshot.state));
    value.insert("progress", JsonValue::from(snapshot.progress as usize));
    value.insert("stage", JsonValue::from(snapshot.stage.clone()));
    if let Some(result) = &snapshot.result {
        value.insert("result", result.clone());
    }
    if let Some(error) = &snapshot.error {
        value.insert("error", error.clone());
    }
    value
}

fn dataset_info(dataset: &Dataset) -> JsonValue {
    let columns = dataset
        .columns()
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let mut value = JsonValue::object();
            value.insert("index", JsonValue::from(index));
            value.insert("name", JsonValue::from(column.name.clone()));
            value.insert("label", column.label.clone().map_or(JsonValue::Null, JsonValue::from));
            value.insert("dtype", JsonValue::from(column.dtype()));
            value.insert("measure", JsonValue::from(column.measure.clone()));
            let value_labels = column
                .value_labels
                .iter()
                .map(|(key, label)| (key.clone(), JsonValue::from(label.clone())))
                .collect::<BTreeMap<_, _>>();
            value.insert("value_labels", JsonValue::Object(value_labels));
            value.insert(
                "user_missing",
                JsonValue::Array(column.user_missing.iter().cloned().map(JsonValue::from).collect()),
            );
            value.insert("n_missing", JsonValue::from(column.missing_count()));
            value
        })
        .collect::<Vec<_>>();
    let mut info = JsonValue::object();
    info.insert("dataset_id", JsonValue::from(dataset.id()));
    info.insert("name", JsonValue::from(dataset.name()));
    info.insert("n_rows", JsonValue::from(dataset.row_count()));
    info.insert("n_cols", JsonValue::from(dataset.columns().len()));
    info.insert("revision", JsonValue::from(dataset.revision()));
    info.insert("can_undo", JsonValue::Bool(dataset.can_undo()));
    info.insert("can_redo", JsonValue::Bool(dataset.can_redo()));
    info.insert("filter_active", JsonValue::Bool(false));
    info.insert("weight_col", JsonValue::Null);
    info.insert("split_cols", JsonValue::Array(Vec::new()));
    info.insert("columns", JsonValue::Array(columns));
    info
}

fn cell_json(column: &Column, row: usize) -> JsonValue {
    match &column.data {
        ColumnData::Numeric(values) => values
            .get(row)
            .copied()
            .flatten()
            .map(JsonValue::Number)
            .unwrap_or(JsonValue::Null),
        ColumnData::Text(values) => values
            .get(row)
            .cloned()
            .flatten()
            .map(JsonValue::from)
            .unwrap_or(JsonValue::Null),
    }
}

fn apply_dataset_operation(dataset: &mut Dataset, operation: &JsonValue) -> Result<(), BridgeError> {
    let operation_name = operation
        .get("op")
        .or_else(|| operation.get("type"))
        .or_else(|| operation.get("action"))
        .and_then(JsonValue::as_str)
        .ok_or_else(|| BridgeError::new(
            "E_INVALID_REQUEST",
            "Operasi harus menyertakan op bertipe teks.",
            "The operation must include a string op.",
            "operation name is missing",
        ))?;
    match operation_name {
        "rename" | "rename_column" => {
            let index = resolve_column(dataset, operation)?;
            let name = operation
                .get("new_name")
                .and_then(JsonValue::as_str)
                .ok_or_else(|| BridgeError::new(
                    "E_INVALID_REQUEST",
                    "rename_column memerlukan new_name.",
                    "rename_column requires new_name.",
                    "new_name is missing",
                ))?;
            dataset.rename_column(index, name).map_err(data_error)
        }
        "drop_column" => {
            let index = resolve_column(dataset, operation)?;
            dataset.drop_column(index).map_err(data_error)
        }
        "edit_cell" => {
            let row = operation.get("row").and_then(JsonValue::as_u64).ok_or_else(|| invalid_operation("row must be an unsigned integer"))? as usize;
            let column = resolve_column(dataset, operation)?;
            match operation.get("value") {
                Some(JsonValue::Null) => match dataset.column(column).map(|value| value.dtype()) {
                    Some("f64") => dataset.set_numeric_cell(row, column, None).map_err(data_error),
                    Some("str") => dataset.set_text_cell(row, column, None).map_err(data_error),
                    _ => Err(invalid_operation("cell column is unavailable")),
                },
                Some(value) if value.as_f64().is_some() => dataset
                    .set_numeric_cell(row, column, value.as_f64())
                    .map_err(data_error),
                Some(value) if value.as_str().is_some() => dataset
                    .set_text_cell(row, column, value.as_str().map(str::to_owned))
                    .map_err(data_error),
                _ => Err(invalid_operation("value must be a number, string, or null")),
            }
        }
        "set_measure" => {
            let index = resolve_column(dataset, operation)?;
            let measure = operation
                .get("measure")
                .and_then(JsonValue::as_str)
                .ok_or_else(|| invalid_operation("measure must be a string"))?;
            dataset.set_measure(index, measure).map_err(data_error)
        }
        "set_value_labels" => {
            let index = resolve_column(dataset, operation)?;
            let labels = operation
                .get("value_labels")
                .and_then(JsonValue::as_object)
                .ok_or_else(|| invalid_operation("value_labels must be an object"))?
                .iter()
                .map(|(key, value)| {
                    value
                        .as_str()
                        .map(|label| (key.clone(), label.to_owned()))
                        .ok_or_else(|| invalid_operation("value label values must be strings"))
                })
                .collect::<Result<BTreeMap<_, _>, _>>()?;
            dataset.set_value_labels(index, labels).map_err(data_error)
        }
        "sort" | "sort_rows" => {
            let index = resolve_column(dataset, operation)?;
            let ascending = operation.get("ascending").and_then(JsonValue::as_bool).unwrap_or(true);
            dataset.sort_rows(index, ascending).map_err(data_error)
        }
        "compute" | "recode" | "filter" | "split" | "weight" | "make_dummies" | "set_user_missing" => {
            Err(BridgeError::new(
                "E_METHOD_NOT_IMPLEMENTED",
                "Operasi ini belum tersedia; dataset tidak diubah.",
                "This operation is not implemented yet; the dataset was not changed.",
                operation_name,
            ))
        }
        _ => Err(invalid_operation("unknown dataset operation")),
    }
}

fn resolve_column(dataset: &Dataset, operation: &JsonValue) -> Result<usize, BridgeError> {
    let column = operation.get("column").ok_or_else(|| invalid_operation("column is required"))?;
    if let Some(index) = column.as_u64() {
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        if dataset.column(index).is_some() {
            return Ok(index);
        }
    }
    if let Some(name) = column.as_str() {
        if let Some(index) = dataset.column_index(name) {
            return Ok(index);
        }
    }
    Err(invalid_operation("column name or index was not found"))
}

fn dataset_to_delimited(dataset: &Dataset, delimiter: char) -> String {
    let mut output = String::new();
    for (index, column) in dataset.columns().iter().enumerate() {
        if index > 0 {
            output.push(delimiter);
        }
        output.push_str(&quote_delimited(&column.name, delimiter));
    }
    output.push('\n');
    for row in 0..dataset.row_count() {
        for (index, column) in dataset.columns().iter().enumerate() {
            if index > 0 {
                output.push(delimiter);
            }
            let value = match cell_json(column, row) {
                JsonValue::Null => String::new(),
                JsonValue::String(value) => value,
                value => value.to_json(),
            };
            output.push_str(&quote_delimited(&value, delimiter));
        }
        output.push('\n');
    }
    output
}

fn quote_delimited(value: &str, delimiter: char) -> String {
    if value.contains(delimiter) || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn find_table(value: &JsonValue) -> Option<&JsonValue> {
    if value.get("columns").and_then(JsonValue::as_array).is_some()
        && value.get("rows").and_then(JsonValue::as_array).is_some()
    {
        return Some(value);
    }
    value
        .get("blocks")
        .and_then(JsonValue::as_array)
        .and_then(|blocks| blocks.iter().find(|block| block.get("type").and_then(JsonValue::as_str) == Some("table")))
}

fn table_parts(table: &JsonValue) -> Result<(Vec<String>, Vec<Vec<String>>), BridgeError> {
    let columns = table
        .get("columns")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_operation("table columns are missing"))?;
    let headings = columns
        .iter()
        .map(|column| {
            column
                .get("label")
                .or_else(|| column.get("key"))
                .map(json_cell_text)
                .ok_or_else(|| invalid_operation("table column label/key is missing"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let rows = table
        .get("rows")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_operation("table rows are missing"))?
        .iter()
        .map(|row| {
            row.as_array()
                .ok_or_else(|| invalid_operation("table row must be an array"))
                .map(|cells| cells.iter().map(json_cell_text).collect())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if rows.iter().any(|row| row.len() != headings.len()) {
        return Err(invalid_operation("table row width does not match its columns"));
    }
    Ok((headings, rows))
}

fn export_csv(table: &JsonValue) -> Result<String, BridgeError> {
    let (headings, rows) = table_parts(table)?;
    let mut output = headings
        .iter()
        .map(|value| quote_delimited(value, ','))
        .collect::<Vec<_>>()
        .join(",");
    output.push('\n');
    for row in rows {
        output.push_str(&row.iter().map(|value| quote_delimited(value, ',')).collect::<Vec<_>>().join(","));
        output.push('\n');
    }
    Ok(output)
}

fn export_html(table: &JsonValue) -> Result<String, BridgeError> {
    let (headings, rows) = table_parts(table)?;
    let mut output = String::from("<table><thead><tr>");
    for heading in headings {
        output.push_str("<th>");
        output.push_str(&escape_html(&heading));
        output.push_str("</th>");
    }
    output.push_str("</tr></thead><tbody>");
    for row in rows {
        output.push_str("<tr>");
        for cell in row {
            output.push_str("<td>");
            output.push_str(&escape_html(&cell));
            output.push_str("</td>");
        }
        output.push_str("</tr>");
    }
    output.push_str("</tbody></table>");
    Ok(output)
}

fn export_latex(table: &JsonValue) -> Result<String, BridgeError> {
    let (headings, rows) = table_parts(table)?;
    let alignment = "l".repeat(headings.len());
    let mut output = format!("\\begin{{tabular}}{{{alignment}}}\n\\toprule\n");
    output.push_str(&headings.iter().map(|value| escape_latex(value)).collect::<Vec<_>>().join(" & "));
    output.push_str(" \\\\");
    output.push('\n');
    output.push_str("\\midrule\n");
    for row in rows {
        output.push_str(&row.iter().map(|value| escape_latex(value)).collect::<Vec<_>>().join(" & "));
        output.push_str(" \\\\");
        output.push('\n');
    }
    output.push_str("\\bottomrule\n\\end{tabular}\n");
    Ok(output)
}

fn json_cell_text(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => String::new(),
        JsonValue::String(value) => value.clone(),
        value => value.to_json(),
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn sample_description_id(sample_id: &str) -> &'static str {
    match sample_id {
        "sample.survey_likert_pls" => "Data Likert sintetis untuk eksplorasi deskriptif dan regresi awal.",
        "sample.panel_econ_did" => "Panel sintetis seimbang dengan indikator perlakuan dan periode pasca.",
        "sample.timeseries_finance" => "Deret nilai dan return keuangan kecil yang deterministik.",
        "sample.clinical_experiment" => "Data eksperimen klinis sintetis dengan perlakuan dan waktu kejadian.",
        _ => "Dataset contoh tertanam.",
    }
}

fn sample_description_en(sample_id: &str) -> &'static str {
    match sample_id {
        "sample.survey_likert_pls" => "Synthetic Likert data for descriptive exploration and initial regression.",
        "sample.panel_econ_did" => "A balanced synthetic panel with treatment and post-period indicators.",
        "sample.timeseries_finance" => "A small deterministic series of financial values and returns.",
        "sample.clinical_experiment" => "Synthetic clinical-trial data with treatment and event time.",
        _ => "Embedded sample dataset.",
    }
}

fn sample_methods(sample_id: &str) -> Vec<&'static str> {
    match sample_id {
        "sample.survey_likert_pls" => vec!["general.descriptives.summary", "sem.pls.pls_sem"],
        "sample.panel_econ_did" => vec!["general.reg.ols", "causal.did.event_study"],
        "sample.timeseries_finance" => vec!["general.descriptives.summary", "econ.ts.garch"],
        "sample.clinical_experiment" => vec!["general.reg.ols", "general.survival.kaplan_meier"],
        _ => Vec::new(),
    }
}

fn string_array(values: Vec<&str>) -> JsonValue {
    JsonValue::Array(values.into_iter().map(JsonValue::from).collect())
}

fn next_dataset_id(state: &mut SessionState) -> String {
    state.next_dataset_id = state.next_dataset_id.saturating_add(1);
    format!("dataset-{}", state.next_dataset_id)
}

fn optional_number(value: Option<f64>) -> JsonValue {
    value.map_or(JsonValue::Null, JsonValue::Number)
}

fn protect<T>(call: impl FnOnce() -> Result<T, BridgeError>) -> Result<T, BridgeError> {
    match catch_unwind(AssertUnwindSafe(call)) {
        Ok(result) => result,
        Err(payload) => Err(panic_error(payload)),
    }
}

fn panic_error(payload: Box<dyn std::any::Any + Send>) -> BridgeError {
    let technical = if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "non-string panic payload".to_owned()
    };
    internal_error(&technical)
}

fn error_json(
    code: &str,
    message_id: &str,
    message_en: &str,
    technical: &str,
    actions: Vec<(&str, &str, &str)>,
) -> BridgeError {
    let suggested_actions = actions
        .into_iter()
        .map(|(action_id, label_id, label_en)| {
            let mut action = JsonValue::object();
            action.insert("action_id", JsonValue::from(action_id));
            action.insert("label_id", JsonValue::from(label_id));
            action.insert("label_en", JsonValue::from(label_en));
            action.insert("payload", JsonValue::object());
            action
        })
        .collect::<Vec<_>>();
    let mut error = JsonValue::object();
    error.insert("code", JsonValue::from(code));
    error.insert("message_id", JsonValue::from(message_id));
    error.insert("message_en", JsonValue::from(message_en));
    error.insert("suggested_actions", JsonValue::Array(suggested_actions));
    error.insert("details", JsonValue::object());
    error.insert("technical", JsonValue::from(technical));
    BridgeError { error_json: error.to_json() }
}

fn invalid_json_error(technical: String) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Teks JSON tidak valid.",
        "The JSON text is invalid.",
        &technical,
    )
}

fn invalid_operation(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Operasi dataset tidak valid.",
        "The dataset operation is invalid.",
        technical,
    )
}

fn unsupported_format(format: &str) -> BridgeError {
    BridgeError::new(
        "E_FILE_FORMAT_UNSUPPORTED",
        "Format file tidak didukung pada build ini.",
        "This file format is not supported in this build.",
        format,
    )
}

fn file_io_error(operation: &str, path: &str, technical: &str) -> BridgeError {
    BridgeError::new(
        "E_FILE_IO",
        "File tidak dapat dibaca atau ditulis.",
        "The file could not be read or written.",
        &format!("{operation} {path}: {technical}"),
    )
}

fn data_error(error: DataError) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Data tidak valid untuk operasi ini.",
        "The data is invalid for this operation.",
        &error.message,
    )
}

fn dataset_not_found() -> BridgeError {
    BridgeError::new(
        "E_DATASET_NOT_FOUND",
        "Dataset tidak ditemukan pada sesi ini.",
        "The dataset was not found in this session.",
        "unknown dataset id",
    )
}

fn internal_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_INTERNAL",
        "Terjadi kesalahan internal yang tidak dapat dipulihkan.",
        "An internal error occurred.",
        technical,
    )
}

fn script_error(error: stat_lang::ScriptError) -> BridgeError {
    BridgeError::new(&error.code, &error.message_id, &error.message_en, &error.technical)
}

#[cfg(test)]
mod tests {
    use super::{engine_info, list_methods, list_sample_datasets, new_session, BridgeError};
    use stat_data::json::{parse_json, JsonValue};
    use std::fs;
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> String {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("statforge-{name}-{nonce}.csv")).to_string_lossy().into_owned()
    }

    fn parsed(json: &str) -> JsonValue {
        parse_json(json).expect("valid JSON")
    }

    #[test]
    fn info_and_catalog_json_are_well_formed_and_include_full_registry() {
        let info = parsed(&engine_info());
        assert_eq!(info.get("contract_version").and_then(JsonValue::as_str), Some("1.0"));
        assert_eq!(info.get("methods_implemented").and_then(JsonValue::as_array).map(|values| values.len()), Some(4));
        let catalog = parsed(&list_methods());
        assert_eq!(catalog.get("methods").and_then(JsonValue::as_array).map(|values| values.len()), Some(121));
        assert_eq!(parsed(&list_sample_datasets()).as_array().map(|values| values.len()), Some(4));
    }

    #[test]
    fn session_opens_pages_profiles_edits_and_undoes_csv_data() {
        let session = new_session();
        let input_path = temp_path("input");
        let output_path = temp_path("output");
        fs::write(&input_path, "x,y\n1,2\n2,4\n3,6\n").expect("write input");
        let info = parsed(&session.dataset_open(&input_path, "csv", "{}").expect("open CSV"));
        let dataset_id = info.get("dataset_id").and_then(JsonValue::as_str).expect("dataset id");
        assert_eq!(info.get("n_rows").and_then(JsonValue::as_u64), Some(3));
        let rows = parsed(&session.dataset_rows(dataset_id, 1, 1, vec![0]).expect("page"));
        assert_eq!(rows.get("row_count").and_then(JsonValue::as_u64), Some(1));
        let profile = parsed(&session.dataset_column_profile(dataset_id, 0).expect("profile"));
        assert_eq!(profile.get("n_unique").and_then(JsonValue::as_u64), Some(3));
        let renamed = parsed(
            &session
                .dataset_apply(dataset_id, "{\"op\":\"rename_column\",\"column\":\"x\",\"new_name\":\"time\"}")
                .expect("rename"),
        );
        assert_eq!(renamed.get("revision").and_then(JsonValue::as_u64), Some(1));
        let undone = parsed(&session.dataset_undo(dataset_id).expect("undo"));
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(undone.get("can_redo").and_then(JsonValue::as_bool), Some(true));
        let saved = session.dataset_save(dataset_id, &output_path, "csv").expect("save CSV");
        assert!(fs::read_to_string(&output_path).expect("read output").starts_with("x,y\n"));
        assert!(!saved.is_empty());
        let _ = fs::remove_file(input_path);
        let _ = fs::remove_file(output_path);
    }

    #[test]
    fn job_returns_summary_result_and_cancel_has_a_contract_state() {
        let session = new_session();
        let info = parsed(&session.load_sample_dataset("sample.survey_likert_pls").expect("load sample"));
        let dataset_id = info.get("dataset_id").and_then(JsonValue::as_str).expect("dataset id");
        let request = format!(
            "{{\"contract\":\"1.0\",\"method_id\":\"general.descriptives.summary\",\"dataset_id\":\"{dataset_id}\",\"profile\":\"neutral\",\"roles\":{{\"variables\":[\"quality_1\"]}},\"options\":{{}},\"seed\":4}}"
        );
        let job = session.run_method(&request);
        let mut state = String::new();
        for _ in 0..100 {
            let poll = parsed(&job.poll());
            state = poll.get("state").and_then(JsonValue::as_str).unwrap_or("").to_owned();
            if state == "succeeded" || state == "failed" || state == "cancelled" {
                if state == "succeeded" {
                    assert!(poll.get("result").is_some());
                }
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(state, "succeeded");

        let failed_job = session.run_method("not-json");
        assert_eq!(parsed(&failed_job.poll()).get("state").and_then(JsonValue::as_str), Some("failed"));

        let cancelled_job = super::Job::spawn(|cancelled| {
            let deadline = Instant::now() + Duration::from_secs(2);
            while !cancelled.load(Ordering::SeqCst) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(2));
            }
            if cancelled.load(Ordering::SeqCst) {
                Err(BridgeError::new(
                    "E_CANCELLED",
                    "Analisis dibatalkan.",
                    "The analysis was cancelled.",
                    "test observed the cooperative cancellation flag",
                ))
            } else {
                Ok(JsonValue::Null)
            }
        });
        let cancel_started = Instant::now();
        cancelled_job.cancel();
        let cancel_deadline = cancel_started + Duration::from_secs(1);
        loop {
            let poll = parsed(&cancelled_job.poll());
            let current = poll.get("state").and_then(JsonValue::as_str).unwrap_or("");
            if current == "cancelled" {
                break;
            }
            assert_ne!(current, "failed", "cooperative cancellation returned failed state");
            assert!(Instant::now() < cancel_deadline, "cancellation took longer than one second");
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(cancel_started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn table_exports_escape_csv_html_and_latex() {
        let session = new_session();
        let table = "{\"columns\":[{\"key\":\"x\",\"label\":\"A & B\"}],\"rows\":[[\"<value>\"]]}";
        let html = parsed(&session.export_table(table, "html").expect("HTML"));
        assert!(html.get("content").and_then(JsonValue::as_str).unwrap_or("").contains("&lt;value&gt;"));
        let latex = parsed(&session.export_table(table, "latex_booktabs").expect("LaTeX"));
        assert!(latex.get("content").and_then(JsonValue::as_str).unwrap_or("").contains("\\&"));
        assert!(matches!(session.export_table(table, "unknown"), Err(BridgeError { .. })));
    }
}

#[no_mangle]
pub extern "C" fn statforge_engine_info_json() -> *mut std::ffi::c_char {
    match catch_unwind(AssertUnwindSafe(engine_info)) {
        Ok(value) => CString::new(value).map_or(ptr::null_mut(), CString::into_raw),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn statforge_list_methods_json() -> *mut std::ffi::c_char {
    match catch_unwind(AssertUnwindSafe(list_methods)) {
        Ok(value) => CString::new(value).map_or(ptr::null_mut(), CString::into_raw),
        Err(_) => ptr::null_mut(),
    }
}

/// # Safety
/// `value` must be null or a pointer previously returned by one of the
/// `statforge_*_json` functions in this library, and must not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn statforge_string_free(value: *mut std::ffi::c_char) {
    if !value.is_null() {
        // SAFETY: this function's contract requires a unique pointer returned by `CString::into_raw` above.
        unsafe { drop(CString::from_raw(value)); }
    }
}
