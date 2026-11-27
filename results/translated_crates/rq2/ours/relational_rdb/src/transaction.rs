use crate::ValueObject;
use crate::ValuesBucket;
use crate::Error;
use crate::OH_Rdb_ErrCode;
use crate::Predicates;
use crate::ConflictResolution;
use crate::ResultSet;
use crate::RdbStore;
use std::rc::Rc;
use std::cell::RefCell;
use crate::Result;

pub struct Transaction {
    store: std::rc::Rc<std::cell::RefCell<crate::store::RdbStore>>,
    committed: bool,
    rolled_back: bool,
}



// unit_id: unit.rust.transaction.check_state
// description: 内部 helper，检查事务是否已提交或回滚，若是则返回 AlreadyClosed 错误。
// BEGIN GENERATED BODY unit.rust.transaction.check_state
impl Transaction {
    fn check_state(&self) -> crate::error::Result<()> {
        if self.committed || self.rolled_back {
            Err(crate::error::Error::new(
                crate::error::OH_Rdb_ErrCode::AlreadyClosed,
                "transaction already committed or rolled back",
            ))
        } else {
            Ok(())
        }
    }
}
// END GENERATED BODY unit.rust.transaction.check_state

// unit_id: unit.rust.transaction.new
// description: 创建新的 Transaction 实例，绑定到给定 store，初始状态为活跃（未提交、未回滚）。仅 crate 内部可通过 token 调用。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_oh_rdb_transaction_h, requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_transaction_h
// BEGIN GENERATED BODY unit.rust.transaction.new

// Token to restrict Transaction construction to crate internals.
pub struct TransactionToken(());

impl TransactionToken {
    pub(crate) fn new() -> Self {
        TransactionToken(())
    }
}

impl Transaction {
    pub(crate) fn new(store: Rc<RefCell<crate::RdbStore>>, _token: TransactionToken) -> Self {
        Transaction {
            store,
            committed: false,
            rolled_back: false,
        }
    }
}
// END GENERATED BODY unit.rust.transaction.new


impl Transaction {
    pub fn insert(&mut self, table: &str, bucket: &ValuesBucket, resolution: ConflictResolution) -> Result<()> {
        self.check_state()?;
        let store = self.store.borrow();
        store.insert(table, bucket, resolution).map(|_| ())
    }
}

impl Transaction {
    pub fn update(&mut self, _table: &str, bucket: &ValuesBucket, predicates: &Predicates, resolution: ConflictResolution) -> Result<()> {
        self.check_state()?;
        let store = self.store.borrow();
        store.update(Some(predicates), bucket, resolution).map(|_| ())
    }
}

impl Transaction {
    pub fn delete(&mut self, _table: &str, predicates: &Predicates, resolution: ConflictResolution) -> Result<()> {
        self.check_state()?;
        let store = self.store.borrow();
        store.delete(Some(predicates), resolution).map(|_| ())
    }
}

impl Transaction {
    pub fn batch_insert(&mut self, table: &str, buckets: &[ValuesBucket]) -> Result<()> {
        self.check_state()?;
        let store = self.store.borrow();
        store.batch_insert(table, buckets).map(|_| ())
    }
}

impl Transaction {
    pub fn commit(&mut self) -> Result<()> {
        self.check_state()?;
        let mut store = self.store.borrow_mut();
        store.inner.commit_transaction()?;
        self.committed = true;
        store.finish_transaction();
        Ok(())
    }
}

impl Transaction {
    pub fn rollback(&mut self) -> Result<()> {
        self.check_state()?;
        let mut store = self.store.borrow_mut();
        store.inner.rollback_transaction()?;
        store.finish_transaction();
        self.rolled_back = true;
        Ok(())
    }
}

// unit_id: unit.rust.transaction.query
impl Transaction {
    pub fn query(&self, predicates: &Predicates, columns: &[&str]) -> Result<Box<dyn ResultSet>> {
        self.check_state()?;
        let store = self.store.borrow();
        store.query(predicates, columns)
    }
}

// unit_id: unit.rust.transaction.query_sql
impl Transaction {
    pub fn query_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Box<dyn ResultSet>> {
        self.check_state()?;
        let store = self.store.borrow();
        store.query_sql(sql, args)
    }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.committed && !self.rolled_back {
            if let Ok(mut store) = self.store.try_borrow_mut() {
                let _ = store.inner.rollback_transaction();
                store.finish_transaction();
            }
        }
    }
}
