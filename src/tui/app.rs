use crossterm::event::KeyCode;

use crate::{ast::parse_chain, context::EngineContext, engine::ScceEngine, registry::CommandRegistry};

/// Which screen of the builder is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    CommandList,
    LocationList,
    FlagMenu,
    FlagValue,
    ArgsInput,
    Review,
    Help,
}

/// A location option for the currently selected command (glyph already
/// stripped of its leading `@`, e.g. "r", "m").
#[derive(Debug, Clone)]
pub struct LocationDef {
    pub glyph: String,
    pub description: String,
}

/// A flag option for the currently selected command.
#[derive(Debug, Clone)]
pub struct FlagDef {
    pub glyph: String,
    pub description: String,
}

/// A read-only snapshot of a command's metadata, owned so the TUI can hold
/// it independently of the registry's borrow.
#[derive(Debug, Clone)]
pub struct CommandDef {
    pub action: String,
    pub description: String,
    pub locations: Vec<LocationDef>,
    pub flags: Vec<FlagDef>,
}

/// Tracks whether a flag has been added to the command under construction,
/// and its value if any (`None` means it's a boolean/valueless flag).
#[derive(Debug, Clone, Default)]
pub struct FlagState {
    pub added: bool,
    pub value: Option<String>,
}

/// A command being assembled (or already assembled) in the chain.
#[derive(Debug, Clone, Default)]
pub struct BuiltCommand {
    pub action: String,
    pub location: Option<String>,
    pub flags: Vec<(String, Option<String>)>,
    pub args: Vec<String>,
}

impl BuiltCommand {
    fn new(action: &str) -> Self {
        Self {
            action: action.to_string(),
            ..Default::default()
        }
    }

    /// Reconstructs the SCCE syntax string for this command, e.g.
    /// `cf@r -e=rs -p main`.
    pub fn to_syntax(&self) -> String {
        let mut s = self.action.clone();

        if let Some(loc) = &self.location {
            s.push('@');
            s.push_str(loc);
        }

        for (name, value) in &self.flags {
            s.push_str(" -");
            s.push_str(name);
            if let Some(v) = value {
                s.push('=');
                s.push_str(v);
            }
        }

        for arg in &self.args {
            s.push(' ');
            if arg.contains(' ') {
                s.push('"');
                s.push_str(arg);
                s.push('"');
            } else {
                s.push_str(arg);
            }
        }

        s
    }
}

fn snapshot_commands(registry: &CommandRegistry) -> Vec<CommandDef> {
    registry
        .all()
        .into_iter()
        .map(|(action, def)| CommandDef {
            action: action.to_string(),
            description: def.description.to_string(),
            locations: def
                .locations
                .iter()
                // "unset"/non-@ entries are documentation-only rows meaning
                // "no location given"; that case is offered separately as
                // the implicit "None" option, so only real @-glyphs matter.
                .filter(|loc| loc.glyph.starts_with('@'))
                .map(|loc| LocationDef {
                    glyph: loc.glyph.trim_start_matches('@').to_string(),
                    description: loc.description.to_string(),
                })
                .collect(),
            flags: def
                .flags
                .iter()
                .map(|flag| FlagDef {
                    glyph: flag.glyph.to_string(),
                    description: flag.description.to_string(),
                })
                .collect(),
        })
        .collect()
}

