pub mod catalog;
mod distribution;
pub mod stats;

use catalog::{is_implemented_method, is_known_method, method_catalog_json};
use stat_data::json::JsonValue;
use stat_data::{Column, Dataset};
use stats::{
    describe, fit_ols, fit_ols_no_intercept, pearson_correlation, spearman_correlation,
    CorrelationError, OlsError,
};

#[derive(Clone, Debug, PartialEq)]
pub struct EngineError(Box<EngineErrorDetails>);

#[derive(Clone, Debug, PartialEq)]
struct EngineErrorDetails {
    code: String,
    message_id: String,
    message_en: String,
    technical: String,
    suggested_actions: Vec<(String, String, String)>,
    details: JsonValue,
}

impl EngineError {
    pub fn code(&self) -> &str {
        &self.0.code
    }

    pub fn to_json(&self) -> JsonValue {
        let actions = self
            .0
            .suggested_actions
            .iter()
            .map(|(action_id, label_id, label_en)| {
                let mut action = JsonValue::object();
                action.insert("action_id", JsonValue::from(action_id.clone()));
                action.insert("label_id", JsonValue::from(label_id.clone()));
                action.insert("label_en", JsonValue::from(label_en.clone()));
                action.insert("payload", JsonValue::object());
                action
            })
            .collect::<Vec<_>>();
        let mut error = JsonValue::object();
        error.insert("code", JsonValue::from(self.0.code.clone()));
        error.insert("message_id", JsonValue::from(self.0.message_id.clone()));
        error.insert("message_en", JsonValue::from(self.0.message_en.clone()));
        error.insert("suggested_actions", JsonValue::Array(actions));
        error.insert("details", self.0.details.clone());
        error.insert("technical", JsonValue::from(self.0.technical.clone()));
        error
    }
}

pub fn method_catalog() -> JsonValue {
    method_catalog_json()
}

pub fn implemented_methods() -> Vec<&'static str> {
    catalog::implemented_method_ids()
}

pub fn planned_methods() -> Vec<&'static str> {
    catalog::planned_method_ids()
}

/// Validate the v1 request shape and the types of variables used by the two
/// methods implemented in this first walking skeleton.
pub fn validate_request(request: &JsonValue, dataset: &Dataset) -> JsonValue {
    let mut issues = Vec::new();
    let method_id = required_string(request, "method_id", &mut issues);
    let request_dataset_id = required_string(request, "dataset_id", &mut issues);
    let profile = required_string(request, "profile", &mut issues);
    let seed_valid = request.get("seed").and_then(JsonValue::as_u64).is_some();
    if !seed_valid {
        issues.push(issue(
            "error",
            "request",
            "seed",
            "E_INVALID_REQUEST",
            "Seed harus berupa bilangan bulat u64.",
            "Seed must be an unsigned 64-bit integer.",
            None,
        ));
    }
    if request.get("contract").and_then(JsonValue::as_str) != Some("1.0") {
        issues.push(issue(
            "error",
            "request",
            "contract",
            "E_INVALID_REQUEST",
            "Versi kontrak harus 1.0.",
            "The contract version must be 1.0.",
            None,
        ));
    }
    if request.get("roles").and_then(JsonValue::as_object).is_none() {
        issues.push(issue(
            "error",
            "request",
            "roles",
            "E_INVALID_REQUEST",
            "roles harus berupa objek.",
            "roles must be an object.",
            None,
        ));
    }
    if request.get("options").and_then(JsonValue::as_object).is_none() {
        issues.push(issue(
            "error",
            "request",
            "options",
            "E_INVALID_REQUEST",
            "options harus berupa objek.",
            "options must be an object.",
            None,
        ));
    }
    if let Some(profile) = profile {
        if !matches!(profile, "neutral" | "spss" | "stata" | "eviews" | "smartpls") {
            issues.push(issue(
                "error",
                "request",
                "profile",
                "E_INVALID_REQUEST",
                "Profil kompatibilitas tidak dikenal.",
                "The compatibility profile is unknown.",
                None,
            ));
        }
    }
    if let Some(dataset_id) = request_dataset_id {
        if dataset_id != dataset.id() {
            issues.push(issue(
                "error",
                "request",
                "dataset_id",
                "E_DATASET_NOT_FOUND",
                "Dataset tidak ditemukan pada sesi ini.",
                "The dataset was not found in this session.",
                None,
            ));
        }
    }
    if let Some(method_id) = method_id {
        if !is_known_method(method_id) {
            issues.push(issue(
                "error",
                "request",
                "method_id",
                "E_UNKNOWN_METHOD",
                "Metode tidak dikenal.",
                "The method is unknown.",
                None,
            ));
        } else if is_implemented_method(method_id) {
            validate_method_roles(method_id, request, dataset, &mut issues);
        } else {
            issues.push(issue(
                "warning",
                "request",
                "method_id",
                "E_METHOD_NOT_IMPLEMENTED",
                "Metode ini terdaftar tetapi belum diimplementasikan.",
                "This method is listed but is not implemented yet.",
                None,
            ));
        }
    }

    let ok = !issues.iter().any(|value| value.get("severity").and_then(JsonValue::as_str) == Some("error"));
    let mut response = JsonValue::object();
    response.insert("ok", JsonValue::Bool(ok));
    response.insert("issues", JsonValue::Array(issues));
    response
}

