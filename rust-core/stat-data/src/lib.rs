pub mod json;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataError {
    pub message: String,
}

impl DataError {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for DataError {}

#[derive(Clone, Debug, PartialEq)]
pub enum ColumnData {
    Numeric(Vec<Option<f64>>),
    Text(Vec<Option<String>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub name: String,
    pub label: Option<String>,
    pub measure: String,
    pub value_labels: BTreeMap<String, String>,
    pub user_missing: Vec<String>,
    pub data: ColumnData,
}

impl Column {
    pub fn numeric(name: impl Into<String>, values: Vec<Option<f64>>) -> Self {
        Self {
            name: name.into(),
            label: None,
            measure: "scale".to_owned(),
            value_labels: BTreeMap::new(),
            user_missing: Vec::new(),
            data: ColumnData::Numeric(values),
        }
    }

    pub fn text(name: impl Into<String>, values: Vec<Option<String>>) -> Self {
        Self {
            name: name.into(),
            label: None,
            measure: "nominal".to_owned(),
            value_labels: BTreeMap::new(),
            user_missing: Vec::new(),
            data: ColumnData::Text(values),
        }
    }

    pub fn dtype(&self) -> &'static str {
        match &self.data {
            ColumnData::Numeric(_) => "f64",
            ColumnData::Text(_) => "str",
        }
    }

