// packet.rs - MQTT 协议包编解码
// 纯 Rust 实现的 MQTT v3.1.1 和 v5.0 协议包层

use std::io::{Cursor, Read};
use bytes::{BufMut, BytesMut};

use crate::error::{Error, Result};
use crate::properties::Properties;
use crate::reason_code::ReasonCode;

/// MQTT 控制包类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketType {
    Connect = 1,
    ConnAck = 2,
    Publish = 3,
    PubAck = 4,
    PubRec = 5,
    PubRel = 6,
    PubComp = 7,
    Subscribe = 8,
    SubAck = 9,
    Unsubscribe = 10,
    UnsubAck = 11,
    PingReq = 12,
    PingResp = 13,
    Disconnect = 14,
    Auth = 15,
}

impl PacketType {
    pub fn from_u8(val: u8) -> Option<Self> {
        match val >> 4 {
            1 => Some(PacketType::Connect),
            2 => Some(PacketType::ConnAck),
            3 => Some(PacketType::Publish),
            4 => Some(PacketType::PubAck),
            5 => Some(PacketType::PubRec),
            6 => Some(PacketType::PubRel),
            7 => Some(PacketType::PubComp),
            8 => Some(PacketType::Subscribe),
            9 => Some(PacketType::SubAck),
            10 => Some(PacketType::Unsubscribe),
            11 => Some(PacketType::UnsubAck),
            12 => Some(PacketType::PingReq),
            13 => Some(PacketType::PingResp),
            14 => Some(PacketType::Disconnect),
            15 => Some(PacketType::Auth),
            _ => None,
        }
    }
}

/// MQTT 连接标志
#[derive(Debug, Clone, Copy, Default)]
pub struct ConnectFlags {
    pub clean_start: bool,
    pub will_flag: bool,
    pub will_qos: u8,
    pub will_retain: bool,
    pub password_flag: bool,
    pub username_flag: bool,
}

impl ConnectFlags {
    pub fn to_byte(&self) -> u8 {
        let mut b: u8 = 0;
        if self.clean_start { b |= 0x02; }
        if self.will_flag { b |= 0x04; }
        b |= (self.will_qos & 0x03) << 3;
        if self.will_retain { b |= 0x20; }
        if self.password_flag { b |= 0x40; }
        if self.username_flag { b |= 0x80; }
        b
    }

    pub fn from_byte(b: u8) -> Self {
        ConnectFlags {
            clean_start: (b & 0x02) != 0,
            will_flag: (b & 0x04) != 0,
            will_qos: (b >> 3) & 0x03,
            will_retain: (b & 0x20) != 0,
            password_flag: (b & 0x40) != 0,
            username_flag: (b & 0x80) != 0,
        }
    }
}

/// MQTT CONNECT 包
#[derive(Debug, Clone)]
pub struct ConnectPacket {
    pub protocol_name: String,
    pub protocol_level: u8,
    pub connect_flags: ConnectFlags,
    pub keep_alive: u16,
    pub properties: Properties,
    pub client_id: String,
    pub will_topic: Option<String>,
    pub will_payload: Option<Vec<u8>>,
    pub username: Option<String>,
    pub password: Option<Vec<u8>>,
}

/// MQTT CONNACK 包
#[derive(Debug, Clone)]
pub struct ConnAckPacket {
    pub session_present: bool,
    pub reason_code: ReasonCode,
    pub properties: Properties,
}

/// MQTT PUBLISH 包
#[derive(Debug, Clone)]
pub struct PublishPacket {
    pub dup: bool,
    pub qos: u8,
    pub retain: bool,
    pub topic: String,
    pub packet_id: Option<u16>,
    pub properties: Properties,
    pub payload: Vec<u8>,
}

/// MQTT SUBSCRIBE 包
#[derive(Debug, Clone)]
pub struct SubscribePacket {
    pub packet_id: u16,
    pub properties: Properties,
    pub subscriptions: Vec<SubscriptionRequest>,
}

/// 订阅请求
#[derive(Debug, Clone)]
pub struct SubscriptionRequest {
    pub topic_filter: String,
    pub qos: u8,
    pub no_local: bool,
    pub retain_as_published: bool,
    pub retain_handling: u8,
}

/// MQTT SUBACK 包
#[derive(Debug, Clone)]
pub struct SubAckPacket {
    pub packet_id: u16,
    pub properties: Properties,
    pub reason_codes: Vec<ReasonCode>,
}