fn validate_method_roles(method_id: &str, request: &JsonValue, dataset: &Dataset, issues: &mut Vec<JsonValue>) {
    match method_id {
        "general.descriptives.summary" => {
            let variables = role_names(request, "variables");
            if variables.is_empty() || variables.len() > 64 {
                issues.push(issue(
                    "error",
                    "variables",
                    "",
                    "E_INVALID_REQUEST",
                    "Pilih antara 1 dan 64 variabel.",
                    "Select between 1 and 64 variables.",
                    None,
                ));
            }
            for name in variables {
                validate_numeric_column(name, "variables", dataset, issues);
            }
        }
        "general.corr.pearson" | "general.corr.spearman" => {
            let variables = role_names(request, "variables");
            if variables.len() != 2 {
                issues.push(issue(
                    "error",
                    "variables",
                    "",
                    "E_INVALID_REQUEST",
                    "Korelasi memerlukan tepat dua variabel numerik.",
                    "Correlation requires exactly two numeric variables.",
                    None,
                ));
            }
            for name in variables {
                validate_numeric_column(name, "variables", dataset, issues);
            }
        }
        "general.reg.ols" => {
            let dependent = role_names(request, "dependent");
            let independent = role_names(request, "independent");
            if dependent.len() != 1 || independent.is_empty() || independent.len() > 64 {
                issues.push(issue(
                    "error",
                    "roles",
                    "",
                    "E_INVALID_REQUEST",
                    "OLS memerlukan satu variabel dependen dan 1–64 variabel independen.",
                    "OLS requires one dependent variable and 1–64 independent variables.",
                    None,
                ));
            }
            for name in dependent {
                validate_numeric_column(name, "dependent", dataset, issues);
            }
            for name in independent {
                validate_numeric_column(name, "independent", dataset, issues);
            }
            if let Some(options) = request.get("options").and_then(JsonValue::as_object) {
                if options.get("intercept").is_some_and(|value| value.as_bool().is_none()) {
                    issues.push(issue(
                        "error",
                        "options",
                        "intercept",
                        "E_INVALID_REQUEST",
                        "intercept harus berupa true atau false.",
                        "intercept must be true or false.",
                        None,
                    ));
                }
            }
        }
        _ => {}
    }
}

fn validate_numeric_column(name: &str, slot: &str, dataset: &Dataset, issues: &mut Vec<JsonValue>) {
    match dataset.column_by_name(name) {
        None => issues.push(issue(
            "error",
            slot,
            name,
            "E_INVALID_REQUEST",
            "Variabel tidak ditemukan pada dataset.",
            "The variable was not found in the dataset.",
            None,
        )),
        Some(column) if column.numeric_values().is_none() => issues.push(issue(
            "error",
            slot,
            name,
            "E_TYPE_MISMATCH",
            "Metode ini memerlukan variabel numerik.",
            "This method requires a numeric variable.",
            Some(("change_measure", "Ubah tipe variabel", "Change variable type")),
        )),
        Some(column) if column.measure != "scale" => issues.push(issue(
            "warning",
            slot,
            name,
            "W_MEASURE_MISMATCH",
            "Variabel numerik tidak ditandai sebagai Scale.",
            "The numeric variable is not marked as Scale.",
            Some(("change_measure", "Ubah Measure ke Scale", "Change Measure to Scale")),
        )),
        Some(_) => {}
    }
}

