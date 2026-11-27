//! Base Transaction - Transaction state tracking and SQL generation.
//!
//! Equivalent to `OHOS::NativeRdb::BaseTransaction`.

/// Transaction types for rollback behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransType {
    RollbackSelf = 1,
    RollbackParent,
}

/// Transaction state tracker for nested transaction support.
#[derive(Debug, Clone)]
pub struct BaseTransaction {
    all_before_successful: bool,
    marked_successful: bool,
    child_failure: bool,
    trans_type: TransType,
    id: i32,
}

impl BaseTransaction {
    pub fn new(id: i32) -> Self {
        BaseTransaction {
            all_before_successful: true,
            marked_successful: false,
            child_failure: false,
            trans_type: TransType::RollbackSelf,
            id,
        }
    }

    pub fn is_all_before_successful(&self) -> bool {
        self.all_before_successful
    }

    pub fn set_all_before_successful(&mut self, successful: bool) {
        self.all_before_successful = successful;
    }

    pub fn is_marked_successful(&self) -> bool {
        self.marked_successful
    }

    pub fn set_marked_successful(&mut self, successful: bool) {
        self.marked_successful = successful;
    }

    pub fn get_type(&self) -> TransType {
        self.trans_type
    }

    pub fn is_child_failure(&self) -> bool {
        self.child_failure
    }

    pub fn set_child_failure(&mut self, failure: bool) {
        self.child_failure = failure;
    }

    pub fn get_transaction_str(&self) -> String {
        if self.id == 0 {
            "BEGIN EXCLUSIVE".to_string()
        } else {
            format!("SAVEPOINT TRANS_STR_{}", self.id)
        }
    }

    pub fn get_commit_str(&self) -> String {
        if self.id == 0 {
            "COMMIT".to_string()
        } else {
            String::new() // SAVEPOINT commits are handled differently
        }
    }

    pub fn get_rollback_str(&self) -> String {
        if self.id == 0 {
            "ROLLBACK".to_string()
        } else {
            format!("ROLLBACK TO TRANS_STR_{}", self.id)
        }
    }
}

impl Default for BaseTransaction {
    fn default() -> Self {
        BaseTransaction::new(0)
    }
}
