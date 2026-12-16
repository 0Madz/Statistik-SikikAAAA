use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum LinearAlgebraError {
    InvalidShape,
    DimensionMismatch,
    NonFiniteInput,
    NotEnoughObservations { rows: usize, columns: usize },
    RankDeficient { column: usize },
}

impl fmt::Display for LinearAlgebraError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidShape => write!(formatter, "matrix dimensions must be non-zero and match the data"),
            Self::DimensionMismatch => write!(formatter, "matrix and vector dimensions do not match"),
            Self::NonFiniteInput => write!(formatter, "matrix and vector inputs must be finite"),
            Self::NotEnoughObservations { rows, columns } => {
                write!(formatter, "{rows} observations cannot identify {columns} coefficients")
            }
            Self::RankDeficient { column } => write!(formatter, "design matrix is rank-deficient near column {column}"),
        }
    }
}

impl Error for LinearAlgebraError {}

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    rows: usize,
    columns: usize,
    data: Vec<f64>,
}

impl Matrix {
    pub fn new(rows: usize, columns: usize, data: Vec<f64>) -> Result<Self, LinearAlgebraError> {
        if rows == 0 || columns == 0 || rows.checked_mul(columns) != Some(data.len()) {
            return Err(LinearAlgebraError::InvalidShape);
        }
        if data.iter().any(|value| !value.is_finite()) {
            return Err(LinearAlgebraError::NonFiniteInput);
        }
        Ok(Self { rows, columns, data })
    }

    pub fn from_rows(rows: &[Vec<f64>]) -> Result<Self, LinearAlgebraError> {
        let first = rows.first().ok_or(LinearAlgebraError::InvalidShape)?;
        let columns = first.len();
        if columns == 0 || rows.iter().any(|row| row.len() != columns) {
            return Err(LinearAlgebraError::InvalidShape);
        }
        let data = rows.iter().flat_map(|row| row.iter().copied()).collect();
        Self::new(rows.len(), columns, data)
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn get(&self, row: usize, column: usize) -> f64 {
        self.data[row * self.columns + column]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeastSquares {
    pub coefficients: Vec<f64>,
    pub fitted_values: Vec<f64>,
    pub residuals: Vec<f64>,
    pub sum_squared_errors: f64,
    pub covariance_diagonal_unscaled: Vec<f64>,
    pub rank: usize,
}

/// Solve a full-column-rank least-squares problem with Householder QR.
///
/// The routine deliberately reports rank deficiency instead of silently
/// returning a generalized-inverse solution. The caller owns the user-facing
/// `E_SINGULAR_MATRIX` mapping and any remediation suggestion.
pub fn least_squares_qr(x: &Matrix, y: &[f64]) -> Result<LeastSquares, LinearAlgebraError> {
    let rows = x.rows;
    let columns = x.columns;
    if y.len() != rows {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if y.iter().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::NonFiniteInput);
    }
    if rows < columns {
        return Err(LinearAlgebraError::NotEnoughObservations { rows, columns });
    }

    let mut a = x.data.clone();
    let mut qty = y.to_vec();
    // Rank decisions are relative to each original column's own scale. A
    // matrix-wide threshold would incorrectly reject a well-identified
    // small-scale column merely because another predictor uses large units.
    let rank_tolerances = (0..columns)
        .map(|column| {
            let column_norm = stable_norm((0..rows).map(|row| x.get(row, column)));
            f64::EPSILON * rows.max(columns) as f64 * column_norm.max(f64::MIN_POSITIVE)
        })
        .collect::<Vec<_>>();

    for pivot in 0..columns {
        let norm = stable_norm((pivot..rows).map(|row| a[row * columns + pivot]));
        if !norm.is_finite() || norm <= rank_tolerances[pivot] {
            return Err(LinearAlgebraError::RankDeficient { column: pivot });
        }

        let leading = a[pivot * columns + pivot];
        let alpha = if leading >= 0.0 { -norm } else { norm };
        let mut reflector = Vec::with_capacity(rows - pivot);
        reflector.push(leading - alpha);
        for row in (pivot + 1)..rows {
            reflector.push(a[row * columns + pivot]);
        }
        let reflector_norm_squared = reflector.iter().map(|value| value * value).sum::<f64>();
        if !reflector_norm_squared.is_finite() || reflector_norm_squared == 0.0 {
            return Err(LinearAlgebraError::RankDeficient { column: pivot });
        }
        let multiplier = 2.0 / reflector_norm_squared;

        for column in pivot..columns {
            let dot = reflector
                .iter()
                .enumerate()
                .map(|(offset, value)| value * a[(pivot + offset) * columns + column])
                .sum::<f64>();
            let adjustment = multiplier * dot;
            for (offset, value) in reflector.iter().enumerate() {
                let index = (pivot + offset) * columns + column;
                a[index] -= adjustment * value;
            }
        }

        let dot_y = reflector
            .iter()
            .enumerate()
            .map(|(offset, value)| value * qty[pivot + offset])
            .sum::<f64>();
        let adjustment_y = multiplier * dot_y;
        for (offset, value) in reflector.iter().enumerate() {
            qty[pivot + offset] -= adjustment_y * value;
        }

        // Remove round-off below the diagonal so subsequent triangular solves
        // use an explicitly upper-triangular R factor.
        a[pivot * columns + pivot] = alpha;
        for row in (pivot + 1)..rows {
            a[row * columns + pivot] = 0.0;
        }
    }

    let mut coefficients = vec![0.0; columns];
    for row in (0..columns).rev() {
        let diagonal = a[row * columns + row];
        if !diagonal.is_finite() || diagonal.abs() <= rank_tolerances[row] {
            return Err(LinearAlgebraError::RankDeficient { column: row });
        }
        let upper_sum = ((row + 1)..columns)
            .map(|column| a[row * columns + column] * coefficients[column])
            .sum::<f64>();
        coefficients[row] = (qty[row] - upper_sum) / diagonal;
    }

    let mut inverse_r = vec![0.0; columns * columns];
    for right_hand_side in 0..columns {
        for row in (0..columns).rev() {
            let identity_value = if row == right_hand_side { 1.0 } else { 0.0 };
            let upper_sum = ((row + 1)..columns)
                .map(|column| a[row * columns + column] * inverse_r[column * columns + right_hand_side])
                .sum::<f64>();
            inverse_r[row * columns + right_hand_side] =
                (identity_value - upper_sum) / a[row * columns + row];
        }
    }
    let covariance_diagonal_unscaled = (0..columns)
        .map(|row| {
            (0..columns)
                .map(|column| inverse_r[row * columns + column].powi(2))
                .sum::<f64>()
        })
        .collect::<Vec<_>>();

    let fitted_values = (0..rows)
        .map(|row| {
            (0..columns)
                .map(|column| x.get(row, column) * coefficients[column])
                .sum::<f64>()
        })
        .collect::<Vec<_>>();
    let residuals = y
        .iter()
        .zip(fitted_values.iter())
        .map(|(observed, fitted)| observed - fitted)
        .collect::<Vec<_>>();
    let residual_norm = stable_norm(residuals.iter().copied());
    let sum_squared_errors = residual_norm * residual_norm;
    if !sum_squared_errors.is_finite() || coefficients.iter().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::NonFiniteInput);
    }