fn required_string<'a>(request: &'a JsonValue, key: &str, issues: &mut Vec<JsonValue>) -> Option<&'a str> {
    match request.get(key).and_then(JsonValue::as_str) {
        Some(value) if !value.trim().is_empty() => Some(value),
        _ => {
            issues.push(issue(
                "error",
                "request",
                key,
                "E_INVALID_REQUEST",
                "Kolom wajib hilang atau bukan teks.",
                "A required field is missing or is not a string.",
                None,
            ));
            None
        }
    }
}

fn role_names<'a>(request: &'a JsonValue, key: &str) -> Vec<&'a str> {
    request
        .get("roles")
        .and_then(|roles| roles.get(key))
        .and_then(JsonValue::as_array)
        .map(|values| values.iter().filter_map(JsonValue::as_str).collect())
        .unwrap_or_default()
}

fn issue(
    severity: &str,
    slot: &str,
    column: &str,
    code: &str,
    message_id: &str,
    message_en: &str,
    fix: Option<(&str, &str, &str)>,
) -> JsonValue {
    let fix = fix.map(|(action_id, label_id, label_en)| {
        let mut value = JsonValue::object();
        value.insert("action_id", JsonValue::from(action_id));
        value.insert("label_id", JsonValue::from(label_id));
        value.insert("label_en", JsonValue::from(label_en));
        value.insert("payload", JsonValue::object());
        value
    });
    let mut value = JsonValue::object();
    value.insert("severity", JsonValue::from(severity));
    value.insert("slot", JsonValue::from(slot));
    value.insert("column", JsonValue::from(column));
    value.insert("code", JsonValue::from(code));
    value.insert("message_id", JsonValue::from(message_id));
    value.insert("message_en", JsonValue::from(message_en));
    value.insert("fix", fix.unwrap_or(JsonValue::Null));
    value
}

pub fn run_method(request: &JsonValue, dataset: &Dataset) -> Result<JsonValue, EngineError> {
    let validation = validate_request(request, dataset);
    let issues = validation.get("issues").and_then(JsonValue::as_array).unwrap_or(&[]);
    if let Some(first_error) = issues
        .iter()
        .find(|value| value.get("severity").and_then(JsonValue::as_str) == Some("error"))
    {
        return Err(error_from_issue(first_error));
    }

    let method_id = request
        .get("method_id")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| invalid_request_error("method_id is required"))?;
    if !is_known_method(method_id) {
        return Err(make_error(
            "E_UNKNOWN_METHOD",
            "Metode tidak dikenal.",
            "The method is unknown.",
            method_id,
            Vec::new(),
        ));
    }
    if !is_implemented_method(method_id) {
        return Err(make_error(
            "E_METHOD_NOT_IMPLEMENTED",
            "Metode terdaftar dengan jujur sebagai belum diimplementasikan.",
            "The method is honestly listed as not implemented yet.",
            method_id,
            Vec::new(),
        ));
    }

    let profile = request.get("profile").and_then(JsonValue::as_str).unwrap_or("neutral");
    let seed = request.get("seed").and_then(JsonValue::as_u64).unwrap_or(0);
    match method_id {
        "general.descriptives.summary" => run_summary(request, dataset, profile, seed),
        "general.reg.ols" => run_ols(request, dataset, profile, seed),
        "general.corr.pearson" | "general.corr.spearman" => {
            run_correlation(request, dataset, profile, seed, method_id)
        },
        _ => Err(make_error(
            "E_METHOD_NOT_IMPLEMENTED",
            "Metode belum diimplementasikan.",
            "The method is not implemented yet.",
            method_id,
            Vec::new(),
        )),
    }
}

