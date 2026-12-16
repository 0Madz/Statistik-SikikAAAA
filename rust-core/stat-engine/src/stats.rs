use crate::distribution::{student_t_two_sided_critical, student_t_two_sided_p};
use stat_data::Column;
use stat_linalg::{least_squares_qr, LinearAlgebraError, Matrix};

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptiveStats {
    pub n: usize,
    pub mean: Option<f64>,
    pub standard_deviation: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub median: Option<f64>,
    pub first_quartile: Option<f64>,
    pub third_quartile: Option<f64>,
    pub iqr: Option<f64>,
    pub skewness: Option<f64>,
    pub standard_error_skewness: Option<f64>,
    pub kurtosis_excess: Option<f64>,
    pub standard_error_kurtosis: Option<f64>,
    pub standard_error_mean: Option<f64>,
    pub confidence_interval_mean: Option<(f64, f64)>,
}

pub fn describe(values: &[Option<f64>]) -> DescriptiveStats {
    let mut sorted = values
        .iter()
        .flatten()
        .copied()
        .filter(|value| value.is_finite())
        .collect::<Vec<_>>();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    if n == 0 {
        return DescriptiveStats {
            n,
            mean: None,
            standard_deviation: None,
            minimum: None,
            maximum: None,
            median: None,
            first_quartile: None,
            third_quartile: None,
            iqr: None,
            skewness: None,
            standard_error_skewness: None,
            kurtosis_excess: None,
            standard_error_kurtosis: None,
            standard_error_mean: None,
            confidence_interval_mean: None,
        };
    }

    let mean = sorted.iter().sum::<f64>() / n as f64;
    let centered = sorted.iter().map(|value| value - mean).collect::<Vec<_>>();
    let sum2 = centered.iter().map(|value| value.powi(2)).sum::<f64>();
    let sum3 = centered.iter().map(|value| value.powi(3)).sum::<f64>();
    let sum4 = centered.iter().map(|value| value.powi(4)).sum::<f64>();
    let standard_deviation = (n > 1).then(|| (sum2 / (n - 1) as f64).sqrt());
    let (skewness, standard_error_skewness) = if n > 2 && sum2 > 0.0 {
        let n_f = n as f64;
        let adjusted = (n_f * (n_f - 1.0)).sqrt() / (n_f - 2.0) * sum3 / sum2.powf(1.5);
        let standard_error = (6.0 * n_f * (n_f - 1.0)
            / ((n_f - 2.0) * (n_f + 1.0) * (n_f + 3.0)))
            .sqrt();
        (Some(adjusted), Some(standard_error))
    } else {
        (None, None)
    };
    let (kurtosis_excess, standard_error_kurtosis) = if n > 3 && sum2 > 0.0 {
        let n_f = n as f64;
        let denominator = (n_f - 2.0) * (n_f - 3.0);
        let adjusted = n_f * (n_f + 1.0) * (n_f - 1.0) * sum4
            / (denominator * sum2.powi(2))
            - 3.0 * (n_f - 1.0).powi(2) / denominator;
        let standard_error = (24.0 * n_f * (n_f - 1.0).powi(2)
            / ((n_f - 3.0) * (n_f - 2.0) * (n_f + 3.0) * (n_f + 5.0)))
            .sqrt();
        (Some(adjusted), Some(standard_error))
    } else {
        (None, None)
    };
    let standard_error_mean = standard_deviation.map(|standard_deviation| standard_deviation / (n as f64).sqrt());
    let confidence_interval_mean = match (standard_deviation, n) {
        (Some(standard_deviation), n) if n > 1 => {
            let critical = student_t_two_sided_critical(0.05, n - 1);
            critical.map(|critical| {
                let margin = critical * standard_deviation / (n as f64).sqrt();
                (mean - margin, mean + margin)
            })
        }
        _ => None,
    };

    let median = quantile_sorted(&sorted, 0.5);
    let first_quartile = quantile_sorted(&sorted, 0.25);
    let third_quartile = quantile_sorted(&sorted, 0.75);
    DescriptiveStats {
        n,
        mean: Some(mean),
        standard_deviation,
        minimum: sorted.first().copied(),
        maximum: sorted.last().copied(),
        median,
        first_quartile,
        third_quartile,
        iqr: match (first_quartile, third_quartile) {
            (Some(first), Some(third)) => Some(third - first),
            _ => None,
        },
        skewness,
        standard_error_skewness,
        kurtosis_excess,
        standard_error_kurtosis,
        standard_error_mean,
        confidence_interval_mean,
    }
}

fn quantile_sorted(sorted: &[f64], probability: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let position = probability * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    let fraction = position - lower as f64;
    Some(sorted[lower] + fraction * (sorted[upper] - sorted[lower]))
}

