/// Two-sided Student-t p-value for a finite statistic and positive degrees
/// of freedom. The regularized incomplete beta implementation is local so the
/// offline numerical core does not silently substitute a normal approximation.
pub fn student_t_two_sided_p(statistic: f64, degrees_of_freedom: usize) -> Option<f64> {
    if !statistic.is_finite() || degrees_of_freedom == 0 {
        return None;
    }
    let df = degrees_of_freedom as f64;
    let x = df / (df + statistic * statistic);
    regularized_incomplete_beta(x, df / 2.0, 0.5).map(|value| value.clamp(0.0, 1.0))
}

/// Quantile t_(1-alpha/2, df), found by monotone bisection of the t tail.
pub fn student_t_two_sided_critical(alpha: f64, degrees_of_freedom: usize) -> Option<f64> {
    if !alpha.is_finite() || !(0.0 < alpha && alpha < 1.0) || degrees_of_freedom == 0 {
        return None;
    }
    let mut lower = 0.0;
    let mut upper = 1.0;
    while student_t_two_sided_p(upper, degrees_of_freedom)? > alpha {
        upper *= 2.0;
        if !upper.is_finite() || upper > 1e16 {
            return None;
        }
    }
    for _ in 0..120 {
        let middle = lower + (upper - lower) / 2.0;
        if student_t_two_sided_p(middle, degrees_of_freedom)? > alpha {
            lower = middle;
        } else {
            upper = middle;
        }
    }
    Some(lower + (upper - lower) / 2.0)
}

fn regularized_incomplete_beta(x: f64, a: f64, b: f64) -> Option<f64> {
    if !(0.0..=1.0).contains(&x) || a <= 0.0 || b <= 0.0 {
        return None;
    }
    if x == 0.0 {
        return Some(0.0);
    }
    if x == 1.0 {
        return Some(1.0);
    }
    let log_beta_factor = log_gamma(a + b)? - log_gamma(a)? - log_gamma(b)?
        + a * x.ln()
        + b * (-x).ln_1p();
    let beta_factor = log_beta_factor.exp();
    let result = if x < (a + 1.0) / (a + b + 2.0) {
        beta_factor * beta_continued_fraction(a, b, x)? / a
    } else {
        1.0 - beta_factor * beta_continued_fraction(b, a, 1.0 - x)? / b
    };
    if result.is_finite() {
        Some(result.clamp(0.0, 1.0))
    } else {
        None
    }
}

fn beta_continued_fraction(a: f64, b: f64, x: f64) -> Option<f64> {
    const MAX_ITERATIONS: usize = 20_000;
    const EPSILON: f64 = 3.0e-14;
    const TINY: f64 = 1.0e-300;

    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut result = d;

    for iteration in 1..=MAX_ITERATIONS {
        let iteration_f = iteration as f64;
        let even_step = iteration_f * (b - iteration_f) * x
            / ((qam + 2.0 * iteration_f) * (a + 2.0 * iteration_f));
        result = apply_fraction_step(result, &mut c, &mut d, even_step, TINY)?;

        let odd_step = -(a + iteration_f) * (qab + iteration_f) * x
            / ((a + 2.0 * iteration_f) * (qap + 2.0 * iteration_f));
        let before_odd_step = result;
        result = apply_fraction_step(result, &mut c, &mut d, odd_step, TINY)?;
        if (result / before_odd_step - 1.0).abs() < EPSILON {
            return result.is_finite().then_some(result);
        }
    }
    None
}

fn apply_fraction_step(
    current: f64,
    c: &mut f64,
    d: &mut f64,
    coefficient: f64,
    tiny: f64,
) -> Option<f64> {
    *d = 1.0 + coefficient * *d;
    if d.abs() < tiny {
        *d = tiny;
    }
    *c = 1.0 + coefficient / *c;
    if c.abs() < tiny {
        *c = tiny;
    }
    *d = 1.0 / *d;
    let next = current * *d * *c;
    next.is_finite().then_some(next)
}

fn log_gamma(value: f64) -> Option<f64> {
    const COEFFICIENTS: [f64; 8] = [
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    if value < 0.5 {
        return Some(std::f64::consts::PI.ln() - (std::f64::consts::PI * value).sin().ln() - log_gamma(1.0 - value)?);
    }

    let shifted = value - 1.0;
    let mut series = 0.999_999_999_999_809_9;
    for (index, coefficient) in COEFFICIENTS.iter().enumerate() {
        series += coefficient / (shifted + index as f64 + 1.0);
    }
    let t = shifted + 7.5;
    let result = 0.918_938_533_204_672_7 + (shifted + 0.5) * t.ln() - t + series.ln();
    result.is_finite().then_some(result)
}

#[cfg(test)]
mod tests {
    use super::{student_t_two_sided_critical, student_t_two_sided_p};

    #[test]
    fn matches_published_student_t_reference_values() {
        let t_df_one = student_t_two_sided_critical(0.05, 1).expect("valid quantile");
        let t_df_two = student_t_two_sided_critical(0.05, 2).expect("valid quantile");
        let t_df_thirty = student_t_two_sided_critical(0.05, 30).expect("valid quantile");
        assert!((t_df_one - 12.706_204_736).abs() < 1e-6);
        assert!((t_df_two - 4.302_652_73).abs() < 1e-6);
        assert!((t_df_thirty - 2.042_272_456).abs() < 1e-6);
        assert!((student_t_two_sided_p(2.0, 1).expect("valid p") - 0.295_167_235_3).abs() < 1e-9);
    }
}