fn run_summary(request: &JsonValue, dataset: &Dataset, profile: &str, seed: u64) -> Result<JsonValue, EngineError> {
    let variables = role_names(request, "variables");
    let mut rows = Vec::new();
    for name in variables {
        let column = dataset
            .column_by_name(name)
            .ok_or_else(|| invalid_request_error("summary variable was not found"))?;
        let values = column
            .numeric_values()
            .ok_or_else(|| type_mismatch_error(name))?;
        let statistics = describe(values);
        let mut row = vec![JsonValue::from(name), JsonValue::from(statistics.n)];
        row.extend([
            optional_number(statistics.mean),
            optional_number(statistics.standard_deviation),
            optional_number(statistics.minimum),
            optional_number(statistics.maximum),
            optional_number(statistics.median),
            optional_number(statistics.first_quartile),
            optional_number(statistics.third_quartile),
            optional_number(statistics.iqr),
            optional_number(statistics.skewness),
            optional_number(statistics.standard_error_skewness),
            optional_number(statistics.kurtosis_excess),
            optional_number(statistics.standard_error_kurtosis),
            optional_number(statistics.standard_error_mean),
        ]);
        let (ci_lower, ci_upper) = statistics
            .confidence_interval_mean
            .map(|(lower, upper)| (Some(lower), Some(upper)))
            .unwrap_or((None, None));
        row.push(optional_number(ci_lower));
        row.push(optional_number(ci_upper));
        rows.push(JsonValue::Array(row));
    }

    let columns = [
        ("variable", "Variabel", "Variable", "text", 0),
        ("n", "N", "N", "int", 0),
        ("mean", "Mean", "Mean", "num", 6),
        ("sd", "Simpangan baku", "Std. deviation", "num", 6),
        ("min", "Minimum", "Minimum", "num", 6),
        ("max", "Maksimum", "Maximum", "num", 6),
        ("median", "Median", "Median", "num", 6),
        ("q1", "Kuartil 1", "First quartile", "num", 6),
        ("q3", "Kuartil 3", "Third quartile", "num", 6),
        ("iqr", "IQR", "IQR", "num", 6),
        ("skewness", "Skewness", "Skewness", "num", 6),
        ("se_skewness", "SE skewness", "SE skewness", "num", 6),
        ("kurtosis", "Kurtosis ekses", "Excess kurtosis", "num", 6),
        ("se_kurtosis", "SE kurtosis", "SE kurtosis", "num", 6),
        ("se_mean", "SE mean", "SE mean", "num", 6),
        ("ci_lower", "Batas bawah 95% CI", "95% CI lower", "num", 6),
        ("ci_upper", "Batas atas 95% CI", "95% CI upper", "num", 6),
    ];
    let mut notes = vec![JsonValue::from(
        "Kuartil memakai interpolasi linear pada posisi p(N−1); SD dan interval mean memakai koreksi sampel dan t dua sisi 95%.",
    )];
    if rows.iter().any(|row| row.as_array().is_some_and(|values| values[1].as_u64() == Some(0))) {
        notes.push(JsonValue::from("Variabel tanpa observasi valid menghasilkan null untuk statistik yang tidak terdefinisi."));
    }
    let table = table_block(
        "descriptive_summary",
        "Ringkasan deskriptif / Descriptive summary",
        &columns,
        rows,
        notes,
    );
    Ok(result_json(
        "general.descriptives.summary",
        profile,
        seed,
        JsonValue::object(),
        vec![table],
        Vec::new(),
    ))
}

fn run_correlation(
    request: &JsonValue,
    dataset: &Dataset,
    profile: &str,
    seed: u64,
    method_id: &str,
) -> Result<JsonValue, EngineError> {
    let variables = role_names(request, "variables");
    if variables.len() != 2 {
        return Err(invalid_request_error("correlation requires exactly two variables"));
    }
    let left = numeric_column(dataset, variables[0])?;
    let right = numeric_column(dataset, variables[1])?;
    let left_values = left.numeric_values().ok_or_else(|| type_mismatch_error(&left.name))?;
    let right_values = right.numeric_values().ok_or_else(|| type_mismatch_error(&right.name))?;
    let statistics = match method_id {
        "general.corr.pearson" => pearson_correlation(left_values, right_values),
        "general.corr.spearman" => spearman_correlation(left_values, right_values),
        _ => return Err(invalid_request_error("correlation method dispatch failed")),
    }
    .map_err(map_correlation_error)?;

    let row = JsonValue::Array(vec![
        JsonValue::from(left.name.clone()),
        JsonValue::from(right.name.clone()),
        JsonValue::from(statistics.observations),
        JsonValue::from(statistics.coefficient),
        optional_number(statistics.p_value),
    ]);
    let columns = [
        ("variable_x", "Variabel X", "Variable X", "text", 0),
        ("variable_y", "Variabel Y", "Variable Y", "text", 0),
        ("n", "N", "N", "int", 0),
        ("coefficient", "Koefisien", "Coefficient", "num", 8),
        ("p", "p", "p", "p", 8),
    ];
    let note = if method_id == "general.corr.spearman" {
        "Baris hilang dikeluarkan berpasangan; nilai seri memakai average ranks. p-value memakai pendekatan t dengan df = N−2; untuk N ≤ 2 hasil p adalah null."
    } else {
        "Baris hilang dikeluarkan berpasangan; p-value Pearson memakai uji t dua sisi dengan df = N−2. Untuk N ≤ 2 hasil p adalah null."
    };
    let table = table_block(
        "correlation",
        if method_id == "general.corr.pearson" { "Korelasi Pearson / Pearson correlation" } else { "Korelasi Spearman / Spearman correlation" },
        &columns,
        vec![row],
        vec![JsonValue::from(note)],
    );
    let mut effective_options = JsonValue::object();
    effective_options.insert("missing_policy", JsonValue::from("pairwise"));
    effective_options.insert(
        "p_value_method",
        JsonValue::from(if method_id == "general.corr.pearson" { "student_t" } else { "student_t_asymptotic" }),
    );
    Ok(result_json(
        method_id,
        profile,
        seed,
        effective_options,
        vec![table],
        Vec::new(),
    ))
}

