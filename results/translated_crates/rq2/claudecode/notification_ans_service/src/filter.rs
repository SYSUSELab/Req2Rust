use crate::error::AnsResult;
use crate::record::NotificationRecord;
use std::sync::Arc;

/// Filter trait for notification pipeline
/// Matching OHOS Notification::INotificationFilter
pub trait Filter: Send + Sync {
    /// Start the filter
    fn on_start(&self) {}

    /// Stop the filter
    fn on_stop(&self) {}

    /// Filter a notification during publish
    fn on_publish(&self, record: &NotificationRecord) -> AnsResult<()>;
}

/// Filter chain that executes filters in sequence
pub struct FilterChain {
    filters: Vec<Box<dyn Filter>>,
}

impl FilterChain {
    pub fn new() -> Self {
        FilterChain {
            filters: Vec::new(),
        }
    }

    pub fn add_filter(&mut self, filter: Box<dyn Filter>) {
        self.filters.push(filter);
    }

    pub fn start_all(&self) {
        for filter in &self.filters {
            filter.on_start();
        }
    }

    pub fn stop_all(&self) {
        for filter in &self.filters {
            filter.on_stop();
        }
    }

    pub fn execute(&self, record: &NotificationRecord) -> AnsResult<()> {
        for filter in &self.filters {
            filter.on_publish(record)?;
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.filters.is_empty()
    }
}

impl Default for FilterChain {
    fn default() -> Self {
        Self::new()
    }
}
