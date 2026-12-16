pub(super) fn escape_latex(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for character in value.chars() {
        output.push_str(match character {
            '\\' => "\\textbackslash{}",
            '&' => "\\&",
            '%' => "\\%",
            '$' => "\\$",
            '#' => "\\#",
            '_' => "\\_",
            '{' => "\\{",
            '}' => "\\}",
            '~' => "\\textasciitilde{}",
            '^' => "\\textasciicircum{}",
            _ => {
                output.push(character);
                continue;
            }
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::escape_latex;

    #[test]
    fn escapes_input_without_reescaping_generated_commands() {
        assert_eq!(escape_latex("A & B_c"), "A \\& B\\_c");
        assert_eq!(escape_latex("a\\b"), "a\\textbackslash{}b");
    }
}
