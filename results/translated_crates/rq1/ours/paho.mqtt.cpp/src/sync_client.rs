use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct SyncClient {
    async_client: Arc<dyn crate::AsyncClient>,
    timeout: Duration,
    callback: Arc<Mutex<Option<Arc<dyn crate::Callback>>>>,
}

struct CallbackForwarder {
    inner: Arc<Mutex<Option<Arc<dyn crate::Callback>>>>,
}

impl crate::Callback for CallbackForwarder {
    fn connected(&self, cause: &str) {
        let cause = cause.to_owned();
        let cb = {
            let lock = self.inner.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            thread::spawn(move || {
                cb.connected(&cause);
            }).join().unwrap();
        }
    }
    fn connection_lost(&self, cause: &str) {
        let cause = cause.to_owned();
        let cb = {
            let lock = self.inner.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            thread::spawn(move || {
                cb.connection_lost(&cause);
            }).join().unwrap();
        }
    }
    fn message_arrived(&self, msg: crate::Message) {
        let cb = {
            let lock = self.inner.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            cb.message_arrived(msg);
        }
    }
    fn delivery_complete(&self, token: &crate::Token) {
        let cb = {
            let lock = self.inner.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            std::thread::scope(|s| {
                s.spawn(|| {
                    cb.delivery_complete(token);
                });
            });
        }
    }
}

impl SyncClient {
    pub fn new(async_client: Box<dyn crate::AsyncClient>, timeout: Duration) -> Self {
        let async_client: Arc<dyn crate::AsyncClient> = Arc::from(async_client);
        let callback = Arc::new(Mutex::new(None::<Arc<dyn crate::Callback>>));
        let forwarder = CallbackForwarder { inner: Arc::clone(&callback) };
        async_client.set_callback(Box::new(forwarder)).expect("failed to set callback forwarder");
        Self { async_client, timeout, callback }
    }

    pub fn set_timeout(&mut self, timeout: Duration) { self.timeout = timeout; }

    pub fn connect(&self, opts: Option<&crate::ConnectOptions>) -> Result<crate::ConnectResponse, crate::Error> {
        self.async_client.start_consuming()?;
        let default_opts;
        let opts = match opts {
            Some(o) => o,
            None => { default_opts = crate::ConnectOptions::builder().build(); &default_opts }
        };
        let tok = self.async_client.connect(opts)?;
        match tok.wait_for(self.timeout) {
            Some(Ok(crate::TokenResponse::Connect(resp))) => Ok(resp),
            Some(Err(e)) => Err(e),
            None => Err(crate::Error::Timeout),
            _ => Err(crate::Error::Timeout),
        }
    }

    pub fn publish_topic_payload(&self, topic: &str, payload: &[u8], qos: u8, retained: bool) -> Result<(), crate::Error> {
        let msg = crate::Message::new(topic, payload, qos, retained, None)?;
        let tok = self.async_client.publish(msg)?;
        match tok.wait_for(self.timeout) {
            Some(_) => Ok(()),
            None => Err(crate::Error::Timeout),
        }
    }

    pub fn publish_message(&self, msg: &crate::Message) -> Result<(), crate::Error> {
        let msg = msg.clone();
        let tok = self.async_client.publish(msg)?;
        let _ = tok.wait();
        Ok(())
    }

    pub fn publish_owned_message(&self, msg: crate::Message) -> Result<(), crate::Error> {
        let tok = self.async_client.publish(msg)?;
        match tok.wait_for(self.timeout) {
            Some(_) => Ok(()),
            None => Err(crate::Error::Timeout),
        }
    }

    pub fn subscribe(&self, topic: &str, qos: u8, opts: Option<&crate::SubscribeOptions>) -> Result<crate::SubscribeResponse, crate::Error> {
        let tok = self.async_client.subscribe(topic, qos, opts)?;
        match tok.wait_for(self.timeout) {
            Some(Ok(crate::TokenResponse::Subscribe(resp))) => Ok(resp),
            Some(Err(e)) => Err(e),
            None => Err(crate::Error::Timeout),
            _ => Err(crate::Error::Timeout),
        }
    }

    pub fn unsubscribe(&self, topic: &str) -> Result<(), crate::Error> {
        let tok = self.async_client.unsubscribe(topic)?;
        match tok.wait_for(self.timeout) {
            Some(Ok(_)) => Ok(()),
            Some(Err(e)) => Err(e),
            None => Err(crate::Error::Timeout),
        }
    }

    pub fn disconnect(&self, timeout: Option<Duration>) -> Result<(), crate::Error> {
        let time = timeout.unwrap_or(self.timeout);
        let opts = crate::DisconnectOptions::new().timeout(time);
        let tok = self.async_client.disconnect(&opts)?;
        match tok.wait_for(time) {
            Some(Ok(_)) => Ok(()),
            Some(Err(e)) => Err(e),
            None => Err(crate::Error::Timeout),
        }
    }

    pub fn set_callback(&mut self, cb: Box<dyn crate::Callback>) {
        *self.callback.lock().unwrap() = Some(Arc::from(cb));
    }

    pub fn start_consuming(&self) -> Result<(), crate::Error> {
        self.async_client.start_consuming()
    }

    pub fn stop_consuming(&self) {
        self.async_client.stop_consuming()
    }

    pub fn try_consume_message(&self) -> Result<crate::TryConsumeResult, crate::Error> {
        self.async_client.try_consume_message()
    }

    pub fn consume_message(&self) -> Result<Option<crate::Message>, crate::Error> {
        self.async_client.consume_message()
    }
}

impl crate::Callback for SyncClient {
    fn connected(&self, cause: &str) {
        let cb = {
            let lock = self.callback.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            cb.connected(cause);
        }
    }
    fn connection_lost(&self, cause: &str) {
        let cb = {
            let lock = self.callback.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            cb.connection_lost(cause);
        }
    }
    fn message_arrived(&self, msg: crate::Message) {
        let cb = {
            let lock = self.callback.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            cb.message_arrived(msg);
        }
    }
    fn delivery_complete(&self, token: &crate::Token) {
        let cb = {
            let lock = self.callback.lock().unwrap();
            lock.clone()
        };
        if let Some(cb) = cb {
            cb.delivery_complete(token);
        }
    }
}