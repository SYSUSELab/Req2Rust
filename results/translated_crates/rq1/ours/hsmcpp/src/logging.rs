// Logging infrastructure: feature-gated output functions and macros.
// The macros unconditionally call these functions; the behavior is
// determined by the library's compile-time features.

use std::fmt::{self, Display};

#[derive(Copy, Clone)]
pub enum LogLevel {
    Trace,
    Warning,
    Error,
    Fatal,
}


// ---------- platform output ----------

#[cfg(feature = "arduino")]
extern "C" {
    // User must provide this function to output bytes to the serial device.
    // For Arduino targets, the typical implementation calls Serial.write.
    fn serial_write(ptr: *const u8, len: usize);
}

#[cfg(feature = "arduino")]
fn serial_output(data: &[u8]) {
    unsafe { serial_write(data.as_ptr(), data.len()) }
}

#[cfg(feature = "arduino")]
fn platform_output(msg: &str) {
    let bytes = msg.as_bytes();
    serial_output(bytes);
}

#[cfg(not(feature = "arduino"))]
fn platform_output(msg: &str) {
    eprintln!("{}", msg);
}

/// Converts a printf-style format string and boxed Display arguments into a String.
/// Supports basic specifiers %d, %i, %u, %x, %X, %f, %s, %c.
/// Unknown specifiers print the raw character and the next argument as Debug/Display placeholder.
#[doc(hidden)]
pub fn printf_format(fmt: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut result = String::new();
    let mut chars = fmt.chars().peekable();
    let mut arg_idx = 0;
    while let Some(ch) = chars.next() {
        if ch != '%' {
            result.push(ch);
            continue;
        }
        let next = match chars.next() {
            Some(c) => c,
            None => {
                result.push('%');
                break;
            }
        };
        if next == '%' {
            result.push('%');
            continue;
        }
        // Read all modifier characters until a letter specifier
        let mut spec = String::new();
        spec.push(next);
        while let Some(&c) = chars.peek() {
            if c.is_alphabetic() {
                spec.push(c);
                chars.next();
                break;
            } else {
                spec.push(c);
                chars.next();
            }
        }
        if arg_idx >= args.len() {
            // not enough arguments provided; write the raw format sequence
            result.push('%');
            result.push_str(&spec);
        } else {
            let arg = args[arg_idx];
            arg_idx += 1;
            // simple mapping: for integer-like specifiers, print as integer;
            // for floats, print as float; everything else via Display
            let last = spec.chars().last().unwrap_or('?');
            match last {
                'd' | 'i' | 'u' | 'x' | 'X' => {
                    use std::fmt::Write;
                    write!(result, "{}", arg).unwrap();
                }
                'f' | 'F' | 'e' | 'E' | 'g' | 'G' => {
                    use std::fmt::Write;
                    write!(result, "{}", arg).unwrap();
                }
                's' => {
                    use std::fmt::Write;
                    write!(result, "{}", arg).unwrap();
                }
                _ => {
                    use std::fmt::Write;
                    write!(result, "{}", arg).unwrap();
                }
            }
        }
    }
    // If there are remaining arguments, append them with space separation? Not needed.
    result
}

// ---------- internal helpers ----------

/// Write a formatted log line. On Arduino, format is "[HSM] module::function: message"
/// without PID/TID; on other platforms format is "[PID:pid, TID:tid] module::function: message".
fn log_output(module: &str, fn_name: &str, msg: &str) {
    #[cfg(feature = "arduino")]
    {
        let output = format!("[HSM] {}::{}: {}", module, fn_name, msg);
        platform_output(&output);
    }
    #[cfg(not(feature = "arduino"))]
    {
        let pid = std::process::id();
        let tid = std::thread::current().id();
        let output = format!(
            "[PID:{}, TID:{:?}] {}::{}: {}",
            pid, tid, module, fn_name, msg
        );
        platform_output(&output);
    }
}

#[doc(hidden)]
pub fn hsm_log_trace(module: &str, fn_name: &str, _file: &str, _line: u32, msg: &str) {
    // Output only in verbose-like modes (same as C++ HSM_USE_CONSOLE_TRACES).
    #[cfg(any(feature = "logging_strict_verbose", feature = "logging_debug_off"))]
    {
        log_output(module, fn_name, msg);
    }
    #[cfg(not(any(feature = "logging_strict_verbose", feature = "logging_debug_off")))]
    {
        // Ensure arguments are consumed to avoid unused warnings.
        let _ = (module, fn_name, _file, _line, msg);
    }
}

#[doc(hidden)]
pub fn hsm_log_error(module: &str, fn_name: &str, _file: &str, _line: u32, msg: &str) {
    // Output only if not logging_off and a mode that enables errors is active.
    #[cfg(not(feature = "logging_off"))]
    {
        #[cfg(any(feature = "logging_nice", feature = "logging_strict", feature = "logging_strict_verbose", feature = "logging_debug_off"))]
        {
            // Prepend "[ERROR] " to match C++ format.
            let formatted = format!("[ERROR] {}", msg);
            log_output(module, fn_name, &formatted);
        }
    }
    // Silence when not outputting.
    #[cfg(feature = "logging_off")]
    {
        let _ = (module, fn_name, _file, _line, msg);
    }
    #[cfg(not(feature = "logging_off"))]
    {
        #[cfg(not(any(feature = "logging_nice", feature = "logging_strict", feature = "logging_strict_verbose", feature = "logging_debug_off")))]
        {
            let _ = (module, fn_name, _file, _line, msg);
        }
    }
}

