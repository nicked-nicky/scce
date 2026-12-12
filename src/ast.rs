use crate::errors::ScceError;

#[derive(Debug, PartialEq)]
pub struct CommandChain<'a> {
    pub commands: Vec<Command<'a>>,
}

#[derive(Debug, PartialEq)]
pub struct Command<'a> {
    pub action: &'a str,
    pub location: Option<&'a str>,
    pub flags: Vec<Flag<'a>>,
    pub args: Vec<&'a str>,
}

#[derive(Debug, PartialEq)]
pub struct Flag<'a> {
    pub name: &'a str,
    pub value: Option<&'a str>,
}

impl<'a> Command<'a> {
    pub fn location(&self) -> Option<&'a str> {
        self.location
    }

    pub fn has_flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f.name == name)
    }

    pub fn flag(&self, name: &str) -> Option<&'a str> {
        self.flags
            .iter()
            .find(|f| f.name == name)
            .and_then(|f| f.value)
    }

    pub fn primary_arg(&self) -> Option<&'a str> {
        self.args.first().copied()
    }
}

pub fn parse_chain<'a>(input: &'a str) -> Result<CommandChain<'a>, ScceError> {
    let mut commands = Vec::new();

    for chain in input.split(";") {
        let chain = chain.trim();
        if chain.is_empty() {
            continue;
        }

        commands.push(parse_command(chain)?);
    }

    Ok(CommandChain { commands })
}

fn parse_command<'a>(input: &'a str) -> Result<Command<'a>, ScceError> {
    let tokens = tokenize(input);
    if tokens.is_empty() {
        return Err(ScceError::EmptyCommand);
    }

    let (action, location) = parse_action_location(tokens[0]);

    let mut flags = Vec::new();
    let mut args = Vec::new();

    for token in tokens.into_iter().skip(1) {
        if token.starts_with('-') {
            let flag_content = &token[1..];

            if let Some((name, value)) = flag_content.split_once('=') {
                flags.push(Flag {
                    name,
                    value: Some(value),
                });
            } else {
                flags.push(Flag {
                    name: flag_content,
                    value: None,
                });
            }
        } else {
            args.push(token);
        }
    }

    Ok(Command {
        action,
        location,
        flags,
        args,
    })
}

fn parse_action_location(token: &str) -> (&str, Option<&str>) {
    if let Some((action, location)) = token.split_once("@") {
        (action, Some(location))
    } else {
        (token, None)
    }
}

fn tokenize<'a>(input: &'a str) -> Vec<&'a str> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();
    let mut start = 0;

    while let Some((i, c)) = chars.next() {
        if c == ' ' {
            if i > start {
                tokens.push(clean_token(&input[start..i]));
            }
            start = i + 1;
        } else if c == '"' {
            let mut end = i + 1;
            let mut is_escaped = false;

            while let Some((j, next_c)) = chars.next() {
                match next_c {
                    '\\' if !is_escaped => is_escaped = true,
                    '"' if !is_escaped => {
                        end = j + 1;
                        break;
                    }
                    _ => is_escaped = false,
                }
            }
            tokens.push(&input[i + 1..end - 1]);
            start = end;
        }
    }

    if start < input.len() {
        tokens.push(clean_token(&input[start..]));
    }

    tokens
}

fn clean_token(token: &str) -> &str {
    if token.starts_with('"') && token.ends_with('"') && token.len() >= 2 {
        &token[1..token.len() - 1]
    } else {
        token
    }
}

/// A named description for one `{{placeholder}}` used somewhere in a
/// script's `body`. Purely documentation for humans/tooling (e.g. what the
/// TUI shows as a field label when prompting for a value) — which
/// placeholders a script actually *has* is always derived by scanning
/// `body` itself, so a missing or stale entry here can never desync from
/// what actually executes.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceholderDefinition {
    pub name: String,
    pub description: String,
}

/// A reusable command chain, loaded from a `.scce` file (see `scripts.rs`)
/// rather than hardcoded — scripts are meant to be as data-driven as
/// commands are. `body` is the raw SCCE syntax string, re-parsed via
/// `parse_chain` on every invocation, same as any other chain.
#[derive(Debug, Clone, PartialEq)]
pub struct ScceScript {
    pub name: String,
    pub glyph: String,
    pub description: String,
    pub body: String,
    pub placeholders: Vec<PlaceholderDefinition>,
}
