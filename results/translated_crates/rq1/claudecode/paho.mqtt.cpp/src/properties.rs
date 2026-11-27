// properties.rs - MQTT v5 属性
// 对应 C++ 文件: include/mqtt/properties.h, src/properties.cpp

use std::io::{Cursor, Read};
use bytes::{BufMut, BytesMut};

use crate::error::{Error, Result};

/// MQTT v5 属性标识符
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PropertyCode {
    PayloadFormatIndicator = 1,
    MessageExpiryInterval = 2,
    ContentType = 3,
    ResponseTopic = 8,
    CorrelationData = 9,
    SubscriptionIdentifier = 11,
    SessionExpiryInterval = 17,
    AssignedClientIdentifier = 18,
    ServerKeepAlive = 19,
    AuthenticationMethod = 21,
    AuthenticationData = 22,
    RequestProblemInformation = 23,
    WillDelayInterval = 24,
    RequestResponseInformation = 25,
    ResponseInformation = 26,
    ServerReference = 28,
    ReasonString = 31,
    ReceiveMaximum = 33,
    TopicAliasMaximum = 34,
    TopicAlias = 35,
    MaximumQos = 36,
    RetainAvailable = 37,
    UserProperty = 38,
    MaximumPacketSize = 39,
    WildcardSubscriptionAvailable = 40,
    SubscriptionIdentifiersAvailable = 41,
    SharedSubscriptionAvailable = 42,
}

impl PropertyCode {
    pub fn from_u8(val: u8) -> Option<Self> {
        match val {
            1 => Some(PropertyCode::PayloadFormatIndicator),
            2 => Some(PropertyCode::MessageExpiryInterval),
            3 => Some(PropertyCode::ContentType),
            8 => Some(PropertyCode::ResponseTopic),
            9 => Some(PropertyCode::CorrelationData),
            11 => Some(PropertyCode::SubscriptionIdentifier),
            17 => Some(PropertyCode::SessionExpiryInterval),
            18 => Some(PropertyCode::AssignedClientIdentifier),
            19 => Some(PropertyCode::ServerKeepAlive),
            21 => Some(PropertyCode::AuthenticationMethod),
            22 => Some(PropertyCode::AuthenticationData),
            23 => Some(PropertyCode::RequestProblemInformation),
            24 => Some(PropertyCode::WillDelayInterval),
            25 => Some(PropertyCode::RequestResponseInformation),
            26 => Some(PropertyCode::ResponseInformation),
            28 => Some(PropertyCode::ServerReference),
            31 => Some(PropertyCode::ReasonString),
            33 => Some(PropertyCode::ReceiveMaximum),
            34 => Some(PropertyCode::TopicAliasMaximum),
            35 => Some(PropertyCode::TopicAlias),
            36 => Some(PropertyCode::MaximumQos),
            37 => Some(PropertyCode::RetainAvailable),
            38 => Some(PropertyCode::UserProperty),
            39 => Some(PropertyCode::MaximumPacketSize),
            40 => Some(PropertyCode::WildcardSubscriptionAvailable),
            41 => Some(PropertyCode::SubscriptionIdentifiersAvailable),
            42 => Some(PropertyCode::SharedSubscriptionAvailable),
            _ => None,
        }
    }
}

/// MQTT v5 单个属性值
#[derive(Debug, Clone)]
pub enum PropertyValue {
    /// 单字节整数 (0-255)
    Byte(u8),
    /// 双字节整数
    TwoByteInteger(u16),
    /// 四字节整数
    FourByteInteger(u32),
    /// 变长字节整数
    VariableByteInteger(u32),
    /// UTF-8 字符串
    Utf8String(String),
    /// 二进制数据
    Binary(Vec<u8>),
    /// 字符串对 (User Property)
    StringPair(String, String),
}

/// 单个 MQTT v5 属性
#[derive(Debug, Clone)]
pub struct Property {
    /// 属性代码
    pub code: PropertyCode,
    /// 属性值
    pub value: PropertyValue,
}

impl Property {
    /// 创建数值属性
    pub fn new_byte(code: PropertyCode, val: u8) -> Self {
        Property { code, value: PropertyValue::Byte(val) }
    }

    /// 创建双字节整数属性
    pub fn new_two_byte_integer(code: PropertyCode, val: u16) -> Self {
        Property { code, value: PropertyValue::TwoByteInteger(val) }
    }

    /// 创建四字节整数属性
    pub fn new_four_byte_integer(code: PropertyCode, val: u32) -> Self {
        Property { code, value: PropertyValue::FourByteInteger(val) }
    }

    /// 创建变长字节整数属性
    pub fn new_var_byte_integer(code: PropertyCode, val: u32) -> Self {
        Property { code, value: PropertyValue::VariableByteInteger(val) }
    }

    /// 创建字符串属性
    pub fn new_string(code: PropertyCode, val: String) -> Self {
        Property { code, value: PropertyValue::Utf8String(val) }
    }

