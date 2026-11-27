// Stub for AMS (Ability Manager Service) IPC call to move ability to background.
// In production this would call AAFwk::AbilityManagerClient::GetInstance()->DoAbilityBackground.

pub fn do_ability_background(token: u32, reason: u32) {
    eprintln!("[ability_manager] DoAbilityBackground token={}, reason={}", token, reason);
    // TODO: implement actual IPC call via c2rust adapter.
}

/// Convenience function to be used as the `ability_background` callback
/// in backup/toggle operations, forwarding with the TOGGLING reason.
pub fn background_for_toggling(token: u32) {
    do_ability_background(token, ABILITY_BG_REASON_TOGGLING);
}

/// The WindowStateChangeReason::TOGGLING value used in the C++ code.
pub const ABILITY_BG_REASON_TOGGLING: u32 = 2;
