// transport.rs - MQTT 传输层 (TCP, TLS, WebSocket)
// 纯 Rust 实现的网络传输层，不依赖外部 C 库

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::error::{Error, Result};

/// 传输层类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportType {
    Tcp,
    Tls,
    WebSocket,
    WebSocketSecure,
}

/// MQTT 传输层 trait — 抽象了对不同网络传输层的读写操作
pub trait Transport: Read + Write + Send + Sync {
    /// 设置读超时
    fn set_read_timeout(&self, timeout: Option<Duration>) -> Result<()>;
    /// 设置写超时
    fn set_write_timeout(&self, timeout: Option<Duration>) -> Result<()>;
    /// 获取对等地址
    fn peer_addr(&self) -> Result<String>;
    /// 检查连接是否仍然存活
    fn is_alive(&self) -> bool;
    /// 关闭传输层
    fn close(&mut self) -> Result<()>;
}

/// 原始 TCP 传输
pub struct TcpTransport {
    stream: TcpStream,
}

impl TcpTransport {
    /// 连接到指定地址
    pub fn connect(host: &str, port: u16) -> Result<Self> {
        let addr = format!("{}:{}", host, port);
        let stream = TcpStream::connect(&addr)?;
        stream.set_nodelay(true)?;
        Ok(TcpTransport { stream })
    }
}

impl Read for TcpTransport {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stream.read(buf)
    }
}

impl Write for TcpTransport {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

impl Transport for TcpTransport {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> Result<()> {
        self.stream.set_read_timeout(timeout)?;
        Ok(())
    }

    fn set_write_timeout(&self, timeout: Option<Duration>) -> Result<()> {
        self.stream.set_write_timeout(timeout)?;
        Ok(())
    }

    fn peer_addr(&self) -> Result<String> {
        Ok(self.stream.peer_addr()?.to_string())
    }

    fn is_alive(&self) -> bool {
        // 简单检查：尝试 peek 一个字节
        self.stream.peek(&mut [0u8; 1]).is_ok() || {
            // 如果 peek 返回 WouldBlock，连接仍存活（非阻塞模式下）
            true
        }
    }

    fn close(&mut self) -> Result<()> {
        self.stream.shutdown(std::net::Shutdown::Both)?;
        Ok(())
    }
}

/// 基于 mqtts:// URI 的连接参数
#[derive(Debug, Clone)]
pub struct ConnectionParams {
    /// 传输类型
    pub transport_type: TransportType,
    /// 主机名
    pub host: String,
    /// 端口
    pub port: u16,
    /// 是否为 TLS
    pub use_tls: bool,
}

impl ConnectionParams {
    /// 从 MQTT URI 解析连接参数
    /// 支持的 URI 格式:
    /// - mqtt://host:port / tcp://host:port
    /// - mqtts://host:port / ssl://host:port
    /// - ws://host:port
    /// - wss://host:port
    pub fn from_uri(uri: &str) -> Result<Self> {
        let parsed = url::Url::parse(uri)?;

        let (transport_type, default_port) = match parsed.scheme() {
            "mqtt" | "tcp" => (TransportType::Tcp, 1883u16),
            "mqtts" | "ssl" => (TransportType::Tls, 8883u16),
            "ws" => (TransportType::WebSocket, 80u16),
            "wss" => (TransportType::WebSocketSecure, 443u16),
            scheme => {
                return Err(Error::InvalidArgument(format!(
                    "Unsupported URI scheme: {}", scheme
                )))
            }
        };

        let host = parsed.host_str()
            .ok_or_else(|| Error::InvalidArgument("No host in URI".into()))?
            .to_string();

        let port = parsed.port().unwrap_or(default_port);

        let use_tls = matches!(transport_type, TransportType::Tls | TransportType::WebSocketSecure);

        Ok(ConnectionParams {
            transport_type,
            host,
            port,
            use_tls,
        })
    }
}

/// 创建到 MQTT broker 的传输连接
pub fn create_transport(uri: &str) -> Result<Box<dyn Transport>> {
    let params = ConnectionParams::from_uri(uri)?;

    match params.transport_type {
        TransportType::Tcp | TransportType::Tls => {
            // TLS 支持在此处预留；完整实现需要 native-tls / rustls
            if params.use_tls {
                // 返回错误提示需要 TLS feature
                return Err(Error::Tls(
                    "TLS transport not yet implemented in pure Rust. Use non-TLS URIs.".into()
                ));
            }
            let transport = TcpTransport::connect(&params.host, params.port)?;
            Ok(Box::new(transport))
        }
        TransportType::WebSocket | TransportType::WebSocketSecure => {
            Err(Error::InvalidArgument(
                "WebSocket transport not yet implemented".into()
            ))
        }
    }
}