    /// 创建二进制属性
    pub fn new_binary(code: PropertyCode, val: Vec<u8>) -> Self {
        Property { code, value: PropertyValue::Binary(val) }
    }

    /// 创建用户属性 (字符串对)
    pub fn new_user_property(name: String, val: String) -> Self {
        Property {
            code: PropertyCode::UserProperty,
            value: PropertyValue::StringPair(name, val),
        }
    }

    /// 编码单个属性到缓冲区
    fn encode(&self, buf: &mut BytesMut) {
        use PropertyValue::*;

        buf.put_u8(self.code as u8);

        match &self.value {
            Byte(v) => buf.put_u8(*v),
            TwoByteInteger(v) => buf.put_u16(*v),
            FourByteInteger(v) => buf.put_u32(*v),
            VariableByteInteger(v) => {
                // Variable byte integer encoding
                let mut x = *v;
                loop {
                    let mut byte = (x % 128) as u8;
                    x /= 128;
                    if x > 0 {
                        byte |= 0x80;
                    }
                    buf.put_u8(byte);
                    if x == 0 {
                        break;
                    }
                }
            }
            Utf8String(s) => {
                let bytes = s.as_bytes();
                buf.put_u16(bytes.len() as u16);
                buf.put_slice(bytes);
            }
            Binary(data) => {
                buf.put_u16(data.len() as u16);
                buf.put_slice(data);
            }
            StringPair(name, val) => {
                let n = name.as_bytes();
                buf.put_u16(n.len() as u16);
                buf.put_slice(n);
                let v = val.as_bytes();
                buf.put_u16(v.len() as u16);
                buf.put_slice(v);
            }
        }
    }
}

// ----- 辅助函数 -----

fn read_u8_cursor(buf: &mut Cursor<&[u8]>) -> Result<u8> {
    let mut b = [0u8; 1];
    buf.read_exact(&mut b)?;
    Ok(b[0])
}

fn read_u16_cursor(buf: &mut Cursor<&[u8]>) -> Result<u16> {
    let mut b = [0u8; 2];
    buf.read_exact(&mut b)?;
    Ok(u16::from_be_bytes(b))
}

fn read_u32_cursor(buf: &mut Cursor<&[u8]>) -> Result<u32> {
    let mut b = [0u8; 4];
    buf.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}

fn read_var_byte_integer(buf: &mut Cursor<&[u8]>) -> Result<u32> {
    let mut multiplier: u32 = 1;
    let mut value: u32 = 0;
    loop {
        let byte = read_u8_cursor(buf)?;
        value += (byte as u32 & 127) * multiplier;
        if multiplier > 128 * 128 * 128 {
            return Err(Error::Protocol("Malformed variable byte integer".into()));
        }
        multiplier *= 128;
        if (byte & 0x80) == 0 {
            break;
        }
    }
    Ok(value)
}

fn read_utf8_cursor(buf: &mut Cursor<&[u8]>) -> Result<String> {
    let len = read_u16_cursor(buf)? as usize;
    let mut data = vec![0u8; len];
    buf.read_exact(&mut data)?;
    String::from_utf8(data).map_err(|e| Error::Protocol(format!("Invalid UTF-8 in property: {}", e)))
}

fn read_binary_cursor(buf: &mut Cursor<&[u8]>) -> Result<Vec<u8>> {
    let len = read_u16_cursor(buf)? as usize;
    let mut data = vec![0u8; len];
    buf.read_exact(&mut data)?;
    Ok(data)
}

/// MQTT v5 属性列表
#[derive(Debug, Clone, Default)]
pub struct Properties {
    /// 属性列表
    props: Vec<Property>,
}

impl Properties {
    /// 创建空属性列表
    pub fn new() -> Self {
        Properties { props: Vec::new() }
    }

    /// 判断是否为空
    pub fn is_empty(&self) -> bool {
        self.props.is_empty()
    }

    /// 获取属性数量
    pub fn len(&self) -> usize {
        self.props.len()
    }

    /// 添加属性
    pub fn add(&mut self, prop: Property) {
        self.props.push(prop);
    }

    /// 清空
    pub fn clear(&mut self) {
        self.props.clear();
    }

    /// 检查是否包含某个类型的属性
    pub fn contains(&self, code: PropertyCode) -> bool {
        self.props.iter().any(|p| p.code == code)
    }

    /// 获取某个类型的属性数量
    pub fn count(&self, code: PropertyCode) -> usize {
        self.props.iter().filter(|p| p.code == code).count()
    }

    /// 获取所有属性
    pub fn all(&self) -> &[Property] {
        &self.props
    }

    /// 获取某个类型的首个属性
    pub fn get(&self, code: PropertyCode) -> Option<&Property> {
        self.props.iter().find(|p| p.code == code)
    }