fn map_correlation_error(error: CorrelationError) -> EngineError {
    match error {
        CorrelationError::NotEnoughObservations => make_error(
            "E_NOT_ENOUGH_OBS",
            "Tidak cukup pasangan observasi valid untuk menghitung korelasi.",
            "There are not enough valid paired observations to compute correlation.",
            "fewer than two complete finite pairs",
            Vec::new(),
        ),
        CorrelationError::ZeroVariance => make_error(
            "E_ZERO_VARIANCE",
            "Korelasi tidak terdefinisi karena salah satu variabel tidak bervariasi.",
            "Correlation is undefined because one variable has no variation.",
            "one centered sum of squares is zero",
            Vec::new(),
        ),
        CorrelationError::InvalidInput => invalid_request_error("correlation input columns have different lengths"),
    }
}

fn run_ols(request: &JsonValue, dataset: &Dataset, profile: &str, seed: u64) -> Result<JsonValue, EngineError> {
    let dependent_name = role_names(request, "dependent")
        .first()
        .copied()
        .ok_or_else(|| invalid_request_error("exactly one dependent variable is required"))?;
    let independent_names = role_names(request, "independent");
    if independent_names.is_empty() {
        return Err(invalid_request_error("at least one independent variable is required"));
    }
    let dependent = numeric_column(dataset, dependent_name)?;
    let independent = independent_names
        .iter()
        .map(|name| numeric_column(dataset, name))
        .collect::<Result<Vec<_>, _>>()?;
    let intercept = request
        .get("options")
        .and_then(|options| options.get("intercept"))
        .and_then(JsonValue::as_bool)
        .unwrap_or(true);

    let mut observed_y = Vec::new();
    let mut design_rows = Vec::new();
    let mut dropped_rows = 0_usize;
    for row in 0..dataset.row_count() {
        let outcome = dependent.numeric_values().and_then(|values| values[row]);
        let predictors = independent
            .iter()
            .map(|column| column.numeric_values().and_then(|values| values[row]))
            .collect::<Option<Vec<_>>>();
        match (outcome, predictors) {
            (Some(outcome), Some(predictors)) if outcome.is_finite() && predictors.iter().all(|value| value.is_finite()) => {
                let mut design = Vec::with_capacity(independent.len() + if intercept { 1 } else { 0 });
                if intercept {
                    design.push(1.0);
                }
                design.extend(predictors);
                observed_y.push(outcome);
                design_rows.push(design);
            }
            _ => dropped_rows += 1,
        }
    }
    if observed_y.is_empty() {
        return Err(make_error(
            "E_NOT_ENOUGH_OBS",
            "Tidak ada baris lengkap yang dapat dianalisis.",
            "There are no complete rows available for analysis.",
            "listwise deletion removed every row",
            Vec::new(),
        ));
    }
    let fit = (if intercept {
        fit_ols(&observed_y, &design_rows)
    } else {
        fit_ols_no_intercept(&observed_y, &design_rows)
    })
    .map_err(map_ols_error)?;
    let mut coefficient_names = Vec::with_capacity(fit.coefficients.len());
    if intercept {
        coefficient_names.push("(Intercept)".to_owned());
    }
    coefficient_names.extend(independent_names.iter().map(|name| (*name).to_owned()));
    let mut rows = Vec::new();
    for index in 0..fit.coefficients.len() {
        let (ci_lower, ci_upper) = fit.confidence_intervals[index]
            .map(|(lower, upper)| (Some(lower), Some(upper)))
            .unwrap_or((None, None));
        rows.push(JsonValue::Array(vec![
            JsonValue::from(coefficient_names[index].clone()),
            JsonValue::from(fit.coefficients[index]),
            optional_number(fit.standard_errors[index]),
            optional_number(fit.t_statistics[index]),
            optional_number(fit.p_values[index]),
            optional_number(ci_lower),
            optional_number(ci_upper),
        ]));
    }
    let columns = [
        ("term", "Variabel", "Term", "text", 0),
        ("estimate", "Koefisien", "Estimate", "num", 6),
        ("std_error", "Galat baku", "Std. error", "num", 6),
        ("t", "t", "t", "num", 6),
        ("p", "p", "p", "p", 6),
        ("ci_lower", "Batas bawah 95% CI", "95% CI lower", "num", 6),
        ("ci_upper", "Batas atas 95% CI", "95% CI upper", "num", 6),
    ];
    let mut notes = vec![JsonValue::from(
        "Galat baku konvensional OLS; uji t dan interval t dua sisi 95%. Observasi hilang dikeluarkan secara listwise.",
    )];
    if !intercept {
        notes.push(JsonValue::from("Model tanpa konstanta memakai total sum of squares tak-terpusat untuk R² dan adjusted R²."));
    }
    if dropped_rows > 0 {
        notes.push(JsonValue::from(format!("{dropped_rows} baris dikeluarkan karena nilai dependen/prediktor hilang.")));
    }
    let table = table_block("ols_coefficients", "Koefisien OLS / OLS coefficients", &columns, rows, notes);
    let mut fit_summary = JsonValue::object();
    fit_summary.insert("n", JsonValue::from(fit.observations));
    fit_summary.insert("df_residual", JsonValue::from(fit.degrees_of_freedom));
    fit_summary.insert("r_squared", JsonValue::from(fit.r_squared));
    fit_summary.insert("adjusted_r_squared", JsonValue::from(fit.adjusted_r_squared));
    fit_summary.insert("residual_sum_squares", JsonValue::from(fit.residual_sum_squares));
    fit_summary.insert("residual_standard_error", JsonValue::from(fit.residual_standard_error));
    let mut summary_block = JsonValue::object();
    summary_block.insert("type", JsonValue::from("text"));
    summary_block.insert("id", JsonValue::from("ols_fit_summary"));
    summary_block.insert(
        "markdown",
        JsonValue::from(format!(
            "N = {}; R² = {:.8}; adjusted R² = {:.8}; residual SE = {:.8}.",
            fit.observations, fit.r_squared, fit.adjusted_r_squared, fit.residual_standard_error
        )),
    );
    let mut effective_options = JsonValue::object();
    effective_options.insert("intercept", JsonValue::Bool(intercept));
    effective_options.insert("missing_policy", JsonValue::from("listwise"));
    effective_options.insert("standard_errors", JsonValue::from("conventional"));
    let mut warnings = Vec::new();
    if dropped_rows > 0 {
        let mut warning = JsonValue::object();
        warning.insert("code", JsonValue::from("W_LISTWISE_DELETION"));
        warning.insert("message_id", JsonValue::from(format!("{dropped_rows} baris dihapus karena data hilang.")));
        warning.insert("message_en", JsonValue::from(format!("{dropped_rows} rows were removed because values were missing.")));
        warnings.push(warning);
    }
    let mut fit_block = JsonValue::object();
    fit_block.insert("type", JsonValue::from("model_result"));
    fit_block.insert("id", JsonValue::from("ols_model"));
    fit_block.insert("node_stats", JsonValue::object());
    fit_block.insert("edge_stats", JsonValue::object());
    fit_block.insert("flags", fit_summary);
    Ok(result_json(
        "general.reg.ols",
        profile,
        seed,
        effective_options,
        vec![table, summary_block, fit_block],
        warnings,
    ))
}