/// MQTT UNSUBSCRIBE 包
#[derive(Debug, Clone)]
pub struct UnsubscribePacket {
    pub packet_id: u16,
    pub properties: Properties,
    pub topic_filters: Vec<String>,
}

/// MQTT UNSUBACK 包
#[derive(Debug, Clone)]
pub struct UnsubAckPacket {
    pub packet_id: u16,
    pub properties: Properties,
    pub reason_codes: Vec<ReasonCode>,
}

/// MQTT DISCONNECT 包
#[derive(Debug, Clone)]
pub struct DisconnectPacket {
    pub reason_code: ReasonCode,
    pub properties: Properties,
}

/// MQTT PUBACK/PUBREC/PUBREL/PUBCOMP 包 (通用确认包)
#[derive(Debug, Clone)]
pub struct PubAckPacket {
    pub packet_id: u16,
    pub reason_code: ReasonCode,
    pub properties: Properties,
}

/// 编码 MQTT 剩余长度 (variable byte integer)
pub fn encode_remaining_length(len: usize) -> Vec<u8> {
    let mut encoded = Vec::new();
    let mut x = len;
    loop {
        let mut byte = (x % 128) as u8;
        x /= 128;
        if x > 0 {
            byte |= 0x80;
        }
        encoded.push(byte);
        if x == 0 {
            break;
        }
    }
    encoded
}

/// 解码 MQTT 剩余长度
pub fn decode_remaining_length(buf: &mut Cursor<&[u8]>) -> Result<usize> {
    let mut multiplier = 1;
    let mut value: usize = 0;
    loop {
        let byte = read_u8(buf)?;
        value += (byte as usize & 127) * multiplier;
        if multiplier > 128 * 128 * 128 {
            return Err(Error::Protocol("Malformed remaining length".into()));
        }
        multiplier *= 128;
        if (byte & 0x80) == 0 {
            break;
        }
    }
    Ok(value)
}

// ----- 辅助读写函数 -----

fn read_u8(buf: &mut Cursor<&[u8]>) -> Result<u8> {
    let mut b = [0u8; 1];
    buf.read_exact(&mut b)?;
    Ok(b[0])
}

fn read_u16(buf: &mut Cursor<&[u8]>) -> Result<u16> {
    let mut b = [0u8; 2];
    buf.read_exact(&mut b)?;
    Ok(u16::from_be_bytes(b))
}

fn read_utf8_string(buf: &mut Cursor<&[u8]>) -> Result<String> {
    let len = read_u16(buf)? as usize;
    let mut data = vec![0u8; len];
    buf.read_exact(&mut data)?;
    String::from_utf8(data).map_err(|e| Error::Protocol(format!("Invalid UTF-8: {}", e)))
}

fn read_binary(buf: &mut Cursor<&[u8]>) -> Result<Vec<u8>> {
    let len = read_u16(buf)? as usize;
    let mut data = vec![0u8; len];
    buf.read_exact(&mut data)?;
    Ok(data)
}

fn write_u8(buf: &mut BytesMut, val: u8) {
    buf.put_u8(val);
}

fn write_u16(buf: &mut BytesMut, val: u16) {
    buf.put_u16(val);
}

fn write_utf8_string(buf: &mut BytesMut, s: &str) {
    let bytes = s.as_bytes();
    write_u16(buf, bytes.len() as u16);
    buf.put_slice(bytes);
}

fn write_binary(buf: &mut BytesMut, data: &[u8]) {
    write_u16(buf, data.len() as u16);
    buf.put_slice(data);
}

fn write_fixed_header(buf: &mut BytesMut, pkt_type: PacketType, flags: u8, remaining_len: usize) {
    let byte1 = ((pkt_type as u8) << 4) | (flags & 0x0F);
    write_u8(buf, byte1);
    let rl = encode_remaining_length(remaining_len);
    buf.put_slice(&rl);
}

// ----- Connect 包编码 -----