    Ok(LeastSquares {
        coefficients,
        fitted_values,
        residuals,
        sum_squared_errors,
        covariance_diagonal_unscaled,
        rank: columns,
    })
}

fn stable_norm(values: impl Iterator<Item = f64>) -> f64 {
    let mut scale = 0.0_f64;
    let mut sum_squares = 1.0_f64;
    for value in values {
        let absolute = value.abs();
        if absolute == 0.0 {
            continue;
        }
        if scale < absolute {
            let ratio = scale / absolute;
            sum_squares = 1.0 + sum_squares * ratio * ratio;
            scale = absolute;
        } else {
            let ratio = absolute / scale;
            sum_squares += ratio * ratio;
        }
    }
    if scale == 0.0 { 0.0 } else { scale * sum_squares.sqrt() }
}

#[cfg(test)]
mod tests {
    use super::{least_squares_qr, LinearAlgebraError, Matrix};

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!((actual - expected).abs() <= tolerance, "{actual} != {expected}");
    }

    #[test]
    fn solves_exact_linear_system_and_reports_covariance_diagonal() {
        let x = Matrix::from_rows(&[
            vec![1.0, 0.0],
            vec![1.0, 1.0],
            vec![1.0, 2.0],
            vec![1.0, 3.0],
        ])
        .expect("valid design matrix");
        let result = least_squares_qr(&x, &[2.0, 5.0, 8.0, 11.0]).expect("full rank");
        close(result.coefficients[0], 2.0, 1e-12);
        close(result.coefficients[1], 3.0, 1e-12);
        close(result.sum_squared_errors, 0.0, 1e-24);
        assert_eq!(result.rank, 2);
        assert!(result.covariance_diagonal_unscaled.iter().all(|value| *value > 0.0));
    }

    #[test]
    fn rejects_collinear_columns() {
        let x = Matrix::from_rows(&[
            vec![1.0, 2.0],
            vec![2.0, 4.0],
            vec![3.0, 6.0],
        ])
        .expect("valid dimensions");
        assert!(matches!(
            least_squares_qr(&x, &[1.0, 2.0, 3.0]),
            Err(LinearAlgebraError::RankDeficient { .. })
        ));
    }

    #[test]
    fn rejects_n_less_than_p_and_non_finite_values() {
        let short = Matrix::from_rows(&[vec![1.0, 1.0]]).expect("valid matrix");
        assert!(matches!(
            least_squares_qr(&short, &[1.0]),
            Err(LinearAlgebraError::NotEnoughObservations { .. })
        ));
        assert!(matches!(
            Matrix::new(1, 1, vec![f64::NAN]),
            Err(LinearAlgebraError::NonFiniteInput)
        ));
    }

    #[test]
    fn rank_check_is_invariant_to_predictor_units() {
        let x = Matrix::from_rows(&[
            vec![1e-9, 0.0],
            vec![1e-9, 1e9],
            vec![1e-9, 2e9],
            vec![1e-9, 3e9],
        ])
        .expect("mixed-scale design matrix");
        let result = least_squares_qr(&x, &[2e-9, 2e-9, 2e-9, 2e-9])
            .expect("independent columns with different units remain identifiable");
        close(result.coefficients[0], 2.0, 1e-10);
        close(result.coefficients[1], 0.0, 1e-12);
    }

    #[test]
    fn handles_small_and_large_scales() {
        for scale in [1e-9, 1e9] {
            let x = Matrix::from_rows(&[
                vec![scale, 0.0],
                vec![scale, scale],
                vec![scale, 2.0 * scale],
                vec![scale, 3.0 * scale],
            ])
            .expect("scaled design matrix");
            let y = [2.0, 5.0, 8.0, 11.0]
                .iter()
                .map(|value| value * scale)
                .collect::<Vec<_>>();
            let result = least_squares_qr(&x, &y).expect("scaled full-rank design");
            close(result.coefficients[0], 2.0, 1e-6);
            close(result.coefficients[1], 3.0, 1e-6);
        }
    }
}
