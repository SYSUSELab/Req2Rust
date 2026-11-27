use crate::types::*;
use crate::window_node::WindowNode;
use std::fmt::Write;

/// WindowDumper - provides dump/debug functionality for windows.
/// Translated from OHOS Rosen::WindowDumper.
pub struct WindowDumper {
    dump_info: Vec<String>,
}

impl WindowDumper {
    pub fn new() -> Self {
        WindowDumper {
            dump_info: Vec::new(),
        }
    }

    pub fn dump(&mut self, fd: i32, args: &[String]) -> WMError {
        let mut dump_info = String::new();
        let result = self.dump_window_info(args, &mut dump_info);
        self.dump_info.push(dump_info);
        result
    }

    pub fn dump_window_info(
        &mut self,
        args: &[String],
        dump_info: &mut String,
    ) -> WMError {
        if args.is_empty() {
            return self.dump_all_window_info(dump_info);
        }
        self.show_help_info(dump_info);
        WMError::Ok
    }

    pub fn dump_all_window_info(&mut self, dump_info: &mut String) -> WMError {
        writeln!(dump_info, "WindowManager Dump:").ok();
        writeln!(dump_info, "-------------------").ok();
        // Dump all windows
        WMError::Ok
    }

    pub fn dump_screen_group_window_info(
        &mut self,
        screen_group_id: u64,
        dump_info: &mut String,
    ) -> WMError {
        writeln!(dump_info, "Screen Group: {}", screen_group_id).ok();
        WMError::Ok
    }

    pub fn append_window_node_info(
        node: &WindowNode,
        z_order: i32,
        output: &mut String,
    ) {
        let _ = writeln!(
            output,
            "  Window[{}]: name={}, type={:?}, mode={:?}, rect={}, zOrder={}",
            node.get_window_id(),
            node.get_window_name(),
            node.get_window_type(),
            node.get_window_mode(),
            node.get_window_rect(),
            z_order,
        );
    }

    pub fn is_valid_digit_string(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_digit())
    }

    pub fn dump_specified_window_info(
        &mut self,
        window_id: u32,
        _params: &[String],
        dump_info: &mut String,
    ) -> WMError {
        writeln!(dump_info, "Window {} info:", window_id).ok();
        WMError::Ok
    }

    pub fn show_help_info(&self, dump_info: &mut String) {
        writeln!(dump_info, "Usage: dump [windowId] [params]").ok();
    }

    pub fn show_illegal_args_info(
        &self,
        dump_info: &mut String,
        err_code: WMError,
    ) {
        writeln!(dump_info, "Illegal arguments, error: {:?}", err_code).ok();
    }

    pub fn get_dump_info(&self) -> &[String] {
        &self.dump_info
    }
}
