// Simple GE log module to mimic C++ LOGE/LOGD macros

pub fn LOGE(msg: &str) {
    eprintln!("[GE_LOGE] {}", msg);
}

pub fn LOGD(msg: &str) {
    eprintln!("[GE_LOGD] {}", msg);
}
