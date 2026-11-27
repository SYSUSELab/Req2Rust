// client.rs - MQTT 异步和同步客户端
// 对应 C++ 文件:
//   include/mqtt/async_client.h, src/async_client.cpp
//   include/mqtt/client.h, src/client.cpp
//   include/mqtt/iasync_client.h
// 纯 Rust 实现，不依赖外部 C 库

use std::collections::{HashMap, VecDeque};
use std::io::{Cursor, Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::callback::CallbackPtr;
use crate::error::{Error, Result};
use crate::message::{Message, MessagePtr};
use crate::options::{
    ConnectOptions, CreateOptions, DisconnectOptions, MQTTVERSION_3_1_1, MQTTVERSION_5,
    SubscribeOptions,
};
use crate::packet::{
    self, ConnAckPacket, ConnectFlags, ConnectPacket, DisconnectPacket, PacketType,
    PublishPacket, PubAckPacket, SubAckPacket, SubscribePacket, SubscriptionRequest,
    UnsubAckPacket, UnsubscribePacket,
};
use crate::persistence::{ClientPersistence, NoPersistence};
use crate::properties::Properties;
use crate::reason_code::ReasonCode;
use crate::token::{
    DeliveryTokenPtr, ServerResponse, Token, TokenPtr, TokenType,
    ConnectResponse, SubscribeResponse, UnsubscribeResponse,
};
use crate::transport::{self, Transport};

// ==========================================================================
// 内部状态
// ==========================================================================

/// 待处理的发布信息
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct PendingPublish {
    topic: String,
    packet_id: u16,
    payload: Vec<u8>,
    qos: u8,
    properties: Properties,
}

/// 订阅记录
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct SubscriptionRecord {
    topic_filter: String,
    qos: u8,
}

/// 异步客户端内部状态
#[allow(dead_code)]
struct AsyncClientInner {
    /// 服务器 URI
    server_uri: String,
    /// 客户端 ID
    client_id: String,
    /// MQTT 协议版本
    mqtt_version: i32,
    /// 传输层
    transport: Option<Box<dyn Transport>>,
    /// 是否已连接
    connected: bool,
    /// 连接选项
    connect_options: Option<ConnectOptions>,
    /// 持久化
    persistence: Box<dyn ClientPersistence>,
    /// 用户回调
    user_callback: Option<CallbackPtr>,
    /// 消息处理器 (用于消费 API)
    message_handler: Option<Box<dyn Fn(MessagePtr) + Send + Sync>>,
    /// 待处理的令牌（按操作类型）
    pending_tokens: HashMap<TokenType, Vec<TokenPtr>>,
    /// 待处理的投递令牌 (按 packet_id)
    pending_delivery: HashMap<u16, DeliveryTokenPtr>,
    /// 消息队列 (用于同步消费)
    message_queue: VecDeque<MessagePtr>,
    /// 下一个分组 ID
    next_packet_id: u16,
    /// 订阅列表
    subscriptions: Vec<SubscriptionRecord>,
    /// 待发送的发布消息 (QoS 1/2)
    pending_publishes: VecDeque<PendingPublish>,
    /// 上次活跃时间
    last_activity: Instant,
    /// 保活间隔
    keep_alive: Duration,
    /// 自动重连
    auto_reconnect: bool,
    /// 重连的最大缓冲消息数
    max_buffered_messages: Option<i32>,
    /// 断开时也发送缓冲消息
    send_while_disconnected: bool,
}

impl AsyncClientInner {
    fn new(server_uri: String, client_id: String) -> Self {
        AsyncClientInner {
            server_uri,
            client_id,
            mqtt_version: MQTTVERSION_3_1_1,
            transport: None,
            connected: false,
            connect_options: None,
            persistence: Box::new(NoPersistence),
            user_callback: None,
            message_handler: None,
            pending_tokens: HashMap::new(),
            pending_delivery: HashMap::new(),
            message_queue: VecDeque::new(),
            next_packet_id: 1,
            subscriptions: Vec::new(),
            pending_publishes: VecDeque::new(),
            last_activity: Instant::now(),
            keep_alive: Duration::from_secs(60),
            auto_reconnect: false,
            max_buffered_messages: None,
            send_while_disconnected: false,
        }
    }

    fn next_packet_id(&mut self) -> u16 {
        let id = self.next_packet_id;
        self.next_packet_id = self.next_packet_id.wrapping_add(1);
        if self.next_packet_id == 0 {
            self.next_packet_id = 1;
        }
        id
    }

    fn add_token(&mut self, token: TokenPtr) {
        let tt = token.token_type();
        self.pending_tokens.entry(tt).or_default().push(token);
    }

    fn remove_token_by_type(&mut self, token_type: TokenType) -> Option<TokenPtr> {
        self.pending_tokens
            .get_mut(&token_type)
            .and_then(|v| v.pop())
    }

    fn get_token_by_type(&self, token_type: TokenType) -> Option<TokenPtr> {
        self.pending_tokens
            .get(&token_type)
            .and_then(|v| v.last().cloned())
    }
}

// ==========================================================================
// AsyncClient — 异步 MQTT 客户端
// ==========================================================================

/// 异步 MQTT 客户端
/// 提供非阻塞方法与 MQTT 服务器通信
pub struct AsyncClient {
    inner: Mutex<AsyncClientInner>,
}

impl AsyncClient {
    /// 创建新的异步客户端
    pub fn new(server_uri: impl Into<String>, client_id: impl Into<String>) -> Result<Self> {
        let uri = server_uri.into();
        let id = client_id.into();
        if uri.is_empty() {
            return Err(Error::InvalidArgument("Server URI is required".into()));
        }
        let inner = AsyncClientInner::new(uri, id);
        Ok(AsyncClient {
            inner: Mutex::new(inner),
        })
    }

    /// 使用 CreateOptions 创建新客户端
    pub fn new_with_options(opts: &CreateOptions) -> Result<Self> {
        let uri = opts.server_uri.clone()
            .ok_or_else(|| Error::InvalidArgument("Server URI is required".into()))?;
        let id = opts.client_id.clone().unwrap_or_default();
        let client = Self::new(uri, id)?;
        {
            let mut inner = client.inner.lock().unwrap();
            inner.mqtt_version = opts.mqtt_version;
            inner.max_buffered_messages = opts.max_buffered_messages;
            inner.send_while_disconnected = opts.send_while_disconnected;
        }
        Ok(client)
    }

    // ----- 连接 -----

    /// 使用默认选项连接到 MQTT 服务器
    pub fn connect_default(&self) -> Result<TokenPtr> {
        self.connect(ConnectOptions::default())
    }

    /// 使用指定选项连接到 MQTT 服务器
    pub fn connect(&self, options: ConnectOptions) -> Result<TokenPtr> {
        let token = Arc::new(Token::new(TokenType::Connect));
        let mut inner = self.inner.lock().unwrap();

        // 保存连接选项用于重连
        inner.connect_options = Some(options.clone());
        inner.keep_alive = options.keep_alive_interval;
        inner.auto_reconnect = options.automatic_reconnect;

        // 建立传输连接
        let transport = transport::create_transport(&inner.server_uri)?;
        transport.set_read_timeout(Some(options.connect_timeout))?;
        inner.transport = Some(transport);

        // 构建 CONNECT 包
        let connect_flags = ConnectFlags {
            clean_start: options.clean_start,
            will_flag: options.will_options.is_some(),
            will_qos: options.will_options.as_ref().map_or(0, |w| w.qos as u8),
            will_retain: options.will_options.as_ref().map_or(false, |w| w.retained),
            password_flag: options.password.is_some(),
            username_flag: options.user_name.is_some(),
        };

        let protocol_level = match options.mqtt_version {
            MQTTVERSION_5 => 5u8,
            _ => 4u8, // MQTT v3.1.1
        };

        let connect_pkt = ConnectPacket {
            protocol_name: "MQTT".to_string(),
            protocol_level,
            connect_flags,
            keep_alive: options.keep_alive_interval.as_secs() as u16,
            properties: options.properties.clone(),
            client_id: inner.client_id.clone(),
            will_topic: options.will_options.as_ref().and_then(|w| w.topic.clone()),
            will_payload: options.will_options.as_ref().and_then(|w| w.payload.clone()),
            username: options.user_name.clone(),
            password: options.password.clone(),
        };

        let data = connect_pkt.encode();

        // 发送 CONNECT 包
        if let Some(ref mut transport) = inner.transport {
            transport.write_all(&data)?;
            transport.flush()?;
        } else {
            return Err(Error::Connection("No transport available".into()));
        }

        // 读取 CONNACK 响应
        let mut buf = [0u8; 1024];
        let n = inner.transport.as_mut().unwrap().read(&mut buf)?;
        let mut cursor = Cursor::new(&buf[..n]);

        let connack = ConnAckPacket::decode(&mut cursor)?;

        if connack.reason_code.is_error() {
            token.mark_failure(-1, connack.reason_code, format!("CONNECT failed: {}", connack.reason_code));
            inner.connected = false;
            return Err(Error::ServerRefused(connack.reason_code));
        }

        inner.connected = true;
        inner.mqtt_version = options.mqtt_version;
        inner.last_activity = Instant::now();

        let response = ServerResponse::Connect(ConnectResponse {
            server_uri: inner.server_uri.clone(),
            mqtt_version: inner.mqtt_version,
            session_present: connack.session_present,
            reason_code: connack.reason_code,
        });

        token.mark_success(response);
        inner.add_token(token.clone());

        // 通知回调
        if let Some(ref cb) = inner.user_callback {
            cb.connected("Connection accepted");
        }

        Ok(token)
    }

    /// 重连
    pub fn reconnect(&self) -> Result<TokenPtr> {
        let opts = {
            let inner = self.inner.lock().unwrap();
            inner.connect_options.clone()
                .ok_or_else(|| Error::Connection("No previous connect options for reconnect".into()))?
        };
        self.connect(opts)
    }

    // ----- 断开连接 -----

    /// 断开连接
    pub fn disconnect(&self, opts: Option<DisconnectOptions>) -> Result<TokenPtr> {
        let token = Arc::new(Token::new(TokenType::Disconnect));
        let mut inner = self.inner.lock().unwrap();

        if !inner.connected {
            token.mark_complete();
            return Ok(token);
        }

        let disconnect_opts = opts.unwrap_or_default();

        // 发送 DISCONNECT 包
        let disconnect_pkt = DisconnectPacket {
            reason_code: disconnect_opts.reason_code,
            properties: disconnect_opts.properties.clone(),
        };

        if let Some(ref mut transport) = inner.transport {
            let data = disconnect_pkt.encode();
            let _ = transport.write_all(&data);
            let _ = transport.flush();
            let _ = transport.close();
        }

        inner.connected = false;
        inner.transport = None;
        inner.last_activity = Instant::now();

        token.mark_complete();

        // 通知回调
        if let Some(ref cb) = inner.user_callback {
            cb.connection_lost("Disconnected");
        }

        Ok(token)
    }

    // ----- 发布消息 -----

    /// 发布二进制消息到指定话题
    pub fn publish_binary(
        &self,
        topic: String,
        payload: Vec<u8>,
        qos: i32,
        retained: bool,
        properties: Option<Properties>,
    ) -> Result<DeliveryTokenPtr> {
        let token = Arc::new(Token::new_with_topic(TokenType::Publish, topic.clone()));

        let (packet_id, pkt_data) = {
            let mut inner = self.inner.lock().unwrap();

            if !inner.connected {
                // 缓存消息（如果有缓冲配置）
                if inner.send_while_disconnected {
                    // 简单保存到持久化
                    return Err(Error::Disconnected);
                }
                return Err(Error::Disconnected);
            }

            let packet_id = if qos > 0 {
                let pid = inner.next_packet_id();
                token.set_message_id(pid as i32);
                Some(pid)
            } else {
                None
            };

            let publish_pkt = PublishPacket {
                dup: false,
                qos: qos as u8,
                retain: retained,
                topic: topic.clone(),
                packet_id,
                properties: properties.clone().unwrap_or_default(),
                payload: payload.clone(),
            };

            let data = publish_pkt.encode();

            if qos > 0 {
                inner.pending_delivery.insert(packet_id.unwrap(), token.clone());
            }

            (packet_id, data)
        };

        // 发送数据
        {
            let mut inner = self.inner.lock().unwrap();
            if let Some(ref mut transport) = inner.transport {
                transport.write_all(&pkt_data)?;
                transport.flush()?;
            }
        }

        // QoS 0 立即完成
        if qos == 0 {
            token.mark_success(ServerResponse::None);
        }

        Ok(token)
    }

    /// 发布消息对象
    pub fn publish_message(&self, msg: MessagePtr) -> Result<DeliveryTokenPtr> {
        self.publish_binary(
            msg.topic().to_string(),
            msg.payload().to_vec(),
            msg.qos(),
            msg.is_retained(),
            Some(msg.properties().clone()),
        )
    }

    // ----- 订阅 -----

    /// 订阅单个话题
    pub fn subscribe(
        &self,
        topic_filter: String,
        qos: i32,
        opts: Option<SubscribeOptions>,
    ) -> Result<TokenPtr> {
        self.subscribe_many(&[topic_filter], &[qos as u8], opts)
    }

    /// 订阅多个话题
    pub fn subscribe_many(
        &self,
        topic_filters: &[String],
        qos_values: &[u8],
        opts: Option<SubscribeOptions>,
    ) -> Result<TokenPtr> {
        let token = Arc::new(Token::new_with_topics(
            TokenType::Subscribe,
            topic_filters.to_vec(),
        ));

        let sub_opts = opts.unwrap_or_default();

        let (packet_id, pkt_data) = {
            let mut inner = self.inner.lock().unwrap();

            if !inner.connected {
                return Err(Error::Disconnected);
            }

            let packet_id = inner.next_packet_id();

            let subscriptions: Vec<SubscriptionRequest> = topic_filters
                .iter()
                .zip(qos_values.iter())
                .map(|(tf, &q)| SubscriptionRequest {
                    topic_filter: tf.clone(),
                    qos: q.min(2),
                    no_local: sub_opts.no_local,
                    retain_as_published: sub_opts.retain_as_published,
                    retain_handling: sub_opts.retain_handling,
                })
                .collect();

            let subscribe_pkt = SubscribePacket {
                packet_id,
                properties: Properties::new(),
                subscriptions,
            };

            let data = subscribe_pkt.encode();

            inner.add_token(token.clone());

            (packet_id, data)
        };

        // 发送数据
        {
            let mut inner = self.inner.lock().unwrap();
            if let Some(ref mut transport) = inner.transport {
                transport.write_all(&pkt_data)?;
                transport.flush()?;
            }
        }

        Ok(token)
    }

    // ----- 取消订阅 -----

    /// 取消订阅单个话题
    pub fn unsubscribe_one(
        &self,
        topic_filter: String,
        properties: Option<Properties>,
    ) -> Result<TokenPtr> {
        self.unsubscribe_many(&[topic_filter], properties)
    }

    /// 取消订阅多个话题
    pub fn unsubscribe_many(
        &self,
        topic_filters: &[String],
        properties: Option<Properties>,
    ) -> Result<TokenPtr> {
        let token = Arc::new(Token::new_with_topics(
            TokenType::Unsubscribe,
            topic_filters.to_vec(),
        ));

        let (packet_id, pkt_data) = {
            let mut inner = self.inner.lock().unwrap();

            if !inner.connected {
                return Err(Error::Disconnected);
            }

            let packet_id = inner.next_packet_id();

            let unsubscribe_pkt = UnsubscribePacket {
                packet_id,
                properties: properties.unwrap_or_default(),
                topic_filters: topic_filters.to_vec(),
            };

            let data = unsubscribe_pkt.encode();

            inner.add_token(token.clone());

            (packet_id, data)
        };

        // 发送数据
        {
            let mut inner = self.inner.lock().unwrap();
            if let Some(ref mut transport) = inner.transport {
                transport.write_all(&pkt_data)?;
                transport.flush()?;
            }
        }

        Ok(token)
    }

    // ----- 消费 API (同步轮询) -----

    /// 开始消费消息
    pub fn start_consuming(&self) {
        // 设置消息处理器，将接收到的消息放入队列
        let _queue_sender = Arc::downgrade(&Arc::new(())); // placeholder for consumer API
        // 已在网络循环中处理
    }

    /// 停止消费消息
    pub fn stop_consuming(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.message_queue.clear();
    }

    /// 获取下一条消息（阻塞）
    pub fn consume_message(&self) -> Result<MessagePtr> {
        // 简化实现：忙等待
        loop {
            {
                let mut inner = self.inner.lock().unwrap();
                if let Some(msg) = inner.message_queue.pop_front() {
                    return Ok(msg);
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// 尝试获取下一条消息（非阻塞）
    pub fn try_consume_message(&self) -> Option<MessagePtr> {
        let mut inner = self.inner.lock().unwrap();
        inner.message_queue.pop_front()
    }

    // ----- 消息处理 (网络循环) -----

    /// 处理单个传入的 MQTT 包
    pub fn process_incoming(&self, buf: &[u8]) -> Result<()> {
        let mut cursor = Cursor::new(buf);
        let (pkt_type, flags, remaining_len) = packet::read_fixed_header(&mut cursor)?;

        match pkt_type {
            PacketType::ConnAck => {
                // CONNACK 已在 connect() 中处理
                Ok(())
            }
            PacketType::Publish => {
                let publish = PublishPacket::decode(&mut cursor, (pkt_type as u8) << 4 | flags)?;

                let msg = Message::new(
                    publish.topic.clone(),
                    publish.payload.clone(),
                    publish.qos as i32,
                    publish.retain,
                    publish.properties.clone(),
                )?;

                let msg_ptr = Arc::new(msg);

                // 发送 PUBACK (QoS 1)
                if publish.qos == 1 {
                    let ack = PubAckPacket::encode(
                        PacketType::PubAck,
                        publish.packet_id.unwrap_or(0),
                        ReasonCode::SUCCESS,
                        &Properties::new(),
                    );
                    let mut inner = self.inner.lock().unwrap();
                    if let Some(ref mut transport) = inner.transport {
                        transport.write_all(&ack)?;
                        transport.flush()?;
                    }
                }

                // 将消息放入消费队列
                {
                    let mut inner = self.inner.lock().unwrap();
                    inner.message_queue.push_back(msg_ptr.clone());
                }

                // 通知回调
                {
                    let inner = self.inner.lock().unwrap();
                    if let Some(ref cb) = inner.user_callback {
                        cb.message_arrived(msg_ptr.clone());
                    }
                }

                Ok(())
            }
            PacketType::PubAck | PacketType::PubRec | PacketType::PubComp => {
                let ack = PubAckPacket::decode(&mut cursor, pkt_type)?;
                let mut inner = self.inner.lock().unwrap();

                if let Some(token) = inner.pending_delivery.remove(&ack.packet_id) {
                    if pkt_type == PacketType::PubAck || pkt_type == PacketType::PubComp {
                        token.mark_success(ServerResponse::None);
                    }
                }

                // 如果是 PubRec，发送 PubRel
                if pkt_type == PacketType::PubRec {
                    let rel = PubAckPacket::encode(
                        PacketType::PubRel,
                        ack.packet_id,
                        ReasonCode::SUCCESS,
                        &Properties::new(),
                    );
                    if let Some(ref mut transport) = inner.transport {
                        transport.write_all(&rel)?;
                        transport.flush()?;
                    }
                }

                Ok(())
            }
            PacketType::SubAck => {
                let suback = SubAckPacket::decode(&mut cursor)?;
                let mut inner = self.inner.lock().unwrap();

                let response = ServerResponse::Subscribe(SubscribeResponse {
                    reason_codes: suback.reason_codes,
                });

                // 更新订阅列表
                if let Some(token) = inner.get_token_by_type(TokenType::Subscribe) {
                    for topic in &token.topics() {
                        // 添加到订阅记录（简化）
                        inner.subscriptions.push(SubscriptionRecord {
                            topic_filter: topic.clone(),
                            qos: 1,
                        });
                    }
                }

                // 标记令牌完成
                if let Some(token) = inner.remove_token_by_type(TokenType::Subscribe) {
                    token.mark_success(response);
                }

                Ok(())
            }
            PacketType::UnsubAck => {
                let unsuback = UnsubAckPacket::decode(&mut cursor)?;
                let mut inner = self.inner.lock().unwrap();

                if let Some(token) = inner.remove_token_by_type(TokenType::Unsubscribe) {
                    // 移除订阅记录
                    for topic in &token.topics() {
                        inner.subscriptions.retain(|s| s.topic_filter != *topic);
                    }

                    token.mark_success(ServerResponse::Unsubscribe(UnsubscribeResponse {
                        reason_codes: unsuback.reason_codes,
                    }));
                }

                Ok(())
            }
            PacketType::PingResp => {
                let mut inner = self.inner.lock().unwrap();
                inner.last_activity = Instant::now();
                Ok(())
            }
            _ => {
                Err(Error::Protocol(format!("Unexpected packet type: {:?}", pkt_type)))
            }
        }
    }

    /// 运行网络事件循环（单次迭代）
    /// 读取一个可用的包并处理它
    pub fn network_loop_once(&self) -> Result<bool> {
        let mut buf = [0u8; 4096];
        let n = {
            let mut inner = self.inner.lock().unwrap();
            match inner.transport.as_mut() {
                Some(transport) => {
                    transport.set_read_timeout(Some(Duration::from_millis(100)))?;
                    match transport.read(&mut buf) {
                        Ok(n) => n,
                        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            return Ok(false);
                        }
                        Err(e) => return Err(Error::Io(e)),
                    }
                }
                None => return Err(Error::Disconnected),
            }
        };

        if n > 0 {
            self.process_incoming(&buf[..n])?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// 发送 PINGREQ 保活
    pub fn send_ping(&self) -> Result<()> {
        let ping = packet::encode_pingreq();
        let mut inner = self.inner.lock().unwrap();
        if let Some(ref mut transport) = inner.transport {
            transport.write_all(&ping)?;
            transport.flush()?;
            Ok(())
        } else {
            Err(Error::Disconnected)
        }
    }

    // ----- 辅助方法 -----

    /// 获取客户端 ID
    pub fn client_id(&self) -> String {
        self.inner.lock().unwrap().client_id.clone()
    }

    /// 获取服务器 URI
    pub fn server_uri(&self) -> String {
        self.inner.lock().unwrap().server_uri.clone()
    }

    /// 是否已连接
    pub fn is_connected(&self) -> bool {
        self.inner.lock().unwrap().connected
    }

    /// 设置回调
    pub fn set_callback(&self, cb: CallbackPtr) {
        self.inner.lock().unwrap().user_callback = Some(cb);
    }

    /// 清除回调
    pub fn disable_callbacks(&self) {
        self.inner.lock().unwrap().user_callback = None;
    }

    /// 获取待处理的投递令牌
    pub fn pending_delivery_token(&self, msg_id: i32) -> Option<DeliveryTokenPtr> {
        self.inner.lock().unwrap().pending_delivery.get(&(msg_id as u16)).cloned()
    }

    /// 获取所有待处理的投递令牌
    pub fn pending_delivery_tokens(&self) -> Vec<DeliveryTokenPtr> {
        self.inner.lock().unwrap().pending_delivery.values().cloned().collect()
    }
}

// ==========================================================================
// AsyncClientBuilder
// ==========================================================================

/// 异步客户端构建器
pub struct AsyncClientBuilder {
    server_uri: Option<String>,
    client_id: Option<String>,
    create_options: CreateOptions,
}

impl AsyncClientBuilder {
    pub fn new() -> Self {
        AsyncClientBuilder {
            server_uri: None,
            client_id: None,
            create_options: CreateOptions::default(),
        }
    }

    pub fn server_uri(mut self, uri: impl Into<String>) -> Self {
        self.server_uri = Some(uri.into());
        self
    }

    pub fn client_id(mut self, id: impl Into<String>) -> Self {
        self.client_id = Some(id.into());
        self
    }

    pub fn create_options(mut self, opts: CreateOptions) -> Self {
        self.create_options = opts;
        self
    }

    pub fn finalize(self) -> Result<AsyncClient> {
        let mut opts = self.create_options;
        if let Some(uri) = self.server_uri {
            opts.server_uri = Some(uri);
        }
        if let Some(id) = self.client_id {
            opts.client_id = Some(id);
        }
        AsyncClient::new_with_options(&opts)
    }
}

// ==========================================================================
// Client — 同步 MQTT 客户端
// ==========================================================================

/// 同步 MQTT 客户端 — 阻塞直到操作完成
pub struct Client {
    /// 内部异步客户端
    cli: Arc<AsyncClient>,
    /// 操作超时
    timeout: Duration,
    /// 用户回调
    user_callback: Option<CallbackPtr>,
}

impl Client {
    /// 创建新的同步客户端
    pub fn new(server_uri: impl Into<String>, client_id: impl Into<String>) -> Result<Self> {
        let cli = Arc::new(AsyncClient::new(server_uri, client_id)?);
        Ok(Client {
            cli,
            timeout: Duration::from_secs(30),
            user_callback: None,
        })
    }

    /// 使用 CreateOptions 创建
    pub fn new_with_options(opts: &CreateOptions) -> Result<Self> {
        let cli = Arc::new(AsyncClient::new_with_options(opts)?);
        Ok(Client {
            cli,
            timeout: Duration::from_secs(30),
            user_callback: None,
        })
    }

    /// 设置操作超时
    pub fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    /// 获取操作超时
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// 设置回调
    pub fn set_callback(&mut self, cb: CallbackPtr) {
        self.cli.set_callback(cb.clone());
        self.user_callback = Some(cb);
    }

    // ----- 连接 -----

    /// 连接到 MQTT 服务器
    pub fn connect(&self) -> Result<ConnectResponse> {
        self.connect_with_options(ConnectOptions::default())
    }

    /// 使用指定选项连接
    pub fn connect_with_options(&self, opts: ConnectOptions) -> Result<ConnectResponse> {
        let token = self.cli.connect(opts)?;
        token.wait_for(self.timeout)?;
        token.connect_response()
    }

    /// 重连
    pub fn reconnect(&self) -> Result<ConnectResponse> {
        let token = self.cli.reconnect()?;
        token.wait_for(self.timeout)?;
        token.connect_response()
    }

    // ----- 断开连接 -----

    /// 断开连接
    pub fn disconnect(&self) -> Result<()> {
        self.disconnect_with_timeout(None)
    }

    /// 断开连接（带超时）
    pub fn disconnect_with_timeout(&self, timeout_ms: Option<i32>) -> Result<()> {
        let opts = if let Some(ms) = timeout_ms {
            DisconnectOptions { timeout: ms, ..Default::default() }
        } else {
            DisconnectOptions::default()
        };
        let token = self.cli.disconnect(Some(opts))?;
        token.wait_for(self.timeout)?;
        Ok(())
    }

    // ----- 发布 -----

    /// 发布消息
    pub fn publish(
        &self,
        topic: impl Into<String>,
        payload: Vec<u8>,
        qos: i32,
        retained: bool,
    ) -> Result<()> {
        let token = self.cli.publish_binary(topic.into(), payload, qos, retained, None)?;
        if qos > 0 {
            token.wait_for(self.timeout)?;
        }
        Ok(())
    }

    /// 发布消息（字符串负载）
    pub fn publish_str(
        &self,
        topic: impl Into<String>,
        payload: impl Into<String>,
        qos: i32,
        retained: bool,
    ) -> Result<()> {
        self.publish(topic, payload.into().into_bytes(), qos, retained)
    }

    /// 发布消息对象
    pub fn publish_message(&self, msg: MessagePtr) -> Result<()> {
        let qos = msg.qos();
        let token = self.cli.publish_message(msg)?;
        if qos > 0 {
            token.wait_for(self.timeout)?;
        }
        Ok(())
    }

    // ----- 订阅 -----

    /// 订阅话题
    pub fn subscribe(&self, topic_filter: impl Into<String>, qos: i32) -> Result<SubscribeResponse> {
        let token = self.cli.subscribe(topic_filter.into(), qos, None)?;
        token.wait_for(self.timeout)?;
        token.subscribe_response()
    }

    /// 订阅多个话题
    pub fn subscribe_many(&self, topic_filters: &[String], qos: &[i32]) -> Result<SubscribeResponse> {
        let qos_u8: Vec<u8> = qos.iter().map(|&q| q as u8).collect();
        let token = self.cli.subscribe_many(topic_filters, &qos_u8, None)?;
        token.wait_for(self.timeout)?;
        token.subscribe_response()
    }

    // ----- 取消订阅 -----

    /// 取消订阅
    pub fn unsubscribe(&self, topic_filter: impl Into<String>) -> Result<UnsubscribeResponse> {
        let token = self.cli.unsubscribe_one(topic_filter.into(), None)?;
        token.wait_for(self.timeout)?;
        token.unsubscribe_response()
    }

    /// 取消订阅多个话题
    pub fn unsubscribe_many(&self, topic_filters: &[String]) -> Result<UnsubscribeResponse> {
        let token = self.cli.unsubscribe_many(topic_filters, None)?;
        token.wait_for(self.timeout)?;
        token.unsubscribe_response()
    }

    // ----- 消费 -----

    /// 开始消费消息
    pub fn start_consuming(&self) {
        self.cli.start_consuming();
    }

    /// 停止消费消息
    pub fn stop_consuming(&self) {
        self.cli.stop_consuming();
    }

    /// 获取下一条消息（阻塞）
    pub fn consume_message(&self) -> Result<MessagePtr> {
        self.cli.consume_message()
    }

    /// 尝试获取下一条消息（非阻塞）
    pub fn try_consume_message(&self) -> Option<MessagePtr> {
        self.cli.try_consume_message()
    }

    // ----- 辅助 -----

    /// 获取客户端 ID
    pub fn client_id(&self) -> String {
        self.cli.client_id()
    }

    /// 获取服务器 URI
    pub fn server_uri(&self) -> String {
        self.cli.server_uri()
    }

    /// 是否已连接
    pub fn is_connected(&self) -> bool {
        self.cli.is_connected()
    }
}

// ==========================================================================
// ClientBuilder
// ==========================================================================

/// 同步客户端构建器
pub struct ClientBuilder {
    server_uri: Option<String>,
    client_id: Option<String>,
    create_options: CreateOptions,
    timeout: Duration,
}

impl ClientBuilder {
    pub fn new() -> Self {
        ClientBuilder {
            server_uri: None,
            client_id: None,
            create_options: CreateOptions::default(),
            timeout: Duration::from_secs(30),
        }
    }

    pub fn server_uri(mut self, uri: impl Into<String>) -> Self {
        self.server_uri = Some(uri.into());
        self
    }

    pub fn client_id(mut self, id: impl Into<String>) -> Self {
        self.client_id = Some(id.into());
        self
    }

    pub fn create_options(mut self, opts: CreateOptions) -> Self {
        self.create_options = opts;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn finalize(self) -> Result<Client> {
        let mut opts = self.create_options;
        if let Some(uri) = self.server_uri {
            opts.server_uri = Some(uri);
        }
        if let Some(id) = self.client_id {
            opts.client_id = Some(id);
        }
        let mut client = Client::new_with_options(&opts)?;
        client.set_timeout(self.timeout);
        Ok(client)
    }
}

// ==========================================================================
// 事件类型 (对应 C++ 的 event)
// ==========================================================================

/// MQTT 事件类型
#[derive(Debug, Clone)]
pub enum EventType {
    Connected,
    ConnectionLost,
    Disconnected,
    MessageArrived,
    DeliveryComplete,
}

/// MQTT 事件
#[derive(Debug, Clone)]
pub struct Event {
    pub event_type: EventType,
    pub message: Option<MessagePtr>,
    pub cause: Option<String>,
}

impl Event {
    pub fn new_connected(cause: &str) -> Self {
        Event {
            event_type: EventType::Connected,
            message: None,
            cause: Some(cause.to_string()),
        }
    }

    pub fn new_message(msg: MessagePtr) -> Self {
        Event {
            event_type: EventType::MessageArrived,
            message: Some(msg),
            cause: None,
        }
    }
}
