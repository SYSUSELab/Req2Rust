// 提供线程安全队列 ThreadQueue 等同步原语，用于客户端内部事件分发和并发控制。

use std::sync::{Mutex, Condvar};
use std::collections::VecDeque;
use std::time::Duration;


// unit_id: unit.rust.threading.closed_error
// description: 表示对已关闭的 ThreadQueue 执行 put 操作时的错误类型。该类型为单元结构体，可克隆、调试打印。
// BEGIN GENERATED BODY unit.rust.threading.closed_error
#[derive(Debug, Clone, Copy)]
pub struct Closed;

impl std::fmt::Display for Closed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ThreadQueue is closed")
    }
}
// END GENERATED BODY unit.rust.threading.closed_error

// unit_id: unit.rust.threading.thread_queue_struct
// description: 泛型线程安全队列，支持多生产者多消费者。内部使用互斥锁保护双端队列和关闭标志，条件变量用于消费者阻塞等待。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_thread_queue_h
// BEGIN GENERATED BODY unit.rust.threading.thread_queue_struct
struct InnerQueue<T> {
    que: VecDeque<T>,
    closed: bool,
}

pub struct ThreadQueue<T> {
    inner: Mutex<InnerQueue<T>>,
    condvar: Condvar,
}
// END GENERATED BODY unit.rust.threading.thread_queue_struct

// unit_id: unit.rust.threading.thread_queue_new
// description: 构造一个空的 ThreadQueue，关闭标志初始化为 false。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_thread_queue_h
// BEGIN GENERATED BODY unit.rust.threading.thread_queue_new
impl<T> ThreadQueue<T> {
pub fn new() -> Self {
    Self {
        inner: Mutex::new(InnerQueue { que: VecDeque::new(), closed: false }),
        condvar: Condvar::new(),
    }
}
}
// END GENERATED BODY unit.rust.threading.thread_queue_new

// unit_id: unit.rust.threading.thread_queue_put
// description: 向队列尾部插入一个元素。如果队列已关闭，则返回 Err(Closed) 且不插入；否则插入并通知一个阻塞的消费者（如果有）。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_thread_queue_h
// BEGIN GENERATED BODY unit.rust.threading.thread_queue_put
impl<T> ThreadQueue<T> {
    pub fn put(&self, item: T) -> Result<(), Closed> {
        let mut inner = self.inner.lock().unwrap();
        if inner.closed {
            return Err(Closed);
        }
        inner.que.push_back(item);
        self.condvar.notify_one();
        Ok(())
    }
}
// END GENERATED BODY unit.rust.threading.thread_queue_put

// unit_id: unit.rust.threading.thread_queue_get
// description: 从队列头部移除并返回一个元素。如果队列为空且未关闭，阻塞当前线程直到有元素入队或队列关闭。队列关闭且为空时返回 Err(Closed)，否则返回 Ok(item)。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_thread_queue_h
// BEGIN GENERATED BODY unit.rust.threading.thread_queue_get
impl<T> ThreadQueue<T> {
    pub fn get(&self) -> Result<T, Closed> {
        let mut inner = self.inner.lock().unwrap();
        loop {
            if let Some(item) = inner.que.pop_front() {
                return Ok(item);
            }
            if inner.closed {
                return Err(Closed);
            }
            inner = self.condvar.wait(inner).unwrap();
        }
    }
}
// END GENERATED BODY unit.rust.threading.thread_queue_get

// unit_id: unit.rust.threading.thread_queue_try_get_for
// description: 在指定的超时时间内尝试从队列获取一个元素。如果在超时前成功获取，返回 Some(item)；如果超时到期或队列关闭且为空，返回 None。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_thread_queue_h
// BEGIN GENERATED BODY unit.rust.threading.thread_queue_try_get_for
impl<T> ThreadQueue<T> {
    pub fn try_get_for(&self, dur: Duration) -> Option<T> {
        use std::time::Instant;
        let start = Instant::now();
        let mut inner = self.inner.lock().unwrap();
        loop {
            if let Some(item) = inner.que.pop_front() {
                return Some(item);
            }
            if inner.closed {
                return None;
            }
            let elapsed = start.elapsed();
            if elapsed >= dur {
                return None;
            }
            let remaining = dur - elapsed;
            let (new_inner, timeout_res) = self.condvar.wait_timeout(inner, remaining).unwrap();
            inner = new_inner;
            if timeout_res.timed_out() {
                return None;
            }
        }
    }
}
// END GENERATED BODY unit.rust.threading.thread_queue_try_get_for

// unit_id: unit.rust.threading.thread_queue_close
// description: 关闭队列，阻止后续 put 操作，并唤醒所有正在阻塞等待的消费者。关闭操作不可逆。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_thread_queue_h
// BEGIN GENERATED BODY unit.rust.threading.thread_queue_close
impl<T> ThreadQueue<T> {
    pub fn close(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.closed = true;
        self.condvar.notify_all();
    }

    pub fn is_closed(&self) -> bool {
        self.inner.lock().unwrap().closed
    }
}
// END GENERATED BODY unit.rust.threading.thread_queue_close
