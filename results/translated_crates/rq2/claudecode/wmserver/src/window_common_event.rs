use crate::types::*;

/// WindowCommonEvent - handles system common events (e.g., account switch).
/// Translated from OHOS Rosen::WindowCommonEvent.
pub struct WindowCommonEvent {
    subscribed: bool,
}

impl WindowCommonEvent {
    pub fn new() -> Self {
        WindowCommonEvent {
            subscribed: false,
        }
    }

    pub fn subscriber_event(&mut self) {
        self.subscribed = true;
    }

    pub fn un_subscriber_event(&mut self) {
        self.subscribed = false;
    }

    pub fn on_receive_event(&self, _data: &[u8]) {
        // Handle received common events
    }

    pub fn handle_account_switched(&self, account_id: i32) {
        // Handle account switch event
        let _ = account_id;
    }
}