impl ConnectPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut payload = BytesMut::new();

        // Variable header
        write_utf8_string(&mut payload, &self.protocol_name);
        write_u8(&mut payload, self.protocol_level);
        write_u8(&mut payload, self.connect_flags.to_byte());
        write_u16(&mut payload, self.keep_alive);

        // Properties (MQTT v5 only)
        if self.protocol_level >= 5 {
            self.properties.encode(&mut payload);
        }

        // Payload
        write_utf8_string(&mut payload, &self.client_id);

        if self.connect_flags.will_flag {
            // Will properties (MQTT v5)
            if self.protocol_level >= 5 {
                // No separate will properties for now — encoded in main properties
            }
            write_utf8_string(&mut payload, self.will_topic.as_deref().unwrap_or(""));
            write_binary(&mut payload, self.will_payload.as_deref().unwrap_or(&[]));
        }

        if self.connect_flags.username_flag {
            write_utf8_string(&mut payload, self.username.as_deref().unwrap_or(""));
        }

        if self.connect_flags.password_flag {
            write_binary(&mut payload, self.password.as_deref().unwrap_or(&[]));
        }

        let mut packet = BytesMut::new();
        write_fixed_header(&mut packet, PacketType::Connect, 0, payload.len());
        packet.put(payload);

        packet.to_vec()
    }
}

// ----- ConnAck 包解码 -----

impl ConnAckPacket {
    pub fn decode(buf: &mut Cursor<&[u8]>) -> Result<Self> {
        let _type_and_flags = read_u8(buf)?;
        let _remaining_len = decode_remaining_length(buf)?;

        let session_present = read_u8(buf)? != 0;
        let reason_code = ReasonCode::from_u8(read_u8(buf)?);

        // Properties (MQTT v5)
        let properties = Properties::decode(buf)?;

        Ok(ConnAckPacket {
            session_present,
            reason_code,
            properties,
        })
    }
}

// ----- Publish 包编码 -----

impl PublishPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut payload = BytesMut::new();

        write_utf8_string(&mut payload, &self.topic);

        if self.qos > 0 {
            if let Some(pid) = self.packet_id {
                write_u16(&mut payload, pid);
            }
        }

        // Properties (MQTT v5)
        self.properties.encode(&mut payload);

        payload.put_slice(&self.payload);

        let flags = ((self.dup as u8) << 3)
            | ((self.qos & 0x03) << 1)
            | (self.retain as u8);

        let mut packet = BytesMut::new();
        write_fixed_header(&mut packet, PacketType::Publish, flags, payload.len());
        packet.put(payload);

        packet.to_vec()
    }

    pub fn decode(buf: &mut Cursor<&[u8]>, header_byte: u8) -> Result<Self> {
        let flags = header_byte & 0x0F;
        let dup = (flags & 0x08) != 0;
        let qos = (flags >> 1) & 0x03;
        let retain = (flags & 0x01) != 0;

        let _remaining_len = decode_remaining_length(buf)?;

        let topic = read_utf8_string(buf)?;

        let packet_id = if qos > 0 {
            Some(read_u16(buf)?)
        } else {
            None
        };

        let properties = Properties::decode(buf)?;

        let remaining = buf.get_ref().len() - buf.position() as usize;
        let mut payload = vec![0u8; remaining];
        buf.read_exact(&mut payload)?;

        Ok(PublishPacket {
            dup,
            qos,
            retain,
            topic,
            packet_id,
            properties,
            payload,
        })
    }
}

// ----- Subscribe 包编码 -----

impl SubscribePacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut payload = BytesMut::new();

        write_u16(&mut payload, self.packet_id);

        // Properties (MQTT v5)
        self.properties.encode(&mut payload);

        for sub in &self.subscriptions {
            write_utf8_string(&mut payload, &sub.topic_filter);
            let mut options: u8 = sub.qos & 0x03;
            if sub.no_local { options |= 0x04; }
            if sub.retain_as_published { options |= 0x08; }
            options |= (sub.retain_handling & 0x03) << 4;
            write_u8(&mut payload, options);
        }

        let mut packet = BytesMut::new();
        write_fixed_header(&mut packet, PacketType::Subscribe, 2, payload.len());
        packet.put(payload);

        packet.to_vec()
    }
}

// ----- SubAck 包解码 -----

impl SubAckPacket {
    pub fn decode(buf: &mut Cursor<&[u8]>) -> Result<Self> {
        let _type_and_flags = read_u8(buf)?;
        let _remaining_len = decode_remaining_length(buf)?;

        let packet_id = read_u16(buf)?;
        let properties = Properties::decode(buf)?;

        let remaining = buf.get_ref().len() - buf.position() as usize;
        let mut reason_codes = Vec::with_capacity(remaining);

        for _ in 0..remaining {
            reason_codes.push(ReasonCode::from_u8(read_u8(buf)?));
        }

        Ok(SubAckPacket {
            packet_id,
            properties,
            reason_codes,
        })
    }
}

// ----- Unsubscribe 包编码 -----