fn numeric_column<'a>(dataset: &'a Dataset, name: &str) -> Result<&'a Column, EngineError> {
    let column = dataset
        .column_by_name(name)
        .ok_or_else(|| invalid_request_error("requested variable does not exist"))?;
    if column.numeric_values().is_none() {
        return Err(type_mismatch_error(name));
    }
    Ok(column)
}

fn map_ols_error(error: OlsError) -> EngineError {
    match error {
        OlsError::NotEnoughObservations => make_error(
            "E_NOT_ENOUGH_OBS",
            "Jumlah observasi lengkap tidak cukup untuk mengestimasi model.",
            "There are not enough complete observations to estimate the model.",
            "n must exceed the number of estimated coefficients",
            Vec::new(),
        ),
        OlsError::SingularMatrix => make_error(
            "E_SINGULAR_MATRIX",
            "Matriks desain singular atau kolinear sempurna.",
            "The design matrix is singular or perfectly collinear.",
            "Householder QR detected a rank-deficient design matrix",
            vec![(
                "drop_zero_variance_column".to_owned(),
                "Hapus variabel konstan/kolinear".to_owned(),
                "Drop a constant/collinear variable".to_owned(),
            )],
        ),
        OlsError::ZeroVariance => make_error(
            "E_ZERO_VARIANCE",
            "Variabel dependen tidak memiliki variasi.",
            "The dependent variable has no variation.",
            "total sum of squares is zero",
            Vec::new(),
        ),
        OlsError::InvalidInput => make_error(
            "E_INVALID_REQUEST",
            "Input regresi tidak valid.",
            "The regression input is invalid.",
            "invalid or non-finite design data",
            Vec::new(),
        ),
    }
}

