const COMMAND: &str = "%command%";

#[derive(Debug, Default, PartialEq)]
pub struct LaunchOptions {
    pub environment: Vec<(String, String)>,
    pub wrapper: Vec<String>,
    pub args: Vec<String>,
}

impl LaunchOptions {
    pub fn read(line: &str) -> LaunchOptions {
        let mut before = split(line);
        let Some(position) = before.iter().position(|part| part == COMMAND) else {
            return LaunchOptions { args: before, ..LaunchOptions::default() };
        };
        let args = before.split_off(position + 1);
        before.pop();
        let count = before.iter().take_while(|part| variable(part).is_some()).count();
        let wrapper = before.split_off(count);
        LaunchOptions { environment: before.iter().filter_map(|part| variable(part)).collect(), wrapper, args }
    }
}

fn variable(part: &str) -> Option<(String, String)> {
    let (name, value) = part.split_once('=')?;
    let valid = !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then(|| (name.into(), value.into()))
}

fn split(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part: Option<String> = None;
    let mut quote = None;
    for c in line.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => part.get_or_insert_default().push(c),
            None if matches!(c, '"' | '\'') => {
                quote = Some(c);
                part.get_or_insert_default();
            }
            None if c.is_whitespace() => parts.extend(part.take()),
            None => part.get_or_insert_default().push(c),
        }
    }
    parts.extend(part);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> (Vec<(String, String)>, Vec<String>, Vec<String>) {
        let options = LaunchOptions::read(line);
        (options.environment, options.wrapper, options.args)
    }

    #[test]
    fn plain_options_go_to_the_game() {
        assert_eq!(LaunchOptions::read("  "), LaunchOptions::default());
        assert_eq!(read(r#"-novid -name "Ada L" A=1"#), (vec![], vec![], vec!["-novid".into(), "-name".into(), "Ada L".into(), "A=1".into()]));
    }

    #[test]
    fn reads_what_stands_around_the_command() {
        let (environment, wrapper, args) = read("A=1 B='x y' gamescope -f C=2 -- %command% -novid");
        assert_eq!(environment, [("A".into(), "1".into()), ("B".into(), "x y".into())]);
        assert_eq!(wrapper, ["gamescope", "-f", "C=2", "--"]);
        assert_eq!(args, ["-novid"]);
    }
}
