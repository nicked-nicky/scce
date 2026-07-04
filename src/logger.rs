#[derive(Debug, PartialEq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Info => "",
            LogLevel::Warn => " Warning",
            LogLevel::Error => " Error",
            LogLevel::Debug => " Debug",
        }
    }
}

pub struct Logger {
    pub display_debug: bool,
    pub silent: bool,
}

impl Logger {
    pub fn new() -> Self {
        Self {
            display_debug: false,
            silent: false,
        }
    }

    fn get_indent(indent: usize) -> &'static str {
        match indent {
            0 => "",
            1 => "    ",
            2 => "        ",
            3 => "            ",
            _ => "                ",
        }
    }

    pub fn log(&self, level: LogLevel, msg: &str, indent: usize) {
        if level == LogLevel::Debug && !self.display_debug {
            return;
        }

        if self.silent && level != LogLevel::Error {
            return;
        }

        let indent_prefix = Self::get_indent(indent);

        if level == LogLevel::Error {
            eprintln!("{}[SCCE{}] {}", indent_prefix, level.as_str(), msg);
        } else {
            println!("{}[SCCE{}] {}", indent_prefix, level.as_str(), msg);
        }
    }
}

#[macro_export]
macro_rules! log_info {
    ($logger:expr, $indent:expr, $($arg:tt)*) => {
        if !$logger.silent {
            $logger.log($crate::logger::LogLevel::Info, &format!($($arg)*), $indent);
        }
    };
}

#[macro_export]
macro_rules! log_warn {
    ($logger:expr, $indent:expr, $($arg:tt)*) => {
        if !$logger.silent {
            $logger.log($crate::logger::LogLevel::Warn, &format!($($arg)*), $indent);
        }
    };
}

#[macro_export]
macro_rules! log_debug {
    ($logger:expr, $indent:expr, $($arg:tt)*) => {
        if !$logger.silent && $logger.display_debug {
            $logger.log($crate::logger::LogLevel::Debug, &format!($($arg)*), $indent);
        }
    };
}

#[macro_export]
macro_rules! log_error {
    ($logger:expr, $indent:expr, $($arg:tt)*) => {
        // Notice there is NO `if` check here. It always executes.
        $logger.log($crate::logger::LogLevel::Error, &format!($($arg)*), $indent);
    };
}