    pub fn len(&self) -> usize {
        match &self.data {
            ColumnData::Numeric(values) => values.len(),
            ColumnData::Text(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn numeric_values(&self) -> Option<&[Option<f64>]> {
        match &self.data {
            ColumnData::Numeric(values) => Some(values),
            ColumnData::Text(_) => None,
        }
    }

    pub fn non_missing_count(&self) -> usize {
        match &self.data {
            ColumnData::Numeric(values) => values.iter().filter(|value| value.is_some()).count(),
            ColumnData::Text(values) => values.iter().filter(|value| value.is_some()).count(),
        }
    }

    pub fn missing_count(&self) -> usize {
        self.len().saturating_sub(self.non_missing_count())
    }
}

#[derive(Clone, Debug, PartialEq)]
struct DataState {
    columns: Vec<Column>,
    row_count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dataset {
    id: String,
    name: String,
    revision: u64,
    state: DataState,
    history: Vec<DataState>,
    history_cursor: usize,
}

impl Dataset {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        columns: Vec<Column>,
    ) -> Result<Self, DataError> {
        let row_count = columns.first().map_or(0, Column::len);
        if columns.iter().any(|column| column.len() != row_count) {
            return Err(DataError::new("all columns must contain the same number of rows"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for column in &columns {
            if column.name.trim().is_empty() {
                return Err(DataError::new("column names must not be empty"));
            }
            if !seen.insert(column.name.clone()) {
                return Err(DataError::new(format!("duplicate column name: {}", column.name)));
            }
            if let ColumnData::Numeric(values) = &column.data {
                if values.iter().flatten().any(|value| !value.is_finite()) {
                    return Err(DataError::new(format!("column {} contains a non-finite value", column.name)));
                }
            }
        }
        let state = DataState { columns, row_count };
        Ok(Self {
            id: id.into(),
            name: name.into(),
            revision: 0,
            state: state.clone(),
            history: vec![state],
            history_cursor: 0,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn row_count(&self) -> usize {
        self.state.row_count
    }

    pub fn columns(&self) -> &[Column] {
        &self.state.columns
    }

    pub fn column(&self, index: usize) -> Option<&Column> {
        self.state.columns.get(index)
    }

    pub fn column_by_name(&self, name: &str) -> Option<&Column> {
        self.state.columns.iter().find(|column| column.name == name)
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.state.columns.iter().position(|column| column.name == name)
    }

    pub fn can_undo(&self) -> bool {
        self.history_cursor > 0
    }

    pub fn can_redo(&self) -> bool {
        self.history_cursor + 1 < self.history.len()
    }

    pub fn rename_column(&mut self, index: usize, new_name: &str) -> Result<(), DataError> {
        if new_name.trim().is_empty() {
            return Err(DataError::new("new column name must not be empty"));
        }
        if index >= self.state.columns.len() {
            return Err(DataError::new("column index is out of range"));
        }
        if self
            .state
            .columns
            .iter()
            .enumerate()
            .any(|(other_index, column)| other_index != index && column.name == new_name)
        {
            return Err(DataError::new(format!("column already exists: {new_name}")));
        }
        self.state.columns[index].name = new_name.to_owned();
        self.record_change();
        Ok(())
    }

    pub fn drop_column(&mut self, index: usize) -> Result<(), DataError> {
        if index >= self.state.columns.len() {
            return Err(DataError::new("column index is out of range"));
        }
        self.state.columns.remove(index);
        self.record_change();
        Ok(())
    }

    pub fn set_measure(&mut self, index: usize, measure: &str) -> Result<(), DataError> {
        if !matches!(measure, "nominal" | "ordinal" | "scale") {
            return Err(DataError::new("measure must be nominal, ordinal, or scale"));
        }
        if index >= self.state.columns.len() {
            return Err(DataError::new("column index is out of range"));
        }
        self.state.columns[index].measure = measure.to_owned();
        self.record_change();
        Ok(())
    }

    pub fn set_value_labels(
        &mut self,
        index: usize,
        value_labels: BTreeMap<String, String>,
    ) -> Result<(), DataError> {
        if index >= self.state.columns.len() {
            return Err(DataError::new("column index is out of range"));
        }
        self.state.columns[index].value_labels = value_labels;
        self.record_change();
        Ok(())
    }

    pub fn set_numeric_cell(
        &mut self,
        row: usize,
        column: usize,
        value: Option<f64>,
    ) -> Result<(), DataError> {
        if row >= self.state.row_count {
            return Err(DataError::new("row index is out of range"));
        }
        let column_data = self
            .state
            .columns
            .get(column)
            .ok_or_else(|| DataError::new("column index is out of range"))?;
        if !matches!(&column_data.data, ColumnData::Numeric(_)) {
            return Err(DataError::new("cell type does not match numeric column"));
        }
        if value.is_some_and(|number| !number.is_finite()) {
            return Err(DataError::new("numeric cell value must be finite or missing"));
        }
        if let ColumnData::Numeric(values) = &mut self.state.columns[column].data {
            values[row] = value;
        }
        self.record_change();
        Ok(())
    }

    pub fn set_text_cell(
        &mut self,
        row: usize,
        column: usize,
        value: Option<String>,
    ) -> Result<(), DataError> {
        if row >= self.state.row_count {
            return Err(DataError::new("row index is out of range"));
        }
        let column_data = self
            .state
            .columns
            .get(column)
            .ok_or_else(|| DataError::new("column index is out of range"))?;
        if !matches!(&column_data.data, ColumnData::Text(_)) {
            return Err(DataError::new("cell type does not match text column"));
        }
        if let ColumnData::Text(values) = &mut self.state.columns[column].data {
            values[row] = value;
        }
        self.record_change();
        Ok(())
    }

    pub fn sort_rows(&mut self, column: usize, ascending: bool) -> Result<(), DataError> {
        let sort_column = self
            .state
            .columns
            .get(column)
            .ok_or_else(|| DataError::new("column index is out of range"))?;
        let mut order = (0..self.state.row_count).collect::<Vec<_>>();
        match &sort_column.data {
            ColumnData::Numeric(values) => order.sort_by(|left, right| {
                compare_numeric(values[*left], values[*right], ascending)
            }),
            ColumnData::Text(values) => order.sort_by(|left, right| {
                compare_optional(
                    values[*left].as_deref(),
                    values[*right].as_deref(),
                    ascending,
                )
            }),
        }
        for data_column in &mut self.state.columns {
            match &mut data_column.data {
                ColumnData::Numeric(values) => reorder(values, &order),
                ColumnData::Text(values) => reorder(values, &order),
            }
        }
        self.record_change();
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        if !self.can_undo() {
            return false;
        }
        self.history_cursor -= 1;
        self.state = self.history[self.history_cursor].clone();
        self.revision = self.revision.saturating_add(1);
        true
    }

    pub fn redo(&mut self) -> bool {
        if !self.can_redo() {
            return false;
        }
        self.history_cursor += 1;
        self.state = self.history[self.history_cursor].clone();
        self.revision = self.revision.saturating_add(1);
        true
    }

    /// Record the post-mutation state as the next redo snapshot.
    fn record_change(&mut self) {
        self.revision = self.revision.saturating_add(1);
        self.history.truncate(self.history_cursor + 1);
        self.history.push(self.state.clone());
        self.history_cursor = self.history.len() - 1;
    }
}

fn compare_numeric(left: Option<f64>, right: Option<f64>, ascending: bool) -> std::cmp::Ordering {
    match (left, right) {
        (Some(left), Some(right)) => {
            if ascending { left.total_cmp(&right) } else { right.total_cmp(&left) }
        }
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

fn compare_optional<T: Ord>(left: Option<T>, right: Option<T>, ascending: bool) -> std::cmp::Ordering {
    match (left, right) {
        (Some(left), Some(right)) => {
            if ascending { left.cmp(&right) } else { right.cmp(&left) }
        }
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

fn reorder<T: Clone>(values: &mut Vec<Option<T>>, order: &[usize]) {
    let current = values.clone();
    *values = order.iter().map(|index| current[*index].clone()).collect();
}

pub fn parse_delimited(
    id: impl Into<String>,
    name: impl Into<String>,
    input: &str,
    delimiter: char,
) -> Result<Dataset, DataError> {
    if !matches!(delimiter, ',' | '\t') {
        return Err(DataError::new("only comma and tab delimiters are supported"));
    }
    let records = parse_records(input, delimiter)?;
    if records.is_empty() {
        return Err(DataError::new("input contains no header row"));
    }
    let headers = &records[0];
    if headers.is_empty() || headers.iter().any(|header| header.trim().is_empty()) {
        return Err(DataError::new("header names must not be empty"));
    }
    let mut columns = headers
        .iter()
        .map(|header| (header.clone(), Vec::<Option<String>>::new()))
        .collect::<Vec<_>>();
    for (record_index, record) in records.iter().enumerate().skip(1) {
        if record.len() != headers.len() {
            return Err(DataError::new(format!(
                "record {} has {} fields; expected {}",
                record_index + 1,
                record.len(),
                headers.len()
            )));
        }
        for (column, value) in columns.iter_mut().zip(record.iter()) {
            column.1.push(if is_missing_marker(value) {
                None
            } else {
                Some(value.clone())
            });
        }
    }

    let parsed_columns = columns
        .into_iter()
        .map(|(column_name, values)| {
            let numeric_values = values
                .iter()
                .map(|value| value.as_deref().map(|value| value.trim().parse::<f64>()).transpose())
                .collect::<Result<Vec<_>, _>>();
            match numeric_values {
                Ok(numbers) if numbers.iter().flatten().all(|number| number.is_finite()) => {
                    Ok(Column::numeric(column_name, numbers))
                }
                _ => Ok(Column::text(column_name, values)),
            }
        })
        .collect::<Result<Vec<_>, DataError>>()?;
    Dataset::new(id, name, parsed_columns)
}

fn is_missing_marker(value: &str) -> bool {
    value.is_empty() || matches!(value.trim(), "NA" | "NaN" | "N/A")
}

fn parse_records(input: &str, delimiter: char) -> Result<Vec<Vec<String>>, DataError> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut characters = input.chars().peekable();
    let mut inside_quotes = false;
    let mut after_quote = false;
    let mut record_has_content = false;

    while let Some(character) = characters.next() {
        if inside_quotes {
            match character {
                '"' if characters.peek() == Some(&'"') => {
                    characters.next();
                    field.push('"');
                }
                '"' => {
                    inside_quotes = false;
                    after_quote = true;
                }
                _ => field.push(character),
            }
            continue;
        }

        if after_quote {
            match character {
                character if character == delimiter => {
                    record.push(std::mem::take(&mut field));
                    after_quote = false;
                    record_has_content = true;
                }
                '\n' => {
                    record.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut record));
                    after_quote = false;
                    record_has_content = false;
                }
                '\r' => {
                    if characters.peek() == Some(&'\n') {
                        characters.next();
                    }
                    record.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut record));
                    after_quote = false;
                    record_has_content = false;
                }
                _ => return Err(DataError::new("unexpected character after a quoted CSV field")),
            }
            continue;
        }

        match character {
            '"' if field.is_empty() => inside_quotes = true,
            character if character == delimiter => {
                record.push(std::mem::take(&mut field));
                record_has_content = true;
            }
            '\n' => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
                record_has_content = false;
            }
            '\r' => {
                if characters.peek() == Some(&'\n') {
                    characters.next();
                }
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
                record_has_content = false;
            }
            _ => {
                field.push(character);
                record_has_content = true;
            }
        }
    }

    if inside_quotes {
        return Err(DataError::new("unterminated quoted CSV field"));
    }
    if record_has_content || after_quote || !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    Ok(records)
}

pub fn sample_catalog() -> [(&'static str, &'static str, &'static str); 4] {
    [
        (
            "sample.survey_likert_pls",
            "Survei Likert untuk PLS-SEM",
            "Likert survey for PLS-SEM",
        ),
        (
            "sample.panel_econ_did",
            "Panel ekonomi untuk DiD",
            "Economic panel for DiD",
        ),
        (
            "sample.timeseries_finance",
            "Deret waktu keuangan",
            "Financial time series",
        ),
        (
            "sample.clinical_experiment",
            "Eksperimen klinis",
            "Clinical experiment",
        ),
    ]
}

pub fn sample_dataset(sample_id: &str, dataset_id: impl Into<String>) -> Result<Dataset, DataError> {
    let dataset_id = dataset_id.into();
    let (name, columns) = match sample_id {
        "sample.survey_likert_pls" => (
            "Survei Likert untuk PLS-SEM",
            vec![
                Column::numeric("quality_1", numbers(&[4.0, 5.0, 3.0, 4.0, 5.0, 4.0, 3.0, 5.0])),
                Column::numeric("quality_2", numbers(&[4.0, 4.0, 3.0, 5.0, 4.0, 5.0, 3.0, 5.0])),
                Column::numeric("satisfaction_1", numbers(&[3.0, 5.0, 3.0, 4.0, 5.0, 4.0, 2.0, 5.0])),
                Column::numeric("satisfaction_2", numbers(&[4.0, 5.0, 2.0, 4.0, 5.0, 4.0, 3.0, 5.0])),
                Column::numeric("loyalty_1", numbers(&[3.0, 5.0, 3.0, 4.0, 5.0, 4.0, 3.0, 5.0])),
            ],
        ),
        "sample.panel_econ_did" => (
            "Panel ekonomi untuk DiD",
            vec![
                Column::numeric("unit", numbers(&[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0])),
                Column::numeric("time", numbers(&[1.0, 2.0, 3.0, 4.0, 1.0, 2.0, 3.0, 4.0, 1.0, 2.0, 3.0, 4.0])),
                Column::numeric("treated", numbers(&[1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0])),
                Column::numeric("post", numbers(&[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0])),
                Column::numeric("outcome", numbers(&[10.0, 11.0, 14.0, 15.0, 8.0, 9.0, 10.0, 11.0, 12.0, 12.5, 16.0, 16.5])),
            ],
        ),
        "sample.timeseries_finance" => (
            "Deret waktu keuangan",
            vec![
                Column::numeric("period", numbers(&(1..=12).map(|value| value as f64).collect::<Vec<_>>())),
                Column::numeric("return", numbers(&[0.012, -0.008, 0.005, -0.021, 0.018, -0.034, 0.029, -0.006, 0.011, -0.027, 0.024, -0.013])),
                Column::numeric("price", numbers(&[100.0, 99.2, 99.7, 97.6, 99.4, 96.0, 98.8, 98.2, 99.3, 96.6, 98.9, 97.6])),
            ],
        ),
        "sample.clinical_experiment" => (
            "Eksperimen klinis",
            vec![
                Column::numeric("treatment", numbers(&[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0])),
                Column::numeric("age", numbers(&[45.0, 52.0, 38.0, 61.0, 49.0, 55.0, 43.0, 58.0, 50.0, 47.0, 63.0, 40.0])),
                Column::numeric("outcome", numbers(&[28.0, 31.0, 25.0, 35.0, 21.0, 24.0, 19.0, 26.0, 32.0, 20.0, 37.0, 23.0])),
                Column::numeric("time_to_event", numbers(&[12.0, 9.0, 15.0, 7.0, 18.0, 16.0, 22.0, 11.0, 8.0, 20.0, 6.0, 17.0])),
                Column::numeric("event", numbers(&[1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0])),
            ],
        ),
        _ => return Err(DataError::new(format!("unknown sample dataset: {sample_id}"))),
    };
    Dataset::new(dataset_id, name, columns)
}

fn numbers(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

#[cfg(test)]
mod tests {
    use super::{parse_delimited, sample_catalog, sample_dataset, Column, Dataset};

    #[test]
    fn parses_csv_quotes_missing_values_and_numeric_columns() {
        let dataset = parse_delimited(
            "csv-1",
            "survey.csv",
            "name,score,note\r\n\"A, B\",4.5,\"said \"\"yes\"\"\"\r\nC,NA,\"two\nlines\"\r\n",
            ',',
        )
        .expect("valid CSV");
        assert_eq!(dataset.row_count(), 2);
        assert_eq!(dataset.column(0).map(|column| column.dtype()), Some("str"));
        assert_eq!(dataset.column(1).and_then(|column| column.numeric_values()).and_then(|values| values[1]), None);
        assert_eq!(dataset.column(2).and_then(|column| match &column.data {
            super::ColumnData::Text(values) => values.first().and_then(Option::as_deref),
            _ => None,
        }), Some("said \"yes\""));
    }

    #[test]
    fn revisions_are_monotone_across_mutation_undo_and_redo() {
        let mut dataset = Dataset::new("d", "data", vec![Column::numeric("x", vec![Some(1.0), Some(2.0)])])
            .expect("valid dataset");
        dataset.rename_column(0, "renamed").expect("rename");
        assert_eq!(dataset.revision(), 1);
        assert!(dataset.undo());
        assert_eq!(dataset.revision(), 2);
        assert_eq!(dataset.column(0).map(|column| column.name.as_str()), Some("x"));
        assert!(dataset.redo());
        assert_eq!(dataset.revision(), 3);
        assert_eq!(dataset.column(0).map(|column| column.name.as_str()), Some("renamed"));
    }

    #[test]
    fn undo_redo_restores_cell_values_and_new_edits_discard_the_redo_branch() {
        let mut dataset = Dataset::new("d", "data", vec![Column::numeric("x", vec![Some(1.0), Some(2.0)])])
            .expect("valid dataset");
        dataset.set_numeric_cell(0, 0, Some(10.0)).expect("edit cell");
        assert_eq!(dataset.column(0).and_then(|column| column.numeric_values()).and_then(|values| values[0]), Some(10.0));
        assert!(dataset.undo());
        assert_eq!(dataset.column(0).and_then(|column| column.numeric_values()).and_then(|values| values[0]), Some(1.0));
        assert!(dataset.redo());
        assert_eq!(dataset.column(0).and_then(|column| column.numeric_values()).and_then(|values| values[0]), Some(10.0));
        assert!(dataset.undo());

        dataset.set_numeric_cell(1, 0, Some(20.0)).expect("branch edit");
        assert!(!dataset.can_redo());
        assert_eq!(dataset.column(0).and_then(|column| column.numeric_values()).and_then(|values| values[1]), Some(20.0));
        assert!(dataset.undo());
        assert_eq!(dataset.column(0).and_then(|column| column.numeric_values()).and_then(|values| values[1]), Some(2.0));
        assert_eq!(dataset.revision(), 6);
    }

    #[test]
    fn sample_datasets_are_deterministic_and_complete() {
        assert_eq!(sample_catalog().len(), 4);
        let first = sample_dataset("sample.panel_econ_did", "one").expect("sample");
        let second = sample_dataset("sample.panel_econ_did", "two").expect("sample");
        assert_eq!(first.row_count(), second.row_count());
        assert_eq!(first.columns(), second.columns());
    }
}