#[derive(Clone, Debug, PartialEq)]
pub struct OlsStatistics {
    pub observations: usize,
    pub predictors: usize,
    pub degrees_of_freedom: usize,
    pub coefficients: Vec<f64>,
    pub standard_errors: Vec<Option<f64>>,
    pub t_statistics: Vec<Option<f64>>,
    pub p_values: Vec<Option<f64>>,
    pub confidence_intervals: Vec<Option<(f64, f64)>>,
    pub residual_sum_squares: f64,
    pub residual_standard_error: f64,
    pub r_squared: f64,
    pub adjusted_r_squared: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OlsError {
    NotEnoughObservations,
    SingularMatrix,
    ZeroVariance,
    InvalidInput,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CorrelationStatistics {
    pub observations: usize,
    pub coefficient: f64,
    pub p_value: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CorrelationError {
    NotEnoughObservations,
    ZeroVariance,
    InvalidInput,
}

pub fn pearson_correlation(
    x: &[Option<f64>],
    y: &[Option<f64>],
) -> Result<CorrelationStatistics, CorrelationError> {
    let pairs = complete_pairs(x, y)?;
    correlation_from_pairs(&pairs)
}

pub fn spearman_correlation(
    x: &[Option<f64>],
    y: &[Option<f64>],
) -> Result<CorrelationStatistics, CorrelationError> {
    let pairs = complete_pairs(x, y)?;
    if pairs.len() < 2 {
        return Err(CorrelationError::NotEnoughObservations);
    }
    let x_values = pairs.iter().map(|(value, _)| *value).collect::<Vec<_>>();
    let y_values = pairs.iter().map(|(_, value)| *value).collect::<Vec<_>>();
    let x_ranks = average_ranks(&x_values);
    let y_ranks = average_ranks(&y_values);
    let ranked_pairs = x_ranks
        .into_iter()
        .zip(y_ranks)
        .collect::<Vec<_>>();
    correlation_from_pairs(&ranked_pairs)
}

fn complete_pairs(
    x: &[Option<f64>],
    y: &[Option<f64>],
) -> Result<Vec<(f64, f64)>, CorrelationError> {
    if x.len() != y.len() {
        return Err(CorrelationError::InvalidInput);
    }
    Ok(x.iter()
        .zip(y)
        .filter_map(|(left, right)| match (left, right) {
            (Some(left), Some(right)) if left.is_finite() && right.is_finite() => Some((*left, *right)),
            _ => None,
        })
        .collect())
}

fn correlation_from_pairs(
    pairs: &[(f64, f64)],
) -> Result<CorrelationStatistics, CorrelationError> {
    let n = pairs.len();
    if n < 2 {
        return Err(CorrelationError::NotEnoughObservations);
    }
    let x_scale = pairs.iter().map(|(value, _)| value.abs()).fold(0.0_f64, f64::max);
    let y_scale = pairs.iter().map(|(_, value)| value.abs()).fold(0.0_f64, f64::max);
    if x_scale == 0.0 || y_scale == 0.0 {
        return Err(CorrelationError::ZeroVariance);
    }
    let scaled_x = pairs.iter().map(|(value, _)| value / x_scale).collect::<Vec<_>>();
    let scaled_y = pairs.iter().map(|(_, value)| value / y_scale).collect::<Vec<_>>();
    let mean_x = scaled_x.iter().sum::<f64>() / n as f64;
    let mean_y = scaled_y.iter().sum::<f64>() / n as f64;
    let sum_xx = scaled_x.iter().map(|value| (value - mean_x).powi(2)).sum::<f64>();
    let sum_yy = scaled_y.iter().map(|value| (value - mean_y).powi(2)).sum::<f64>();
    if sum_xx <= 0.0 || sum_yy <= 0.0 || !sum_xx.is_finite() || !sum_yy.is_finite() {
        return Err(CorrelationError::ZeroVariance);
    }
    let sum_xy = scaled_x
        .iter()
        .zip(&scaled_y)
        .map(|(left, right)| (left - mean_x) * (right - mean_y))
        .sum::<f64>();
    let coefficient = (sum_xy / (sum_xx * sum_yy).sqrt()).clamp(-1.0, 1.0);
    let p_value = if n <= 2 {
        None
    } else if coefficient.abs() >= 1.0 {
        Some(0.0)
    } else {
        let degrees_of_freedom = n - 2;
        let t_statistic = coefficient.abs()
            * (degrees_of_freedom as f64 / (1.0 - coefficient.powi(2))).sqrt();
        student_t_two_sided_p(t_statistic, degrees_of_freedom)
    };
    Ok(CorrelationStatistics { observations: n, coefficient, p_value })
}

fn average_ranks(values: &[f64]) -> Vec<f64> {
    let mut order = (0..values.len()).collect::<Vec<_>>();
    order.sort_by(|left, right| values[*left].total_cmp(&values[*right]));
    let mut ranks = vec![0.0; values.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start + 1;
        while end < order.len() && values[order[start]] == values[order[end]] {
            end += 1;
        }
        let average_rank = ((start + 1 + end) as f64) / 2.0;
        for index in start..end {
            ranks[order[index]] = average_rank;
        }
        start = end;
    }
    ranks
}

pub fn fit_ols(y: &[f64], design_rows: &[Vec<f64>]) -> Result<OlsStatistics, OlsError> {
    fit_ols_with_r_squared(y, design_rows, true)
}

/// Fit OLS without an intercept and use the uncentered total sum of squares,
/// matching the conventional uncentered R-squared definition for that model.
pub fn fit_ols_no_intercept(y: &[f64], design_rows: &[Vec<f64>]) -> Result<OlsStatistics, OlsError> {
    fit_ols_with_r_squared(y, design_rows, false)
}

fn fit_ols_with_r_squared(
    y: &[f64],
    design_rows: &[Vec<f64>],
    centered_total_sum_squares: bool,
) -> Result<OlsStatistics, OlsError> {
    if y.len() != design_rows.len() || y.is_empty() || design_rows.is_empty() {
        return Err(OlsError::InvalidInput);
    }
    let columns = design_rows.first().map_or(0, Vec::len);
    if columns == 0 || design_rows.iter().any(|row| row.len() != columns) {
        return Err(OlsError::InvalidInput);
    }
    if y.iter().any(|value| !value.is_finite()) || design_rows.iter().flatten().any(|value| !value.is_finite()) {
        return Err(OlsError::InvalidInput);
    }
    if y.len() <= columns {
        return Err(OlsError::NotEnoughObservations);
    }

    let design = Matrix::from_rows(design_rows).map_err(map_linalg_error)?;
    let fit = least_squares_qr(&design, y).map_err(map_linalg_error)?;
    let degrees_of_freedom = y.len() - columns;
    let total_sum_squares = if centered_total_sum_squares {
        let y_mean = y.iter().sum::<f64>() / y.len() as f64;
        y.iter().map(|value| (value - y_mean).powi(2)).sum::<f64>()
    } else {
        y.iter().map(|value| value.powi(2)).sum::<f64>()
    };
    if !total_sum_squares.is_finite() || total_sum_squares <= 0.0 {
        return Err(OlsError::ZeroVariance);
    }
    let r_squared = 1.0 - fit.sum_squared_errors / total_sum_squares;
    let total_degrees_of_freedom = if centered_total_sum_squares { y.len() - 1 } else { y.len() };
    let adjusted_r_squared = 1.0
        - (1.0 - r_squared) * total_degrees_of_freedom as f64 / degrees_of_freedom as f64;
    let residual_variance = fit.sum_squared_errors / degrees_of_freedom as f64;
    let residual_standard_error = residual_variance.sqrt();
    let critical = student_t_two_sided_critical(0.05, degrees_of_freedom);

    let mut standard_errors = Vec::with_capacity(columns);
    let mut t_statistics = Vec::with_capacity(columns);
    let mut p_values = Vec::with_capacity(columns);
    let mut confidence_intervals = Vec::with_capacity(columns);
    for index in 0..columns {
        let variance = residual_variance * fit.covariance_diagonal_unscaled[index];
        let standard_error = (variance >= 0.0 && variance.is_finite()).then(|| variance.sqrt());
        let t_statistic = standard_error.and_then(|se| {
            (se > 0.0).then(|| fit.coefficients[index] / se)
        });
        let p_value = t_statistic.and_then(|statistic| student_t_two_sided_p(statistic, degrees_of_freedom));
        let confidence_interval = match (standard_error, critical) {
            (Some(se), Some(critical)) => {
                let margin = critical * se;
                Some((fit.coefficients[index] - margin, fit.coefficients[index] + margin))
            }
            _ => None,
        };
        standard_errors.push(standard_error);
        t_statistics.push(t_statistic);
        p_values.push(p_value);
        confidence_intervals.push(confidence_interval);
    }

    Ok(OlsStatistics {
        observations: y.len(),
        predictors: columns,
        degrees_of_freedom,
        coefficients: fit.coefficients,
        standard_errors,
        t_statistics,
        p_values,
        confidence_intervals,
        residual_sum_squares: fit.sum_squared_errors,
        residual_standard_error,
        r_squared,
        adjusted_r_squared,
    })
}

fn map_linalg_error(error: LinearAlgebraError) -> OlsError {
    match error {
        LinearAlgebraError::RankDeficient { .. } => OlsError::SingularMatrix,
        LinearAlgebraError::NotEnoughObservations { .. } => OlsError::NotEnoughObservations,
        LinearAlgebraError::InvalidShape
        | LinearAlgebraError::DimensionMismatch
        | LinearAlgebraError::NonFiniteInput => OlsError::InvalidInput,
    }
}

pub fn column_numeric_values(column: &Column) -> Option<&[Option<f64>]> {
    column.numeric_values()
}

#[cfg(test)]
mod tests {
    use super::{
        describe, fit_ols, fit_ols_no_intercept, pearson_correlation, spearman_correlation,
        CorrelationError, OlsError,
    };

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!((actual - expected).abs() <= tolerance, "{actual} != {expected}");
    }

    #[test]
    fn descriptive_statistics_match_hand_calculated_example() {
        let stats = describe(&[Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0)]);
        assert_eq!(stats.n, 5);
        close(stats.mean.expect("mean"), 3.0, 1e-14);
        close(stats.standard_deviation.expect("sd"), 1.581_138_830_084_189_8, 1e-14);
        close(stats.median.expect("median"), 3.0, 1e-14);
        close(stats.first_quartile.expect("q1"), 2.0, 1e-14);
        close(stats.third_quartile.expect("q3"), 4.0, 1e-14);
        close(stats.skewness.expect("skewness"), 0.0, 1e-14);
        close(stats.kurtosis_excess.expect("kurtosis"), -1.2, 1e-12);
        let interval = stats.confidence_interval_mean.expect("95% t interval");
        close(interval.0, 1.036_756_838_522_439, 1e-9);
        close(interval.1, 4.963_243_161_477_561, 1e-9);
    }

    #[test]
    fn ignores_missing_and_non_finite_values_without_panicking() {
        let stats = describe(&[None, Some(f64::NAN), Some(f64::INFINITY)]);
        assert_eq!(stats.n, 0);
        assert_eq!(stats.mean, None);
        assert!(describe(&[None, Some(2.0)]).confidence_interval_mean.is_none());
    }

    #[test]
    fn pearson_and_spearman_handle_ties_pairwise_missing_and_unit_changes() {
        let x = [Some(1e-9), Some(2e-9), Some(2e-9), Some(4e-9), None];
        let y = [Some(10.0), Some(20.0), Some(20.0), Some(40.0), Some(50.0)];
        let pearson = pearson_correlation(&x, &y).expect("perfect linear association");
        assert_eq!(pearson.observations, 4);
        close(pearson.coefficient, 1.0, 1e-12);
        assert_eq!(pearson.p_value, Some(0.0));

        let spearman = spearman_correlation(&x, &y).expect("perfect monotonic association with ties");
        assert_eq!(spearman.observations, 4);
        close(spearman.coefficient, 1.0, 1e-12);
        assert_eq!(spearman.p_value, Some(0.0));
        assert_eq!(
            pearson_correlation(&[Some(1.0), Some(1.0)], &[Some(1.0), Some(2.0)]),
            Err(CorrelationError::ZeroVariance)
        );
    }

    #[test]
    fn no_intercept_ols_uses_uncentered_r_squared_for_constant_nonzero_response() {
        let design = vec![vec![1.0], vec![1.0], vec![1.0], vec![1.0]];
        let fit = fit_ols_no_intercept(&[2.0, 2.0, 2.0, 2.0], &design)
            .expect("nonzero response has a defined uncentered total sum of squares");
        close(fit.coefficients[0], 2.0, 1e-12);
        close(fit.r_squared, 1.0, 1e-12);
        close(fit.adjusted_r_squared, 1.0, 1e-12);
    }

    #[test]
    fn ols_recovers_exact_coefficients_and_flags_singularity() {
        let design = vec![
            vec![1.0, 0.0],
            vec![1.0, 1.0],
            vec![1.0, 2.0],
            vec![1.0, 3.0],
            vec![1.0, 4.0],
        ];
        let result = fit_ols(&[2.0, 5.0, 8.0, 11.0, 14.0], &design).expect("OLS fit");
        close(result.coefficients[0], 2.0, 1e-12);
        close(result.coefficients[1], 3.0, 1e-12);
        close(result.r_squared, 1.0, 1e-12);

        let singular = vec![vec![1.0, 1.0], vec![1.0, 2.0], vec![1.0, 3.0], vec![1.0, 4.0]];
        assert_eq!(fit_ols(&[1.0, 2.0, 3.0, 4.0], &singular), Err(OlsError::SingularMatrix));
    }
}
