use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptCommand {
    pub method_id: String,
    pub roles: BTreeMap<String, Vec<String>>,
    pub options: BTreeMap<String, bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptError {
    pub code: &'static str,
    pub message_id: String,
    pub message_en: String,
    pub technical: String,
}

impl fmt::Display for ScriptError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message_en)
    }
}

impl Error for ScriptError {}

pub fn parse(language: &str, source: &str) -> Result<ScriptCommand, ScriptError> {
    let language = language.to_ascii_lowercase();
    let statement = clean_source(&language, source)?;
    match language.as_str() {
        "stata" => parse_stata(&statement),
        "spss" => parse_spss(&statement),
        "eviews" => parse_eviews(&statement),
        _ => Err(ScriptError {
            code: "E_FILE_FORMAT_UNSUPPORTED",
            message_id: "Bahasa skrip harus stata, spss, atau eviews.".to_owned(),
            message_en: "Script language must be stata, spss, or eviews.".to_owned(),
            technical: format!("unsupported script language: {language}"),
        }),
    }
}

fn clean_source(language: &str, source: &str) -> Result<String, ScriptError> {
    let mut statements = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let comment_line = match language {
            "stata" => trimmed.starts_with('*') || trimmed.starts_with("//"),
            "spss" => trimmed.starts_with('*'),
            "eviews" => trimmed.starts_with("'") || trimmed.starts_with("rem "),
            _ => false,
        };
        if !comment_line {
            statements.push(trimmed);
        }
    }
    if statements.len() != 1 {
        return Err(ScriptError {
            code: "E_INVALID_REQUEST",
            message_id: "Versi awal hanya menerima satu perintah analisis per pemanggilan.".to_owned(),
            message_en: "This initial version accepts one analysis command per call.".to_owned(),
            technical: format!("found {} non-comment lines", statements.len()),
        });
    }
    Ok(statements[0].trim_end_matches(';').trim().to_owned())
}

fn parse_stata(statement: &str) -> Result<ScriptCommand, ScriptError> {
    let normalized = statement.trim().trim_end_matches('.').trim();
    let tokens = normalized.split_whitespace().collect::<Vec<_>>();
    if tokens.is_empty() {
        return Err(invalid_command("empty Stata command"));
    }
    match tokens[0].to_ascii_lowercase().as_str() {
        "summarize" | "sum" => {
            let variables = tokens[1..].iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
            summary_command(variables)
        }
        "regress" | "reg" => {
            if tokens.len() < 3 {
                return Err(invalid_command("Stata regress needs a dependent and at least one independent variable"));
            }
            ols_command(tokens[1], &tokens[2..], true)
        }
        _ => Err(invalid_command("Stata command is outside the supported subset")),
    }
}

fn parse_spss(statement: &str) -> Result<ScriptCommand, ScriptError> {
    let normalized = statement.trim().trim_end_matches('.').trim();
    let upper = normalized.to_ascii_uppercase();
    if upper.starts_with("DESCRIPTIVES") {
        let variables = option_value(normalized, "VARIABLES")
            .map(split_names)
            .unwrap_or_default();
        return summary_command(variables);
    }
    if upper.starts_with("REGRESSION") {
        let sections = normalized.split('/').map(str::trim).collect::<Vec<_>>();
        let dependent = sections
            .iter()
            .find_map(|section| {
                let upper = section.to_ascii_uppercase();
                upper
                    .starts_with("DEPENDENT")
                    .then(|| section["DEPENDENT".len()..].trim())
            })
            .and_then(|value| value.split_whitespace().next())
            .ok_or_else(|| invalid_command("SPSS REGRESSION requires /DEPENDENT"))?;
        let independent = sections
            .iter()
            .find_map(|section| {
                let upper = section.to_ascii_uppercase();
                if upper.starts_with("METHOD=ENTER") {
                    Some(section["METHOD=ENTER".len()..].trim())
                } else if upper.starts_with("METHOD ENTER") {
                    Some(section["METHOD ENTER".len()..].trim())
                } else {
                    None
                }
            })
            .map(split_names)
            .unwrap_or_default();
        if independent.is_empty() {
            return Err(invalid_command("SPSS REGRESSION requires /METHOD=ENTER with predictors"));
        }
        return ols_command(dependent, &independent.iter().map(String::as_str).collect::<Vec<_>>(), true);
    }
    Err(invalid_command("SPSS command is outside the supported subset"))
}