/// Splits a raw input line into arguments, honoring `"quoted strings"` as a
/// single argument. Intentionally simple: this is user-typed TUI input, not
/// the full escaping grammar the engine's own tokenizer supports.
fn split_args(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in input.chars() {
        match c {
            '"' => in_quotes = !in_quotes,
            ' ' if !in_quotes => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(c),
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}

pub struct App {
    /// Snapshot of every registered command, sorted for stable display.
    pub commands: Vec<CommandDef>,
    pub screen: Screen,
    pub previous_screen: Screen,
    pub should_quit: bool,
    pub status: Option<String>,

    // -- Command selection --
    pub command_index: usize,
    /// The command currently being configured, if any.
    pub current: Option<CommandDef>,
    /// The command under construction.
    pub draft: BuiltCommand,

    // -- Location selection --
    /// Index 0 is always the implicit "None (default CWD)" option.
    pub location_index: usize,

    // -- Flag selection --
    pub flag_index: usize,
    /// Parallel to `current.flags`.
    pub flag_states: Vec<FlagState>,
    pub pending_flag: Option<usize>,

    // -- Free-text input (reused by FlagValue and ArgsInput screens) --
    pub input: String,

    // -- Chain / review --
    pub chain: Vec<BuiltCommand>,
    pub review_index: usize,
}

impl App {
    pub fn new(registry: &CommandRegistry) -> Self {
        Self {
            commands: snapshot_commands(registry),
            screen: Screen::CommandList,
            previous_screen: Screen::CommandList,
            should_quit: false,
            status: None,
            command_index: 0,
            current: None,
            draft: BuiltCommand::default(),
            location_index: 0,
            flag_index: 0,
            flag_states: Vec::new(),
            pending_flag: None,
            input: String::new(),
            chain: Vec::new(),
            review_index: 0,
        }
    }

    pub fn on_key(&mut self, engine: &ScceEngine, ctx: &EngineContext, key: KeyCode) {
        match self.screen {
            Screen::CommandList => self.on_key_command_list(key),
            Screen::LocationList => self.on_key_location_list(key),
            Screen::FlagMenu => self.on_key_flag_menu(key),
            Screen::FlagValue => self.on_key_flag_value(key),
            Screen::ArgsInput => self.on_key_args_input(key),
            Screen::Review => self.on_key_review(key, engine, ctx),
            Screen::Help => self.on_key_help(key),
        }
    }

    // ---- CommandList ----

    fn on_key_command_list(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if !self.commands.is_empty() && self.command_index > 0 {
                    self.command_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.commands.is_empty() && self.command_index + 1 < self.commands.len() {
                    self.command_index += 1;
                }
            }
            KeyCode::Enter => self.select_command(),
            KeyCode::Char('r') if !self.chain.is_empty() => {
                self.screen = Screen::Review;
                self.review_index = 0;
            }
            KeyCode::Char('?') => {
                self.previous_screen = Screen::CommandList;
                self.screen = Screen::Help;
            }
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn select_command(&mut self) {
        if self.commands.is_empty() {
            return;
        }

        let def = self.commands[self.command_index].clone();
        self.draft = BuiltCommand::new(&def.action);

        if def.locations.is_empty() {
            self.begin_flags(&def);
        } else {
            self.location_index = 0;
            self.current = Some(def);
            self.screen = Screen::LocationList;
        }
    }

    fn begin_flags(&mut self, def: &CommandDef) {
        self.flag_states = vec![FlagState::default(); def.flags.len()];
        self.flag_index = 0;
        self.current = Some(def.clone());
        self.screen = if def.flags.is_empty() {
            Screen::ArgsInput
        } else {
            Screen::FlagMenu
        };
    }

    // ---- LocationList ----

    fn on_key_location_list(&mut self, key: KeyCode) {
        let Some(def) = self.current.clone() else {
            self.screen = Screen::CommandList;
            return;
        };
        // +1 for the implicit "None" entry at index 0.
        let total = def.locations.len() + 1;

        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.location_index > 0 {
                    self.location_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.location_index + 1 < total {
                    self.location_index += 1;
                }
            }
            KeyCode::Enter => {
                self.draft.location = if self.location_index == 0 {
                    None
                } else {
                    Some(def.locations[self.location_index - 1].glyph.clone())
                };
                self.begin_flags(&def);
            }
            KeyCode::Esc => {
                self.current = None;
                self.screen = Screen::CommandList;
            }
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    // ---- FlagMenu ----

    fn on_key_flag_menu(&mut self, key: KeyCode) {
        let Some(def) = self.current.clone() else {
            self.screen = Screen::CommandList;
            return;
        };

        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if !def.flags.is_empty() && self.flag_index > 0 {
                    self.flag_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !def.flags.is_empty() && self.flag_index + 1 < def.flags.len() {
                    self.flag_index += 1;
                }
            }
            KeyCode::Enter | KeyCode::Char('v') => {
                if !def.flags.is_empty() {
                    self.input = self
                        .flag_states
                        .get(self.flag_index)
                        .and_then(|s| s.value.clone())
                        .unwrap_or_default();
                    self.pending_flag = Some(self.flag_index);
                    self.screen = Screen::FlagValue;
                }
            }
            KeyCode::Char(' ') => {
                // Quick toggle: add/remove a valueless (boolean) flag.
                if let Some(state) = self.flag_states.get_mut(self.flag_index) {
                    state.added = !state.added;
                    if !state.added {
                        state.value = None;
                    }
                }
            }
            KeyCode::Char('d') => {
                if let Some(state) = self.flag_states.get_mut(self.flag_index) {
                    state.added = false;
                    state.value = None;
                }
            }
            KeyCode::Tab | KeyCode::Char('n') => self.finish_flags(&def),
            KeyCode::Esc => {
                if def.locations.is_empty() {
                    self.current = None;
                    self.screen = Screen::CommandList;
                } else {
                    self.screen = Screen::LocationList;
                }
            }
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    fn finish_flags(&mut self, def: &CommandDef) {
        self.draft.flags = def
            .flags
            .iter()
            .zip(self.flag_states.iter())
            .filter(|(_, state)| state.added)
            .map(|(flag, state)| (flag.glyph.clone(), state.value.clone()))
            .collect();
        self.input.clear();
        self.screen = Screen::ArgsInput;
    }

    // ---- FlagValue ----

    fn on_key_flag_value(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => self.input.push(c),
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Enter => {
                if let Some(idx) = self.pending_flag {
                    if let Some(state) = self.flag_states.get_mut(idx) {
                        state.added = true;
                        state.value = if self.input.is_empty() {
                            None
                        } else {
                            Some(self.input.clone())
                        };
                    }
                }
                self.input.clear();
                self.pending_flag = None;
                self.screen = Screen::FlagMenu;
            }
            KeyCode::Esc => {
                self.input.clear();
                self.pending_flag = None;
                self.screen = Screen::FlagMenu;
            }
            _ => {}
        }
    }

    // ---- ArgsInput ----

    fn on_key_args_input(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => self.input.push(c),
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Enter => {
                self.draft.args = split_args(&self.input);
                self.chain.push(self.draft.clone());
                self.input.clear();
                self.draft = BuiltCommand::default();
                self.current = None;
                self.status = None;
                self.screen = Screen::Review;
                self.review_index = self.chain.len().saturating_sub(1);
            }
            KeyCode::Esc => {
                self.input.clear();
                self.screen = Screen::FlagMenu;
            }
            _ => {}
        }
    }

    // ---- Review ----

    fn on_key_review(&mut self, key: KeyCode, engine: &ScceEngine, ctx: &EngineContext) {
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if !self.chain.is_empty() && self.review_index > 0 {
                    self.review_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.chain.is_empty() && self.review_index + 1 < self.chain.len() {
                    self.review_index += 1;
                }
            }
            KeyCode::Char('a') => {
                self.status = None;
                self.screen = Screen::CommandList;
            }
            KeyCode::Char('d') => {
                if !self.chain.is_empty() {
                    self.chain.remove(self.review_index);
                    if self.review_index >= self.chain.len() && self.review_index > 0 {
                        self.review_index -= 1;
                    }
                }
            }
            KeyCode::Char('c') => {
                self.chain.clear();
                self.review_index = 0;
                self.status = Some("Chain cleared.".to_string());
            }
            KeyCode::Char('e') => self.execute_chain(engine, ctx),
            KeyCode::Char('?') => {
                self.previous_screen = Screen::Review;
                self.screen = Screen::Help;
            }
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn execute_chain(&mut self, engine: &ScceEngine, ctx: &EngineContext) {
        if self.chain.is_empty() {
            self.status = Some("Chain is empty — add a command first ('a').".to_string());
            return;
        }

        let script = self
            .chain
            .iter()
            .map(BuiltCommand::to_syntax)
            .collect::<Vec<_>>()
            .join("; ");

        match parse_chain(&script) {
            Ok(parsed) => match engine.execute_chain(ctx, &parsed) {
                Ok(_) => {
                    self.status = Some(format!("Executed: {}", script));
                    self.chain.clear();
                    self.review_index = 0;
                }
                Err(e) => self.status = Some(format!("Execution error: {:?}", e)),
            },
            Err(e) => self.status = Some(format!("Parse error: {:?}", e)),
        }
    }

    // ---- Help ----

    fn on_key_help(&mut self, _key: KeyCode) {
        self.screen = self.previous_screen;
    }
}
