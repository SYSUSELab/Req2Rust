// ANS Service main entry point
// This binary is the system service entry point, matching the OHOS
// notification_ans_service shared library entry point

use notification_ans_service::service_ability::AdvancedNotificationServiceAbility;
use notification_ans_service::constants::ADVANCED_NOTIFICATION_SERVICE_ABILITY_ID;

fn main() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    log::info!("ANS Service starting...");

    // Create and start the service ability
    let mut ability = AdvancedNotificationServiceAbility::new(
        ADVANCED_NOTIFICATION_SERVICE_ABILITY_ID,
        true, // run on create
    );

    match ability.on_start() {
        Ok(()) => {
            log::info!("ANS Service started successfully");

            // Keep the service running
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));

                // Process any pending work
                let service = notification_ans_service::service::AdvancedNotificationService::get_instance();
                service.self_clean();
            }
        }
        Err(e) => {
            log::error!("Failed to start ANS Service: {:?}", e);
            std::process::exit(1);
        }
    }
}
