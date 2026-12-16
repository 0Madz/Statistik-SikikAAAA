use stat_data::json::JsonValue;

const METHOD_IDS: &str = r#"
general.descriptives.summary
general.descriptives.explore
general.crosstabs.association
general.assumptions.shapiro_wilk
general.assumptions.ks_lilliefors
general.assumptions.levene
general.assumptions.bartlett
general.ttest.one_sample
general.ttest.independent
general.ttest.paired
general.anova.oneway
general.anova.twoway
general.anova.ancova
general.anova.manova
general.posthoc.tukey
general.posthoc.bonferroni
general.posthoc.games_howell
general.nonpar.mann_whitney
general.nonpar.wilcoxon
general.nonpar.kruskal_wallis
general.nonpar.friedman
general.corr.pearson
general.corr.spearman
general.corr.kendall_tau_b
general.corr.partial
general.reliability.cronbach_alpha
general.reliability.mcdonald_omega
general.dimred.efa
general.dimred.pca
general.cluster.kmeans
general.cluster.hierarchical
general.discriminant.lda
general.reg.ols
general.reg.logit_binary
general.reg.logit_multinomial
general.reg.ordinal
general.glm.poisson
general.glm.negbin
general.mixed.lmm
general.survival.kaplan_meier
general.survival.cox
general.diag.roc_auc
econ.ts.unitroot_adf
econ.ts.unitroot_pp
econ.ts.unitroot_kpss
econ.ts.unitroot_zivot_andrews
econ.ts.filter_hp
econ.ts.stl
econ.ts.lag_selection
econ.ts.arima
econ.ts.sarimax
econ.ts.ardl_bounds
econ.ts.coint_engle_granger
econ.ts.coint_johansen
econ.ts.var
econ.ts.svar
econ.ts.vecm
econ.ts.granger
econ.ts.garch
econ.ts.egarch
econ.ts.gjr_garch
econ.ts.forecast_eval
econ.diag.breusch_godfrey
econ.diag.arch_lm
econ.diag.jarque_bera
econ.diag.chow
econ.diag.quandt_andrews
econ.diag.bai_perron
econ.diag.cusum
econ.diag.cusumsq
econ.panel.pooled_ols
econ.panel.fixed_effects
econ.panel.random_effects
econ.panel.first_difference
econ.panel.specification_tests
econ.panel.hdfe
econ.panel.iv_2sls
econ.panel.gmm_ab_diff
econ.panel.gmm_ab_sys
econ.micro.margins
econ.micro.tobit
econ.micro.heckman_two_step
econ.micro.quantile_regression
econ.post.wald_test
econ.post.lincom
econ.post.nlcom
causal.did.callaway_santanna
causal.did.sun_abraham
causal.did.imputation_borusyak
causal.did.lp_did
causal.did.honest_did
causal.did.event_study
causal.sdid.synthetic_did
causal.matching.psm
causal.matching.aipw
causal.rdd.sharp
causal.rdd.fuzzy
causal.dml.dml
sem.pls.pls_sem
sem.pls.plsc
sem.pls.bootstrap
sem.pls.mediation
sem.pls.moderation
sem.pls.quadratic
sem.pls.higher_order
sem.pls.mga
sem.pls.micom
sem.pls.fimix
sem.pls.copula_endogeneity
sem.pls.plspredict
sem.pls.cvpat
sem.pls.ipma
sem.pls.nca
sem.eval.htmt
sem.eval.fornell_larcker
sem.eval.blindfolding_q2
sem.cb.cbsem_ml
sem.cb.cbsem_mlm
script.run.stata
script.run.spss
script.run.eviews
"#;

pub fn all_method_ids() -> impl Iterator<Item = &'static str> {
    METHOD_IDS.split_ascii_whitespace()
}

pub fn is_known_method(method_id: &str) -> bool {
    all_method_ids().any(|candidate| candidate == method_id)
}

pub fn is_implemented_method(method_id: &str) -> bool {
    matches!(
        method_id,
        "general.descriptives.summary"
            | "general.reg.ols"
            | "general.corr.pearson"
            | "general.corr.spearman"
    )
}

pub fn implemented_method_ids() -> Vec<&'static str> {
    all_method_ids().filter(|method_id| is_implemented_method(method_id)).collect()
}

pub fn planned_method_ids() -> Vec<&'static str> {
    all_method_ids().filter(|method_id| !is_implemented_method(method_id)).collect()
}

pub fn method_catalog_json() -> JsonValue {
    let methods = all_method_ids().map(method_metadata).collect::<Vec<_>>();
    let mut catalog = JsonValue::object();
    catalog.insert("contract", JsonValue::from("1.0"));
    catalog.insert("methods", JsonValue::Array(methods));
    catalog
}

