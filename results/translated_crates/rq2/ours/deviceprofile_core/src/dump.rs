use std::sync::atomic::{AtomicU32, Ordering};
use std::fmt;

pub trait UidProvider: Send + Sync + fmt::Debug {
    fn get_calling_uid(&self) -> u32;
}

static UID_PROVIDER: std::sync::OnceLock<Box<dyn UidProvider>> = std::sync::OnceLock::new();
static MOCK_UID_STORE: AtomicU32 = AtomicU32::new(0);

#[derive(Debug)]
struct OhosUidProvider;

impl UidProvider for OhosUidProvider {
    fn get_calling_uid(&self) -> u32 {
        #[cfg(feature = "ohos")]
        {
            extern "C" {
                fn GetCallingUid() -> u32;
            }
            unsafe { GetCallingUid() }
        }
        #[cfg(not(feature = "ohos"))]
        {
            eprintln!("[dump] OhosUidProvider: GetCallingUid stub returns 0; link real IPC library for production.");
            0
        }
    }
}

#[derive(Debug)]
struct MockUidProvider;

impl UidProvider for MockUidProvider {
    fn get_calling_uid(&self) -> u32 {
        MOCK_UID_STORE.load(Ordering::SeqCst)
    }
}

pub fn set_provider_for_testing(provider: Box<dyn UidProvider>) {
    UID_PROVIDER.set(provider).expect("UID provider already set");
}

pub struct DeviceProfileDumper;

impl DeviceProfileDumper {
    pub fn can_dump() -> bool {
        let uid = UID_PROVIDER
            .get()
            .map(|p| p.get_calling_uid())
            .unwrap_or(0);
        uid == 1212
    }

    pub fn set_mock_uid(uid: u32) {
        MOCK_UID_STORE.store(uid, Ordering::SeqCst);
        // Ensure that a MockUidProvider is installed; do not overwrite an already set custom provider.
        let _ = UID_PROVIDER.get_or_init(|| Box::new(MockUidProvider));
    }

    pub fn show_help(result: &mut String) {
        result.push_str("DeviceProfile Dump options:\n  [-h] [cmd]...\n");
    }

    pub fn illegal_input(result: &mut String) {
        result.push_str("The arguments are illegal and you can enter '-h' for help.\n");
    }

    pub fn dump(args: &[String], result: &mut String) -> bool {
        result.clear();
        if !Self::can_dump() {
            result.push_str("Dump failed, not allowed");
            return false;
        }
        if args.is_empty() {
            result.push_str("DeviceProfile Dump:\n");
            true
        } else if args.len() == 1 && args[0] == "-h" {
            Self::show_help(result);
            true
        } else {
            Self::illegal_input(result);
            false
        }
    }

    pub fn install_production_uid_provider() {
        let _ = UID_PROVIDER.get_or_init(|| Box::new(OhosUidProvider));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_can_dump_with_mock_uid() {
        DeviceProfileDumper::set_mock_uid(1212);
        assert!(DeviceProfileDumper::can_dump(), "can_dump should return true when UID is 1212");

        DeviceProfileDumper::set_mock_uid(0);
        assert!(!DeviceProfileDumper::can_dump(), "can_dump should return false when UID is 0");

        DeviceProfileDumper::set_mock_uid(9999);
        assert!(!DeviceProfileDumper::can_dump(), "can_dump should return false for any UID other than 1212");
    }

    #[test]
    fn test_dump_default_output() {
        DeviceProfileDumper::set_mock_uid(1212);
        let mut result = String::new();
        let args: Vec<String> = vec![];
        let ret = DeviceProfileDumper::dump(&args, &mut result);
        assert!(ret, "dump should return true for empty args with UID 1212");
        assert_eq!(result, "DeviceProfile Dump:\n");
    }

    #[test]
    fn test_dump_help() {
        DeviceProfileDumper::set_mock_uid(1212);
        let mut result = String::new();
        let args = vec!["-h".to_string()];
        let ret = DeviceProfileDumper::dump(&args, &mut result);
        assert!(ret, "dump should return true for -h");
        assert_eq!(result, "DeviceProfile Dump options:\n  [-h] [cmd]...\n");
    }

    #[test]
    fn test_dump_illegal_args() {
        DeviceProfileDumper::set_mock_uid(1212);
        let mut result = String::new();
        let args = vec!["unknown".to_string()];
        let ret = DeviceProfileDumper::dump(&args, &mut result);
        assert!(!ret, "dump should return false for illegal args");
        assert_eq!(result, "The arguments are illegal and you can enter '-h' for help.\n");
    }

    #[test]
    fn test_dump_not_allowed() {
        DeviceProfileDumper::set_mock_uid(0);
        let mut result = String::new();
        let args: Vec<String> = vec![];
        let ret = DeviceProfileDumper::dump(&args, &mut result);
        assert!(!ret, "dump should return false when not allowed");
        assert_eq!(result, "Dump failed, not allowed");
    }
}