fn parse_eviews(statement: &str) -> Result<ScriptCommand, ScriptError> {
    let normalized = statement.trim().trim_end_matches('.').trim();
    let lower = normalized.to_ascii_lowercase();
    if lower.starts_with("show ") && lower.ends_with(".stats") {
        let variable = normalized[5..normalized.len() - 6].trim();
        return summary_command(vec![variable.to_owned()]);
    }
    if let Some((_, command)) = lower.split_once(".ls ") {
        let command_start = normalized.len() - command.len();
        let tokens = normalized[command_start..].split_whitespace().collect::<Vec<_>>();
        if tokens.len() < 3 {
            return Err(invalid_command("EViews equation .ls needs a dependent and at least one predictor"));
        }
        let has_constant = tokens[1..].iter().any(|token| token.eq_ignore_ascii_case("c"));
        let predictors = tokens[1..]
            .iter()
            .filter(|token| !token.eq_ignore_ascii_case("c"))
            .copied()
            .collect::<Vec<_>>();
        return ols_command(tokens[0], &predictors, has_constant);
    }
    Err(invalid_command("EViews command is outside the supported subset"))
}

fn option_value<'a>(statement: &'a str, option: &str) -> Option<&'a str> {
    let upper = statement.to_ascii_uppercase();
    let marker = format!("{option}=");
    let start = upper.find(&marker)? + marker.len();
    let tail = &statement[start..];
    let end = tail.find('/').unwrap_or(tail.len());
    Some(tail[..end].trim())
}

fn split_names(value: &str) -> Vec<String> {
    value
        .split(|character: char| character.is_whitespace() || character == ',')
        .filter(|name| !name.is_empty())
        .map(|name| name.trim_end_matches('.').to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

fn summary_command(variables: Vec<String>) -> Result<ScriptCommand, ScriptError> {
    if variables.is_empty() {
        return Err(invalid_command("summary command needs at least one variable"));
    }
    let mut roles = BTreeMap::new();
    roles.insert("variables".to_owned(), variables);
    Ok(ScriptCommand {
        method_id: "general.descriptives.summary".to_owned(),
        roles,
        options: BTreeMap::new(),
    })
}

fn ols_command(dependent: &str, independent: &[&str], intercept: bool) -> Result<ScriptCommand, ScriptError> {
    if dependent.is_empty() || independent.is_empty() {
        return Err(invalid_command("OLS needs a dependent and at least one independent variable"));
    }
    let mut roles = BTreeMap::new();
    roles.insert("dependent".to_owned(), vec![dependent.to_owned()]);
    roles.insert(
        "independent".to_owned(),
        independent.iter().map(|name| (*name).to_owned()).collect(),
    );
    let mut options = BTreeMap::new();
    options.insert("intercept".to_owned(), intercept);
    Ok(ScriptCommand {
        method_id: "general.reg.ols".to_owned(),
        roles,
        options,
    })
}

fn invalid_command(technical: &str) -> ScriptError {
    ScriptError {
        code: "E_INVALID_REQUEST",
        message_id: "Perintah skrip tidak didukung atau sintaksnya tidak valid.".to_owned(),
        message_en: "The script command is unsupported or its syntax is invalid.".to_owned(),
        technical: technical.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn parses_small_stata_spss_and_eviews_subsets() {
        let stata = parse("stata", "* summary\nsum sales profit").expect("Stata summary");
        assert_eq!(stata.method_id, "general.descriptives.summary");
        assert_eq!(stata.roles.get("variables"), Some(&vec!["sales".to_owned(), "profit".to_owned()]));

        let spss = parse("spss", "DESCRIPTIVES VARIABLES=sales profit.").expect("SPSS summary");
        assert_eq!(spss.roles.get("variables"), Some(&vec!["sales".to_owned(), "profit".to_owned()]));

        let eviews = parse("eviews", "equation eq1.ls sales c price income").expect("EViews OLS");
        assert_eq!(eviews.method_id, "general.reg.ols");
        assert_eq!(eviews.options.get("intercept"), Some(&true));
        assert_eq!(eviews.roles.get("dependent"), Some(&vec!["sales".to_owned()]));
    }

    #[test]
    fn rejects_unknown_commands_and_multiple_statements() {
        assert!(parse("stata", "logit y x").is_err());
        assert!(parse("stata", "sum x\nsum y").is_err());
        assert!(parse("r", "summary(x)").is_err());
    }
}