fn method_metadata(method_id: &str) -> JsonValue {
    let parts = method_id.split('.').collect::<Vec<_>>();
    let tier = parts.first().copied().unwrap_or("general");
    let family = parts.get(1).copied().unwrap_or("other");
    let display = humanize(parts.last().copied().unwrap_or(method_id));
    let implemented = is_implemented_method(method_id);
    let status = if implemented { "implemented" } else { "planned" };

    let (title_id, title_en, description_id, description_en) = match method_id {
        "general.descriptives.summary" => (
            "Deskriptif ringkas",
            "Summary descriptives",
            "Ringkasan deskriptif dengan statistik sebaran, bentuk distribusi, dan interval kepercayaan mean.",
            "Descriptive summary with spread, distribution-shape statistics, and a confidence interval for the mean.",
        ),
        "general.reg.ols" => (
            "Regresi kuadrat terkecil biasa",
            "Ordinary least squares regression",
            "OLS dengan QR Householder, galat baku konvensional, uji t, dan interval kepercayaan.",
            "OLS using Householder QR, conventional standard errors, t tests, and confidence intervals.",
        ),
        "general.corr.pearson" => (
            "Korelasi Pearson",
            "Pearson correlation",
            "Korelasi Pearson dengan penghapusan berpasangan dan uji t dua sisi.",
            "Pearson correlation with pairwise deletion and a two-sided t test.",
        ),
        "general.corr.spearman" => (
            "Korelasi peringkat Spearman",
            "Spearman rank correlation",
            "Korelasi peringkat Spearman menggunakan average ranks untuk nilai seri.",
            "Spearman rank correlation using average ranks for tied values.",
        ),
        _ => (
            "Metode statistik",
            "Statistical method",
            "Metode ini belum diimplementasikan; permintaan akan mengembalikan E_METHOD_NOT_IMPLEMENTED.",
            "This method is not implemented yet; requests return E_METHOD_NOT_IMPLEMENTED.",
        ),
    };

    let mut method = JsonValue::object();
    method.insert("id", JsonValue::from(method_id));
    method.insert("tier", JsonValue::from(tier));
    method.insert("family", JsonValue::from(family));
    let title_id = if implemented {
        title_id.to_owned()
    } else {
        format!("Segera hadir: {display}")
    };
    let title_en = if implemented {
        title_en.to_owned()
    } else {
        format!("Coming soon: {display}")
    };
    method.insert("title_id", JsonValue::from(title_id));
    method.insert("title_en", JsonValue::from(title_en));
    method.insert("description_id", JsonValue::from(description_id));
    method.insert("description_en", JsonValue::from(description_en));
    method.insert("status", JsonValue::from(status));
    method.insert(
        "profiles_supported",
        JsonValue::Array(
            ["neutral", "spss", "stata", "eviews", "smartpls"]
                .iter()
                .map(|profile| JsonValue::from(*profile))
                .collect(),
        ),
    );
    method.insert("slots", method_slots(method_id));
    method.insert("options", method_options(method_id));
    method.insert("references", JsonValue::Array(Vec::new()));
    method.insert("supports_canvas", JsonValue::Bool(tier == "sem"));
    method
}

fn method_slots(method_id: &str) -> JsonValue {
    let slots = match method_id {
        "general.descriptives.summary" => vec![slot(
            "variables",
            "Variabel",
            "Variables",
            (1, 64),
            true,
            &["scale"],
            &["f64", "i64"],
        )],
        "general.corr.pearson" | "general.corr.spearman" => vec![slot(
            "variables",
            "Variabel",
            "Variables",
            (2, 2),
            true,
            &["scale"],
            &["f64", "i64"],
        )],
        "general.reg.ols" => vec![
            slot("dependent", "Variabel dependen", "Dependent variable", (1, 1), true, &["scale"], &["f64", "i64"]),
            slot("independent", "Variabel independen", "Independent variables", (1, 64), true, &["scale"], &["f64", "i64"]),
        ],
        _ => Vec::new(),
    };
    JsonValue::Array(slots)
}

fn slot(
    key: &str,
    label_id: &str,
    label_en: &str,
    range: (usize, usize),
    required: bool,
    measures: &[&str],
    dtypes: &[&str],
) -> JsonValue {
    let mut accepts = JsonValue::object();
    accepts.insert(
        "measures",
        JsonValue::Array(measures.iter().map(|value| JsonValue::from(*value)).collect()),
    );
    accepts.insert(
        "dtypes",
        JsonValue::Array(dtypes.iter().map(|value| JsonValue::from(*value)).collect()),
    );
    let mut value = JsonValue::object();
    value.insert("key", JsonValue::from(key));
    value.insert("label_id", JsonValue::from(label_id));
    value.insert("label_en", JsonValue::from(label_en));
    value.insert("accepts", accepts);
    value.insert("min", JsonValue::from(range.0));
    value.insert("max", JsonValue::from(range.1));
    value.insert("required", JsonValue::Bool(required));
    value
}

fn method_options(method_id: &str) -> JsonValue {
    if method_id != "general.reg.ols" {
        return JsonValue::Array(Vec::new());
    }
    let mut option = JsonValue::object();
    option.insert("key", JsonValue::from("intercept"));
    option.insert("type", JsonValue::from("bool"));
    option.insert("default", JsonValue::Bool(true));
    option.insert("advanced", JsonValue::Bool(false));
    option.insert("label_id", JsonValue::from("Sertakan konstanta"));
    option.insert("label_en", JsonValue::from("Include intercept"));
    JsonValue::Array(vec![option])
}

fn humanize(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{all_method_ids, implemented_method_ids, is_known_method, method_catalog_json, planned_method_ids};

    #[test]
    fn registry_contains_every_prompt_id_and_keeps_planned_methods_explicit() {
        let ids = all_method_ids().collect::<Vec<_>>();
        assert_eq!(ids.len(), 121);
        assert!(is_known_method("causal.did.imputation_borusyak"));
        assert!(is_known_method("sem.cb.cbsem_mlm"));
        assert!(!is_known_method("general.reg.fake"));
        assert_eq!(
            implemented_method_ids(),
            vec![
                "general.descriptives.summary",
                "general.corr.pearson",
                "general.corr.spearman",
                "general.reg.ols",
            ]
        );
        assert_eq!(planned_method_ids().len(), 117);
        assert_eq!(method_catalog_json().get("methods").and_then(|methods| methods.as_array()).map(|values| values.len()), Some(121));
    }
}
