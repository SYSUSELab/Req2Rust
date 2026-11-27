//! Connection Pool - Thread-safe connection pool.
//!
//! Equivalent to `OHOS::NativeRdb::ConnectionPool`.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use rusqlite::Connection as SqliteConn;

use crate::types::rdb_store_config::{RdbStoreConfig, JournalMode, CryptoParam};
use crate::types::rdb_types::{RebuiltType};
use crate::sqlite::connection::{SqliteConnection, SharedConn, ConnError, ConnResult};

/// A node in the connection pool tracking usage.
struct ConnNode {
    using_: bool,
    tid: i64,
    id: i32,
    time: Instant,
    connect: SharedConn,
    meta: SqliteConnection,
}

impl ConnNode {
    fn new(meta: SqliteConnection, connect: SharedConn) -> Self {
        ConnNode {
            using_: false,
            tid: 0,
            id: meta.id(),
            time: Instant::now(),
            connect,
            meta,
        }
    }

    fn is_recyclable(&self) -> bool {
        self.meta.is_recyclable()
    }
}

/// Container for managing connections of a specific type.
struct Container {
    disable: bool,
    max: i32,
    total: i32,
    count: i32,
    timeout: Duration,
    nodes: VecDeque<Arc<Mutex<ConnNode>>>,
    mutex: Mutex<()>,
    cond: Condvar,
}

impl Container {
    fn new() -> Self {
        Container {
            disable: true,
            max: 0,
            total: 0,
            count: 0,
            timeout: Duration::from_secs(2),
            nodes: VecDeque::new(),
            mutex: Mutex::new(()),
            cond: Condvar::new(),
        }
    }

    fn init_members(&mut self, max: i32, timeout_secs: i64, disable: bool) {
        self.max = max;
        self.disable = disable;
        self.timeout = Duration::from_secs(timeout_secs as u64);
    }

    fn is_full(&self) -> bool {
        self.count >= self.max
    }

    fn create_node(&mut self, meta: SqliteConnection, connect: SharedConn) -> Arc<Mutex<ConnNode>> {
        self.count += 1;
        self.total += 1;
        let node = Arc::new(Mutex::new(ConnNode::new(meta, connect)));
        self.nodes.push_back(node.clone());
        node
    }

    fn clear(&mut self) {
        self.nodes.clear();
        self.count = 0;
    }
}

/// Thread-safe connection pool for managing SQLite connections.
pub struct ConnectionPool {
    config: RdbStoreConfig,
    writers: Mutex<Container>,
    readers: Mutex<Container>,
    max_reader: i32,
    is_in_transaction: std::sync::atomic::AtomicBool,
}

impl ConnectionPool {
    pub const LIMITATION: i32 = 1024;

    pub fn create(config: &RdbStoreConfig) -> ConnResult<Arc<ConnectionPool>> {
        let mut pool = ConnectionPool {
            config: config.clone(),
            writers: Mutex::new(Container::new()),
            readers: Mutex::new(Container::new()),
            max_reader: 0,
            is_in_transaction: std::sync::atomic::AtomicBool::new(false),
        };

        {
            let mut writers = pool.writers.lock().unwrap();
            writers.init_members(1, config.get_write_time() as i64, false);
        }
        {
            let max_r = pool.get_max_readers(config);
            pool.max_reader = max_r;
            let mut readers = pool.readers.lock().unwrap();
            readers.init_members(max_r, config.get_read_time() as i64, false);
        }

        Ok(Arc::new(pool))
    }

    fn get_max_readers(&self, config: &RdbStoreConfig) -> i32 {
        if config.get_journal_mode().is_wal() {
            config.get_read_con_size().max(1).min(16)
        } else {
            1
        }
    }

    /// Acquires a connection from the pool.
    pub fn acquire_connection(&self, is_read_only: bool) -> ConnResult<SharedConn> {
        if is_read_only {
            self.acquire_from(&self.readers, &self.config, false)
        } else {
            self.acquire_from(&self.writers, &self.config, true)
        }
    }

    fn acquire_from(
        &self,
        container: &Mutex<Container>,
        config: &RdbStoreConfig,
        is_writer: bool,
    ) -> ConnResult<SharedConn> {
        let mut guard = container.lock().unwrap();

        // Look for an idle connection
        for node in &guard.nodes {
            let mut n = node.lock().unwrap();
            if !n.using_ {
                n.using_ = true;
                n.time = Instant::now();
                return Ok(n.connect.clone());
            }
        }

        // If not full, create a new connection
        if !guard.is_full() {
            let (meta, db) = SqliteConnection::open(config, is_writer)?;
            let node = guard.create_node(meta, db);
            {
                let mut n = node.lock().unwrap();
                n.using_ = true;
                n.time = Instant::now();
                return Ok(n.connect.clone());
            }
        }

        // Wait for a connection with a simple retry loop
        let timeout = guard.timeout;
        let start = Instant::now();
        drop(guard);

        while start.elapsed() < timeout {
            std::thread::sleep(Duration::from_millis(10));
            let guard = container.lock().unwrap();
            for node in &guard.nodes {
                let mut n = node.lock().unwrap();
                if !n.using_ {
                    n.using_ = true;
                    n.time = Instant::now();
                    return Ok(n.connect.clone());
                }
            }
            drop(guard);
        }

        Err(ConnError::new(-1, "Connection pool exhausted after timeout"))
    }

    /// Releases a connection back to the pool.
    pub fn release_connection(&self, _conn: &SharedConn) {
        // Mark as unused in the pool
        if let Ok(mut readers) = self.readers.lock() {
            for node in &readers.nodes {
                if let Ok(mut n) = node.lock() {
                    n.using_ = false;
                }
            }
            readers.cond.notify_one();
        }
        if let Ok(mut writers) = self.writers.lock() {
            for node in &writers.nodes {
                if let Ok(mut n) = node.lock() {
                    n.using_ = false;
                }
            }
            writers.cond.notify_one();
        }
    }

    /// Rekeys all connections.
    pub fn rekey(&self, crypto_param: &CryptoParam) -> ConnResult<()> {
        let writers = self.writers.lock().unwrap();
        for node in &writers.nodes {
            if let Ok(n) = node.lock() {
                crate::sqlite::connection::rekey_db(&n.connect, crypto_param)?;
            }
        }
        Ok(())
    }

    /// Configures locale on all connections.
    pub fn config_locale(&self, locale: &str) -> ConnResult<()> {
        let writers = self.writers.lock().unwrap();
        for node in &writers.nodes {
            if let Ok(n) = node.lock() {
                crate::sqlite::connection::config_locale_db(&n.connect, locale)?;
            }
        }
        Ok(())
    }

    /// Closes all connections.
    pub fn close_all_connections(&self) {
        if let Ok(mut writers) = self.writers.lock() {
            writers.clear();
        }
        if let Ok(mut readers) = self.readers.lock() {
            readers.clear();
        }
    }

    pub fn is_in_transaction(&self) -> bool {
        self.is_in_transaction.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn set_in_transaction(&self, in_trans: bool) {
        self.is_in_transaction.store(in_trans, std::sync::atomic::Ordering::Release);
    }
}