    /// 编码属性列表到缓冲区
    pub fn encode(&self, buf: &mut BytesMut) {
        // 先计算总长度，写入变长字节整数形式的长度
        let mut tmp = BytesMut::new();
        for prop in &self.props {
            prop.encode(&mut tmp);
        }
        let len = tmp.len();
        // 写变长字节整数编码的长度
        let mut x = len as u32;
        loop {
            let mut byte = (x % 128) as u8;
            x /= 128;
            if x > 0 {
                byte |= 0x80;
            }
            buf.put_u8(byte);
            if x == 0 {
                break;
            }
        }
        buf.put(tmp);
    }

    /// 解码属性列表
    pub fn decode(buf: &mut Cursor<&[u8]>) -> Result<Self> {
        let total_len = read_var_byte_integer(buf)? as usize;
        if total_len == 0 {
            return Ok(Properties::new());
        }

        let end_pos = buf.position() as usize + total_len;
        if end_pos > buf.get_ref().len() {
            return Err(Error::Protocol("Properties length exceeds buffer".into()));
        }

        let mut props = Vec::new();

        while (buf.position() as usize) < end_pos {
            let code_byte = read_u8_cursor(buf)?;
            let code = PropertyCode::from_u8(code_byte)
                .ok_or_else(|| Error::Protocol(format!("Unknown property code: {}", code_byte)))?;

            let value = match code {
                PropertyCode::PayloadFormatIndicator
                | PropertyCode::RequestProblemInformation
                | PropertyCode::RequestResponseInformation
                | PropertyCode::MaximumQos
                | PropertyCode::RetainAvailable
                | PropertyCode::WildcardSubscriptionAvailable
                | PropertyCode::SubscriptionIdentifiersAvailable
                | PropertyCode::SharedSubscriptionAvailable => {
                    PropertyValue::Byte(read_u8_cursor(buf)?)
                }
                PropertyCode::ServerKeepAlive
                | PropertyCode::ReceiveMaximum
                | PropertyCode::TopicAliasMaximum
                | PropertyCode::TopicAlias => {
                    PropertyValue::TwoByteInteger(read_u16_cursor(buf)?)
                }
                PropertyCode::MessageExpiryInterval
                | PropertyCode::SessionExpiryInterval
                | PropertyCode::WillDelayInterval
                | PropertyCode::MaximumPacketSize => {
                    PropertyValue::FourByteInteger(read_u32_cursor(buf)?)
                }
                PropertyCode::SubscriptionIdentifier => {
                    PropertyValue::VariableByteInteger(read_var_byte_integer(buf)?)
                }
                PropertyCode::ContentType
                | PropertyCode::ResponseTopic
                | PropertyCode::AssignedClientIdentifier
                | PropertyCode::AuthenticationMethod
                | PropertyCode::ResponseInformation
                | PropertyCode::ServerReference
                | PropertyCode::ReasonString => {
                    PropertyValue::Utf8String(read_utf8_cursor(buf)?)
                }
                PropertyCode::CorrelationData
                | PropertyCode::AuthenticationData => {
                    PropertyValue::Binary(read_binary_cursor(buf)?)
                }
                PropertyCode::UserProperty => {
                    let name = read_utf8_cursor(buf)?;
                    let val = read_utf8_cursor(buf)?;
                    PropertyValue::StringPair(name, val)
                }
            };

            props.push(Property { code, value });
        }

        Ok(Properties { props })
    }

    // ----- 便捷方法对应 C++ 的 get<T>() 模板函数 -----

    /// 获取 u8 类型属性值
    pub fn get_byte(&self, code: PropertyCode) -> Option<u8> {
        self.get(code).and_then(|p| {
            if let PropertyValue::Byte(v) = p.value { Some(v) } else { None }
        })
    }

    /// 获取 u16 类型属性值
    pub fn get_u16(&self, code: PropertyCode) -> Option<u16> {
        self.get(code).and_then(|p| {
            if let PropertyValue::TwoByteInteger(v) = p.value { Some(v) } else { None }
        })
    }

    /// 获取 u32 类型属性值
    pub fn get_u32(&self, code: PropertyCode) -> Option<u32> {
        self.get(code).and_then(|p| {
            match p.value {
                PropertyValue::FourByteInteger(v) => Some(v),
                PropertyValue::VariableByteInteger(v) => Some(v),
                _ => None,
            }
        })
    }

    /// 获取字符串类型属性值
    pub fn get_string(&self, code: PropertyCode) -> Option<&str> {
        self.get(code).and_then(|p| {
            if let PropertyValue::Utf8String(ref s) = p.value { Some(s.as_str()) } else { None }
        })
    }

    /// 获取二进制类型属性值
    pub fn get_binary(&self, code: PropertyCode) -> Option<&[u8]> {
        self.get(code).and_then(|p| {
            if let PropertyValue::Binary(ref v) = p.value { Some(v.as_slice()) } else { None }
        })
    }

    /// 获取用户属性（字符串对）
    pub fn get_string_pair(&self, code: PropertyCode) -> Option<(&str, &str)> {
        self.get(code).and_then(|p| {
            if let PropertyValue::StringPair(ref name, ref val) = p.value {
                Some((name.as_str(), val.as_str()))
            } else {
                None
            }
        })
    }
}