fn error_from_issue(value: &JsonValue) -> EngineError {
    let code = value.get("code").and_then(JsonValue::as_str).unwrap_or("E_INVALID_REQUEST");
    let message_id = value.get("message_id").and_then(JsonValue::as_str).unwrap_or("Permintaan tidak valid.");
    let message_en = value.get("message_en").and_then(JsonValue::as_str).unwrap_or("The request is invalid.");
    let column = value.get("column").and_then(JsonValue::as_str).unwrap_or("");
    make_error(code, message_id, message_en, column, Vec::new())
}

fn invalid_request_error(technical: &str) -> EngineError {
    make_error(
        "E_INVALID_REQUEST",
        "Permintaan tidak valid.",
        "The request is invalid.",
        technical,
        Vec::new(),
    )
}

fn type_mismatch_error(column: &str) -> EngineError {
    make_error(
        "E_TYPE_MISMATCH",
        "Metode ini memerlukan kolom numerik.",
        "This method requires a numeric column.",
        column,
        vec![(
            "change_measure".to_owned(),
            "Periksa tipe variabel".to_owned(),
            "Check variable type".to_owned(),
        )],
    )
}

fn make_error(
    code: &str,
    message_id: &str,
    message_en: &str,
    technical: &str,
    suggested_actions: Vec<(String, String, String)>,
) -> EngineError {
    EngineError(Box::new(EngineErrorDetails {
        code: code.to_owned(),
        message_id: message_id.to_owned(),
        message_en: message_en.to_owned(),
        technical: technical.to_owned(),
        suggested_actions,
        details: JsonValue::object(),
    }))
}

fn optional_number(value: Option<f64>) -> JsonValue {
    value.map_or(JsonValue::Null, JsonValue::Number)
}

fn table_block(
    id: &str,
    title: &str,
    columns: &[(&str, &str, &str, &str, usize)],
    rows: Vec<JsonValue>,
    notes: Vec<JsonValue>,
) -> JsonValue {
    let columns = columns
        .iter()
        .map(|(key, label_id, label_en, format, decimals)| {
            let mut column = JsonValue::object();
            column.insert("key", JsonValue::from(*key));
            column.insert("label", JsonValue::from(format!("{label_id} / {label_en}")));
            column.insert("align", JsonValue::from(if *format == "text" { "left" } else { "right" }));
            column.insert("format", JsonValue::from(*format));
            column.insert("decimals", JsonValue::from(*decimals));
            column
        })
        .collect::<Vec<_>>();
    let mut table = JsonValue::object();
    table.insert("type", JsonValue::from("table"));
    table.insert("id", JsonValue::from(id));
    table.insert("title", JsonValue::from(title));
    table.insert("columns", JsonValue::Array(columns));
    table.insert("rows", JsonValue::Array(rows));
    table.insert("notes", JsonValue::Array(notes));
    table
}

fn result_json(
    method_id: &str,
    profile: &str,
    seed: u64,
    options_effective: JsonValue,
    blocks: Vec<JsonValue>,
    warnings: Vec<JsonValue>,
) -> JsonValue {
    let mut result = JsonValue::object();
    result.insert("contract", JsonValue::from("1.0"));
    result.insert("method_id", JsonValue::from(method_id));
    result.insert("profile", JsonValue::from(profile));
    result.insert("seed", JsonValue::from(seed));
    result.insert("engine_version", JsonValue::from(env!("CARGO_PKG_VERSION")));
    result.insert("options_effective", options_effective);
    result.insert("warnings", JsonValue::Array(warnings));
    result.insert("blocks", JsonValue::Array(blocks));
    result.insert("references", JsonValue::Array(Vec::new()));
    result
}