impl UnsubscribePacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut payload = BytesMut::new();

        write_u16(&mut payload, self.packet_id);

        // Properties (MQTT v5)
        self.properties.encode(&mut payload);

        for topic in &self.topic_filters {
            write_utf8_string(&mut payload, topic);
        }

        let mut packet = BytesMut::new();
        write_fixed_header(&mut packet, PacketType::Unsubscribe, 2, payload.len());
        packet.put(payload);

        packet.to_vec()
    }
}

// ----- UnsubAck 包解码 -----

impl UnsubAckPacket {
    pub fn decode(buf: &mut Cursor<&[u8]>) -> Result<Self> {
        let _type_and_flags = read_u8(buf)?;
        let _remaining_len = decode_remaining_length(buf)?;

        let packet_id = read_u16(buf)?;
        let properties = Properties::decode(buf)?;

        let remaining = buf.get_ref().len() - buf.position() as usize;
        let mut reason_codes = Vec::with_capacity(remaining);

        for _ in 0..remaining {
            reason_codes.push(ReasonCode::from_u8(read_u8(buf)?));
        }

        Ok(UnsubAckPacket {
            packet_id,
            properties,
            reason_codes,
        })
    }
}

// ----- Disconnect 包编码 -----

impl DisconnectPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut payload = BytesMut::new();

        write_u8(&mut payload, self.reason_code as u8);
        self.properties.encode(&mut payload);

        let mut packet = BytesMut::new();
        write_fixed_header(&mut packet, PacketType::Disconnect, 0, payload.len());
        packet.put(payload);

        packet.to_vec()
    }

    pub fn decode(buf: &mut Cursor<&[u8]>) -> Result<Self> {
        let _type_and_flags = read_u8(buf)?;
        let remaining_len = decode_remaining_length(buf)?;

        let reason_code = if remaining_len > 0 {
            ReasonCode::from_u8(read_u8(buf)?)
        } else {
            ReasonCode::SUCCESS
        };

        let properties = Properties::decode(buf)?;

        Ok(DisconnectPacket {
            reason_code,
            properties,
        })
    }
}

// ----- 简单确认包的编解码 -----

impl PubAckPacket {
    pub fn encode(pkt_type: PacketType, packet_id: u16, reason_code: ReasonCode, properties: &Properties) -> Vec<u8> {
        let mut payload = BytesMut::new();

        write_u16(&mut payload, packet_id);

        if reason_code != ReasonCode::SUCCESS || !properties.is_empty() {
            write_u8(&mut payload, reason_code as u8);
            properties.encode(&mut payload);
        }

        let mut packet = BytesMut::new();
        write_fixed_header(&mut packet, pkt_type, 0, payload.len());
        packet.put(payload);

        packet.to_vec()
    }

    pub fn decode(buf: &mut Cursor<&[u8]>, pkt_type: PacketType) -> Result<Self> {
        let _type_and_flags = read_u8(buf)?;
        let remaining_len = decode_remaining_length(buf)?;

        let packet_id = read_u16(buf)?;

        let reason_code = if remaining_len > 2 {
            ReasonCode::from_u8(read_u8(buf)?)
        } else {
            ReasonCode::SUCCESS
        };

        let properties = Properties::decode(buf)?;

        Ok(PubAckPacket {
            packet_id,
            reason_code,
            properties,
        })
    }
}

// ----- Ping 包 -----

pub fn encode_pingreq() -> Vec<u8> {
    let mut packet = BytesMut::new();
    write_fixed_header(&mut packet, PacketType::PingReq, 0, 0);
    packet.to_vec()
}

pub fn decode_pingresp(buf: &mut Cursor<&[u8]>) -> Result<()> {
    let byte = read_u8(buf)?;
    if byte != 0xD0 {
        return Err(Error::Protocol("Expected PINGRESP".into()));
    }
    let _remaining = read_u8(buf)?;
    Ok(())
}

// ----- 通用包读取 -----

/// 读取整个 MQTT 包的固定头（返回包类型、标志位和剩余长度）
pub fn read_fixed_header(buf: &mut Cursor<&[u8]>) -> Result<(PacketType, u8, usize)> {
    let byte1 = read_u8(buf)?;
    let pkt_type = PacketType::from_u8(byte1)
        .ok_or_else(|| Error::Protocol(format!("Unknown packet type: 0x{:02X}", byte1 >> 4)))?;
    let flags = byte1 & 0x0F;
    let remaining_len = decode_remaining_length(buf)?;
    Ok((pkt_type, flags, remaining_len))
}
