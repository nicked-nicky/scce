use std::{fs, path::PathBuf};

use crossterm::event::KeyCode;

use crate::{ast::parse_chain, context::EngineContext, engine::ScceEngine, registry::CommandRegistry};

/// Which screen of the builder is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The upper layer: choose what kind of script to build, or exit.
    ModeSelect,
    CommandList,
    LocationList,
    FlagMenu,
    FlagValue,
    ArgsInput,
    Review,
    /// Collects name/glyph/description before writing a permanent script.
    SaveMeta,
    Help,
}

/// What the chain being built is for: run once, or persist as a reusable
/// script file. Chosen on the `ModeSelect` screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    OneTime,
    Permanent,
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
    /// Which domain this command belongs to (e.g. "IO", "Git", "Docker"),
    /// mirrored from `CommandDefinition::category`. Used to render grouped
    /// section headers in the command list.
    pub category: String,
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
    let mut commands: Vec<CommandDef> = registry
        .all()
        .into_iter()
        .map(|(action, def)| CommandDef {
            action: action.to_string(),
            description: def.description.to_string(),
            category: def.category.to_string(),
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
        .collect();

    // Group by category for display: sort by (category, action) instead of
    // action alone, so the command list renders as contiguous per-category
    // blocks.
    commands.sort_by(|a, b| a.category.cmp(&b.category).then_with(|| a.action.cmp(&b.action)));

    commands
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

/// Number of selectable rows on the `ModeSelect` screen (One-time,
/// Permanent, Exit).
const MODE_OPTIONS: usize = 3;

pub struct App {
    /// Snapshot of every registered command, sorted for stable display.
    pub commands: Vec<CommandDef>,
    pub screen: Screen,
    pub previous_screen: Screen,
    pub should_quit: bool,
    pub status: Option<String>,

    // -- Mode selection (the "upper layer") --
    pub mode: Mode,
    pub mode_index: usize,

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

    // -- Permanent script metadata (SaveMeta screen) --
    /// 0 = name, 1 = glyph, 2 = description.
    pub save_field: usize,
    pub save_name: String,
    pub save_glyph: String,
    pub save_description: String,
}

impl App {
    pub fn new(registry: &CommandRegistry) -> Self {
        Self {
            commands: snapshot_commands(registry),
            screen: Screen::ModeSelect,
            previous_screen: Screen::ModeSelect,
            should_quit: false,
            status: None,
            mode: Mode::OneTime,
            mode_index: 0,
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
            save_field: 0,
            save_name: String::new(),
            save_glyph: String::new(),
            save_description: String::new(),
        }
    }

    pub fn on_key(&mut self, engine: &ScceEngine, ctx: &EngineContext, key: KeyCode) {
        match self.screen {
            Screen::ModeSelect => self.on_key_mode_select(key),
            Screen::CommandList => self.on_key_command_list(key),
            Screen::LocationList => self.on_key_location_list(key),
            Screen::FlagMenu => self.on_key_flag_menu(key),
            Screen::FlagValue => self.on_key_flag_value(key),
            Screen::ArgsInput => self.on_key_args_input(key),
            Screen::Review => self.on_key_review(key, engine, ctx),
            Screen::SaveMeta => self.on_key_save_meta(key, ctx),
            Screen::Help => self.on_key_help(key),
        }
    }

    /// Clears everything about the chain currently being built (and any
    /// half-filled permanent-script metadata), without touching `mode` or
    /// leaving the app. Called after a chain is successfully executed or
    /// saved, so the builder is ready for the next one instead of getting
    /// stuck mid-flow.
    fn reset_builder(&mut self) {
        self.chain.clear();
        self.draft = BuiltCommand::default();
        self.current = None;
        self.command_index = 0;
        self.location_index = 0;
        self.flag_index = 0;
        self.flag_states.clear();
        self.pending_flag = None;
        self.input.clear();
        self.review_index = 0;
        self.save_field = 0;
        self.save_name.clear();
        self.save_glyph.clear();
        self.save_description.clear();
    }

    // ---- ModeSelect (upper layer) ----

    fn on_key_mode_select(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.mode_index > 0 {
                    self.mode_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.mode_index + 1 < MODE_OPTIONS {
                    self.mode_index += 1;
                }
            }
            KeyCode::Enter => match self.mode_index {
                0 => {
                    self.mode = Mode::OneTime;
                    self.status = None;
                    self.screen = Screen::CommandList;
                }
                1 => {
                    self.mode = Mode::Permanent;
                    self.status = None;
                    self.screen = Screen::CommandList;
                }
                _ => self.should_quit = true,
            },
            KeyCode::Char('?') => {
                self.previous_screen = Screen::ModeSelect;
                self.screen = Screen::Help;
            }
            // This is the only place that actually quits the program.
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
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
            // Esc/q never quits the program from here — it just steps back
            // up to the mode menu. The in-progress chain (if any) is kept.
            KeyCode::Esc | KeyCode::Char('q') => self.screen = Screen::ModeSelect,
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
            KeyCode::Esc | KeyCode::Char('q') => {
                self.current = None;
                self.screen = Screen::CommandList;
            }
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
            KeyCode::Esc | KeyCode::Char('q') => {
                if def.locations.is_empty() {
                    self.current = None;
                    self.screen = Screen::CommandList;
                } else {
                    self.screen = Screen::LocationList;
                }
            }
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
            KeyCode::Char('e') if self.mode == Mode::OneTime => self.execute_chain(engine, ctx),
            KeyCode::Char('s') if self.mode == Mode::Permanent => {
                if self.chain.is_empty() {
                    self.status = Some("Chain is empty — add a command first ('a').".to_string());
                } else {
                    self.status = None;
                    self.save_field = 0;
                    self.screen = Screen::SaveMeta;
                }
            }
            KeyCode::Char('?') => {
                self.previous_screen = Screen::Review;
                self.screen = Screen::Help;
            }
            // Back to the mode menu — never quits the program outright.
            // The chain is intentionally kept so switching mode doesn't
            // throw away work in progress.
            KeyCode::Esc | KeyCode::Char('q') => self.screen = Screen::ModeSelect,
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
                    // Success: the chain has done its job, so reset the
                    // builder and drop back to the mode menu rather than
                    // leaving a stale, already-run chain on screen.
                    self.reset_builder();
                    self.status = Some(format!("Executed: {}", script));
                    self.screen = Screen::ModeSelect;
                }
                Err(e) => self.status = Some(format!("Execution error: {:?}", e)),
            },
            Err(e) => self.status = Some(format!("Parse error: {:?}", e)),
        }
    }

    // ---- SaveMeta ----

    fn on_key_save_meta(&mut self, key: KeyCode, ctx: &EngineContext) {
        match key {
            KeyCode::Char(c) => self.save_field_buffer_mut().push(c),
            KeyCode::Backspace => {
                self.save_field_buffer_mut().pop();
            }
            KeyCode::Tab | KeyCode::Down => {
                if self.save_field < 2 {
                    self.save_field += 1;
                }
            }
            KeyCode::BackTab | KeyCode::Up => {
                if self.save_field > 0 {
                    self.save_field -= 1;
                }
            }
            KeyCode::Enter => {
                if self.save_field < 2 {
                    self.save_field += 1;
                } else {
                    self.save_script(ctx);
                }
            }
            // Cancel back to Review; the chain itself is untouched.
            KeyCode::Esc => self.screen = Screen::Review,
            _ => {}
        }
    }

    fn save_field_buffer_mut(&mut self) -> &mut String {
        match self.save_field {
            0 => &mut self.save_name,
            1 => &mut self.save_glyph,
            _ => &mut self.save_description,
        }
    }

    /// Writes the current chain to a standalone `.scce` script file under
    /// `<project_root>/scripts/<glyph>.scce`. This is a simple, hand-rolled
    /// key: value format (no extra dependency needed) that mirrors the
    /// `ScceScript` fields — `src/scripts.rs` scans this same folder at
    /// startup, so anything saved here is picked back up automatically on
    /// the next run.
    fn save_script(&mut self, ctx: &EngineContext) {
        let glyph = self.save_glyph.trim().to_string();
        if glyph.is_empty() {
            self.status = Some("Glyph is required to save a script.".to_string());
            return;
        }

        if self.chain.is_empty() {
            self.status = Some("Chain is empty — add a command first ('a').".to_string());
            return;
        }

        let name = self.save_name.trim();
        let name = if name.is_empty() { glyph.as_str() } else { name };
        let description = self.save_description.trim();

        let body = self
            .chain
            .iter()
            .map(BuiltCommand::to_syntax)
            .collect::<Vec<_>>()
            .join("; ");

        let mut dir = PathBuf::from(&ctx.project_root);
        dir.push("scripts");

        if let Err(e) = fs::create_dir_all(&dir) {
            self.status = Some(format!("Failed to create scripts directory: {}", e));
            return;
        }

        let mut path = dir.join(&glyph);
        path.set_extension("scce");

        let contents = format!(
            "name: {name}\nglyph: {glyph}\ndescription: {description}\nbody: {body}\n"
        );

        match fs::write(&path, contents) {
            Ok(_) => {
                let saved_at = path.display().to_string();
                // Success: the script has been written to disk, so reset
                // the builder and drop back to the mode menu.
                self.reset_builder();
                self.status = Some(format!("Saved script to {}", saved_at));
                self.screen = Screen::ModeSelect;
            }
            Err(e) => self.status = Some(format!("Failed to write script file: {}", e)),
        }
    }

    // ---- Help ----

    fn on_key_help(&mut self, _key: KeyCode) {
        self.screen = self.previous_screen;
    }
}
