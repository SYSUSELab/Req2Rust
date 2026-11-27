use crate::rs_adapter;

pub fn flush_rs_transaction() {
    rs_adapter::flush_rs_transaction();
}

pub fn apply_security_layer(_window_id: u32, _mode: bool) {}
pub fn apply_skip_layer(_window_id: u32) {}