#[cfg(test)]
mod tests {
    use super::{method_catalog, run_method, validate_request};
    use stat_data::json::{parse_json, JsonValue};
    use stat_data::{sample_dataset, Column, Dataset};

    fn request(method: &str, roles: &str) -> JsonValue {
        parse_json(&format!(
            "{{\"contract\":\"1.0\",\"method_id\":\"{method}\",\"dataset_id\":\"test\",\"profile\":\"neutral\",\"roles\":{roles},\"options\":{{}},\"seed\":42}}"
        ))
        .expect("valid request JSON")
    }

    #[test]
    fn catalog_exposes_all_methods_and_marks_unimplemented_ones_planned() {
        let catalog = method_catalog();
        let methods = catalog.get("methods").and_then(JsonValue::as_array).expect("method list");
        assert_eq!(methods.len(), 121);
        assert!(methods.iter().any(|method| {
            method.get("id").and_then(JsonValue::as_str) == Some("general.reg.ols")
                && method.get("status").and_then(JsonValue::as_str) == Some("implemented")
        }));
        assert!(methods.iter().any(|method| {
            method.get("id").and_then(JsonValue::as_str) == Some("general.corr.pearson")
                && method.get("status").and_then(JsonValue::as_str) == Some("implemented")
        }));
        assert!(methods.iter().any(|method| {
            method.get("id").and_then(JsonValue::as_str) == Some("sem.pls.pls_sem")
                && method.get("status").and_then(JsonValue::as_str) == Some("planned")
        }));
    }

    #[test]
    fn summary_emits_contract_table_and_known_answer_values() {
        let dataset = Dataset::new(
            "test",
            "numbers",
            vec![Column::numeric("x", vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0)])],
        )
        .expect("dataset");
        let request = request("general.descriptives.summary", "{\"variables\":[\"x\"]}");
        let validation = validate_request(&request, &dataset);
        assert_eq!(validation.get("ok").and_then(JsonValue::as_bool), Some(true));
        let result = run_method(&request, &dataset).expect("summary result");
        assert_eq!(result.get("contract").and_then(JsonValue::as_str), Some("1.0"));
        let rows = result
            .get("blocks")
            .and_then(JsonValue::as_array)
            .and_then(|blocks| blocks.first())
            .and_then(|table| table.get("rows"))
            .and_then(JsonValue::as_array)
            .expect("summary rows");
        assert_eq!(rows[0].as_array().and_then(|row| row[2].as_f64()), Some(3.0));
    }

    #[test]
    fn pearson_and_spearman_methods_validate_and_return_contract_tables() {
        let dataset = Dataset::new(
            "test",
            "paired values",
            vec![
                Column::numeric("x", vec![Some(1.0), Some(2.0), Some(2.0), Some(4.0)]),
                Column::numeric("y", vec![Some(10.0), Some(20.0), Some(20.0), Some(40.0)]),
            ],
        )
        .expect("dataset");
        for method_id in ["general.corr.pearson", "general.corr.spearman"] {
            let request = request(method_id, "{\"variables\":[\"x\",\"y\"]}");
            assert_eq!(
                validate_request(&request, &dataset).get("ok").and_then(JsonValue::as_bool),
                Some(true)
            );
            let result = run_method(&request, &dataset).expect("correlation result");
            let rows = result
                .get("blocks")
                .and_then(JsonValue::as_array)
                .and_then(|blocks| blocks.first())
                .and_then(|table| table.get("rows"))
                .and_then(JsonValue::as_array)
                .expect("correlation table rows");
            let row = rows[0].as_array().expect("correlation table row");
            assert_eq!(row[2].as_u64(), Some(4));
            assert_eq!(row[3].as_f64(), Some(1.0));
            assert_eq!(row[4].as_f64(), Some(0.0));
        }
    }

    #[test]
    fn ols_runs_and_planned_method_returns_honest_error() {
        let dataset = sample_dataset("sample.panel_econ_did", "test").expect("sample");
        let ols_request = request(
            "general.reg.ols",
            "{\"dependent\":[\"outcome\"],\"independent\":[\"treated\",\"post\"]}",
        );
        assert!(run_method(&ols_request, &dataset).is_ok());
        let planned = request("sem.pls.pls_sem", "{}");
        let error = run_method(&planned, &dataset).expect_err("planned method must not fabricate results");
        assert_eq!(error.code(), "E_METHOD_NOT_IMPLEMENTED");
    }
}