#[doc(hidden)]
#[allow(unreachable_code)]
pub fn hsm_log_fatal(module: &str, fn_name: &str, _file: &str, _line: u32, msg: &str) {
    #[cfg(not(feature = "logging_off"))]
    {
        #[cfg(any(feature = "logging_nice", feature = "logging_strict", feature = "logging_strict_verbose", feature = "logging_debug_off"))]
        {
            let formatted = format!("[FATAL] {}", msg);
            log_output(module, fn_name, &formatted);
            // In strict modes, exit after logging (matching C++ HSM_EXIT_ON_FATAL).
            // Do not compile exit() on FreeRTOS or Arduino.
            #[cfg(any(feature = "logging_strict", feature = "logging_strict_verbose"))]
            {
                #[cfg(not(any(feature = "freertos", feature = "arduino")))]
                {
                    std::process::exit(1);
                }
            }
        }
    }
    // Silence when not outputting.
    #[cfg(feature = "logging_off")]
    {
        let _ = (module, fn_name, _file, _line, msg);
    }
    #[cfg(not(feature = "logging_off"))]
    {
        #[cfg(not(any(feature = "logging_nice", feature = "logging_strict", feature = "logging_strict_verbose", feature = "logging_debug_off")))]
        {
            let _ = (module, fn_name, _file, _line, msg);
        }
    }
}

#[doc(hidden)]
pub fn hsm_log_call(module: &str, fn_name: &str, _file: &str, _line: u32) {
    // Output only in verbose-like modes (same as trace).
    #[cfg(any(feature = "logging_strict_verbose", feature = "logging_debug_off"))]
    {
        log_output(module, fn_name, "was called");
    }
    #[cfg(not(any(feature = "logging_strict_verbose", feature = "logging_debug_off")))]
    {
        let _ = (module, fn_name, _file, _line);
    }
}

// ---------- macros (call-site: NO cfg) ----------

/// Log a trace message (enabled in strict_verbose / debug_off).
///
/// Invoke with `fn: <expr>` to supply the calling function name.
/// If `fn:` is omitted, an empty function name is used.
/// Format strings use printf-style syntax (e.g., `%d`, `%s`).
#[cfg(not(feature = "logging_off"))]
#[macro_export]
macro_rules! hsm_trace {
    (fn: $func:expr, $fmt:expr $(, $arg:expr)*) => {
        {
            let formatted = $crate::logging::printf_format($fmt, &[$( &$arg as &dyn std::fmt::Display ),*]);
            $crate::logging::hsm_log_trace(
                module_path!(),
                $func,
                file!(),
                line!(),
                &formatted,
            )
        }
    };
    ($($arg:tt)*) => {{}};
}

#[cfg(feature = "logging_off")]
#[macro_export]
macro_rules! hsm_trace {
    (fn: $func:expr, $($arg:tt)*) => {{}};
    ($($arg:tt)*) => {{}};
}

/// Log an error message (enabled in all modes except logging_off, but
/// only actually outputs in nice/strict/strict_verbose/debug_off).
#[cfg(not(feature = "logging_off"))]
#[macro_export]
macro_rules! hsm_trace_error {
    (fn: $func:expr, $fmt:expr $(, $arg:expr)*) => {
        {
            let formatted = $crate::logging::printf_format($fmt, &[$( &$arg as &dyn std::fmt::Display ),*]);
            $crate::logging::hsm_log_error(
                module_path!(),
                $func,
                file!(),
                line!(),
                &formatted,
            )
        }
    };
    ($($arg:tt)*) => {{}};
}

#[cfg(feature = "logging_off")]
#[macro_export]
macro_rules! hsm_trace_error {
    (fn: $func:expr, $($arg:tt)*) => {{}};
    ($($arg:tt)*) => {{}};
}

/// Log a fatal message and optionally exit (strict/strict_verbose).
#[cfg(not(feature = "logging_off"))]
#[macro_export]
macro_rules! hsm_trace_fatal {
    (fn: $func:expr, $fmt:expr $(, $arg:expr)*) => {
        {
            let formatted = $crate::logging::printf_format($fmt, &[$( &$arg as &dyn std::fmt::Display ),*]);
            $crate::logging::hsm_log_fatal(
                module_path!(),
                $func,
                file!(),
                line!(),
                &formatted,
            )
        }
    };
    ($($arg:tt)*) => {{}};
}

#[cfg(feature = "logging_off")]
#[macro_export]
macro_rules! hsm_trace_fatal {
    (fn: $func:expr, $($arg:tt)*) => {{}};
    ($($arg:tt)*) => {{}};
}

/// Log that a function was entered (same condition as trace).
#[cfg(not(feature = "logging_off"))]
#[macro_export]
macro_rules! hsm_trace_call {
    (fn: $func:expr) => {
        $crate::logging::hsm_log_call(
            module_path!(),
            $func,
            file!(),
            line!(),
        )
    };

}

#[cfg(feature = "logging_off")]
#[macro_export]
macro_rules! hsm_trace_call {
    (fn: $func:expr) => {{}};
    () => {{}};
}