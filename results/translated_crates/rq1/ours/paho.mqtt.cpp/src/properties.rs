// 实现 MQTT5 属性和属性列表，包括数值、字符串、二进制对等类型的封装。

use crate::ffi::*;
use std::os::raw::c_int;

// unit_id: unit.rust.properties.property_code
// description: 定义所有 MQTT5 属性标识符的枚举，每个变体对应一个 MQTT5 属性代码，数值与规格一致。用于 Properties::get() 的参数。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_properties_h, requirements://paho.mqtt.cpp/files/src_properties_cpp
// BEGIN GENERATED BODY unit.rust.properties.property_code
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    MaximumQoS = 36,
    RetainAvailable = 37,
    UserProperty = 38,
    MaximumPacketSize = 39,
    WildcardSubscriptionAvailable = 40,
    SubscriptionIdentifierAvailable = 41,
    SharedSubscriptionAvailable = 42,
}

impl PropertyCode {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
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
            36 => Some(PropertyCode::MaximumQoS),
            37 => Some(PropertyCode::RetainAvailable),
            38 => Some(PropertyCode::UserProperty),
            39 => Some(PropertyCode::MaximumPacketSize),
            40 => Some(PropertyCode::WildcardSubscriptionAvailable),
            41 => Some(PropertyCode::SubscriptionIdentifierAvailable),
            42 => Some(PropertyCode::SharedSubscriptionAvailable),
            _ => None,
        }
    }
}

impl From<PropertyCode> for u8 {
    fn from(code: PropertyCode) -> u8 {
        code as u8
    }
}

impl std::convert::TryFrom<u8> for PropertyCode {
    type Error = &'static str;

    fn try_from(v: u8) -> Result<Self, Self::Error> {
        Self::from_u8(v).ok_or("invalid MQTT5 property code")
    }
}
// END GENERATED BODY unit.rust.properties.property_code

// unit_id: unit.rust.properties.property_enum
// description: 表示单个 MQTT5 属性，每个变体携带对应类型的值。覆盖整数、字符串、二进制和字符串对。由 Rust 自动管理内存，无需手动分配释放。提供 code() 方法返回属性标识符。
// calls: unit.rust.properties.property_code
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_properties_h, requirements://paho.mqtt.cpp/files/src_properties_cpp
// BEGIN GENERATED BODY unit.rust.properties.property_enum
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Property {
    PayloadFormatIndicator(u8),
    MessageExpiryInterval(u32),
    ContentType(String),
    ResponseTopic(String),
    CorrelationData(Vec<u8>),
    SubscriptionIdentifier(u32),
    SessionExpiryInterval(u32),
    AssignedClientIdentifier(String),
    ServerKeepAlive(u16),
    AuthenticationMethod(String),
    AuthenticationData(Vec<u8>),
    RequestProblemInformation(u8),
    WillDelayInterval(u32),
    RequestResponseInformation(u8),
    ResponseInformation(String),
    ServerReference(String),
    ReasonString(String),
    ReceiveMaximum(u16),
    TopicAliasMaximum(u16),
    TopicAlias(u16),
    MaximumQoS(u8),
    RetainAvailable(u8),
    UserProperty(String, String),
    MaximumPacketSize(u32),
    WildcardSubscriptionAvailable(u8),
    SubscriptionIdentifierAvailable(u8),
    SharedSubscriptionAvailable(u8),
}

impl Property {
    pub fn code(&self) -> PropertyCode {
        match self {
            Property::PayloadFormatIndicator(_) => PropertyCode::PayloadFormatIndicator,
            Property::MessageExpiryInterval(_) => PropertyCode::MessageExpiryInterval,
            Property::ContentType(_) => PropertyCode::ContentType,
            Property::ResponseTopic(_) => PropertyCode::ResponseTopic,
            Property::CorrelationData(_) => PropertyCode::CorrelationData,
            Property::SubscriptionIdentifier(_) => PropertyCode::SubscriptionIdentifier,
            Property::SessionExpiryInterval(_) => PropertyCode::SessionExpiryInterval,
            Property::AssignedClientIdentifier(_) => PropertyCode::AssignedClientIdentifier,
            Property::ServerKeepAlive(_) => PropertyCode::ServerKeepAlive,
            Property::AuthenticationMethod(_) => PropertyCode::AuthenticationMethod,
            Property::AuthenticationData(_) => PropertyCode::AuthenticationData,
            Property::RequestProblemInformation(_) => PropertyCode::RequestProblemInformation,
            Property::WillDelayInterval(_) => PropertyCode::WillDelayInterval,
            Property::RequestResponseInformation(_) => PropertyCode::RequestResponseInformation,
            Property::ResponseInformation(_) => PropertyCode::ResponseInformation,
            Property::ServerReference(_) => PropertyCode::ServerReference,
            Property::ReasonString(_) => PropertyCode::ReasonString,
            Property::ReceiveMaximum(_) => PropertyCode::ReceiveMaximum,
            Property::TopicAliasMaximum(_) => PropertyCode::TopicAliasMaximum,
            Property::TopicAlias(_) => PropertyCode::TopicAlias,
            Property::MaximumQoS(_) => PropertyCode::MaximumQoS,
            Property::RetainAvailable(_) => PropertyCode::RetainAvailable,
            Property::UserProperty(_, _) => PropertyCode::UserProperty,
            Property::MaximumPacketSize(_) => PropertyCode::MaximumPacketSize,
            Property::WildcardSubscriptionAvailable(_) => PropertyCode::WildcardSubscriptionAvailable,
            Property::SubscriptionIdentifierAvailable(_) => PropertyCode::SubscriptionIdentifierAvailable,
            Property::SharedSubscriptionAvailable(_) => PropertyCode::SharedSubscriptionAvailable,
        }
    }
}
// END GENERATED BODY unit.rust.properties.property_enum

// unit_id: unit.rust.properties.properties_struct
// description: 包含属性列表的集合类型，内部动态数组 props: Vec<Property>。提供空列表初始化的能力。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_properties_h, requirements://paho.mqtt.cpp/files/src_properties_cpp
// BEGIN GENERATED BODY unit.rust.properties.properties_struct
#[derive(Debug, Clone, Default)]
pub struct Properties {
    pub props: Vec<Property>,
}

impl Properties {
    pub fn new() -> Self {
        Properties { props: Vec::new() }
    }
}
// END GENERATED BODY unit.rust.properties.properties_struct

// unit_id: unit.rust.properties.properties_impl
// description: 实现 Properties 的方法：检查是否为空、添加属性、按 PropertyCode 查找属性、获取迭代器。查找失败时返回 None；其他操作无失败。
// calls: unit.rust.properties.property_enum, unit.rust.properties.property_code
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_properties_h, requirements://paho.mqtt.cpp/files/src_properties_cpp
// BEGIN GENERATED BODY unit.rust.properties.properties_impl
impl Properties {
    pub fn empty(&self) -> bool {
        self.props.is_empty()
    }

    pub fn add(&mut self, prop: Property) {
        self.props.push(prop)
    }

    pub fn get(&self, code: PropertyCode) -> Option<Property> {
        self.props.iter().find(|p| p.code() == code).cloned()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Property> {
        self.props.iter()
    }
}
// END GENERATED BODY unit.rust.properties.properties_impl

// 额外的 Properties 方法实现
impl Properties {
    pub fn size(&self) -> usize {
        self.props.len()
    }

    pub fn clear(&mut self) {
        self.props.clear();
    }

    pub fn get_at(&self, idx: usize) -> Option<&Property> {
        self.props.get(idx)
    }

    pub fn get_by_code_index(&self, code: PropertyCode, idx: usize) -> Option<&Property> {
        self.props.iter().filter(|p| p.code() == code).nth(idx)
    }
}

// 实现 IntoIterator 以支持 for 循环
impl IntoIterator for Properties {
    type Item = Property;
    type IntoIter = std::vec::IntoIter<Property>;
    fn into_iter(self) -> Self::IntoIter {
        self.props.into_iter()
    }
}

impl<'a> IntoIterator for &'a Properties {
    type Item = &'a Property;
    type IntoIter = std::slice::Iter<'a, Property>;
    fn into_iter(self) -> Self::IntoIter {
        self.props.iter()
    }
}

impl<'a> IntoIterator for &'a mut Properties {
    type Item = &'a mut Property;
    type IntoIter = std::slice::IterMut<'a, Property>;
    fn into_iter(self) -> Self::IntoIter {
        self.props.iter_mut()
    }
}

impl Property {
    pub fn to_c_struct(&self) -> MQTTProperty {
        let identifier = self.code() as c_int;
        let mut prop: MQTTProperty = unsafe { std::mem::zeroed() };
        prop.identifier = identifier;
        unsafe {
            match self {
                Property::PayloadFormatIndicator(v)
                | Property::RequestProblemInformation(v)
                | Property::RequestResponseInformation(v)
                | Property::MaximumQoS(v)
                | Property::RetainAvailable(v)
                | Property::WildcardSubscriptionAvailable(v)
                | Property::SubscriptionIdentifierAvailable(v)
                | Property::SharedSubscriptionAvailable(v) => {
                    prop.value.byte = *v;
                }
                Property::ServerKeepAlive(v)
                | Property::ReceiveMaximum(v)
                | Property::TopicAliasMaximum(v)
                | Property::TopicAlias(v) => {
                    prop.value.short_integer = *v;
                }
                Property::MessageExpiryInterval(v)
                | Property::SubscriptionIdentifier(v)
                | Property::SessionExpiryInterval(v)
                | Property::WillDelayInterval(v)
                | Property::MaximumPacketSize(v) => {
                    prop.value.integer = *v;
                }
                Property::ContentType(s)
                | Property::ResponseTopic(s)
                | Property::AssignedClientIdentifier(s)
                | Property::AuthenticationMethod(s)
                | Property::ResponseInformation(s)
                | Property::ServerReference(s)
                | Property::ReasonString(s) => {
                    let len = s.len();
                    let data = MQTTAsync_malloc(len + 1) as *mut u8;
                    std::ptr::copy_nonoverlapping(s.as_ptr(), data, len);
                    *data.add(len) = 0u8;
                    prop.value.string_pair.data = MQTTLenString {
                        len: len as c_int,
                        data,
                    };
                    prop.value.string_pair.value = MQTTLenString {
                        len: 0,
                        data: std::ptr::null_mut(),
                    };
                }
                Property::CorrelationData(data) | Property::AuthenticationData(data) => {
                    let len = data.len();
                    let buf = MQTTAsync_malloc(len) as *mut u8;
                    std::ptr::copy_nonoverlapping(data.as_ptr(), buf, len);
                    prop.value.string_pair.data = MQTTLenString {
                        len: len as c_int,
                        data: buf,
                    };
                    prop.value.string_pair.value = MQTTLenString {
                        len: 0,
                        data: std::ptr::null_mut(),
                    };
                }
                Property::UserProperty(key, val) => {
                    let klen = key.len();
                    let kdata = MQTTAsync_malloc(klen + 1) as *mut u8;
                    std::ptr::copy_nonoverlapping(key.as_ptr(), kdata, klen);
                    *kdata.add(klen) = 0u8;
                    let vlen = val.len();
                    let vdata = MQTTAsync_malloc(vlen + 1) as *mut u8;
                    std::ptr::copy_nonoverlapping(val.as_ptr(), vdata, vlen);
                    *vdata.add(vlen) = 0u8;
                    prop.value.string_pair.data = MQTTLenString {
                        len: klen as c_int,
                        data: kdata,
                    };
                    prop.value.string_pair.value = MQTTLenString {
                        len: vlen as c_int,
                        data: vdata,
                    };
                }
            }
        }
        prop
    }

    pub fn from_c_struct(cprop: &MQTTProperty) -> Option<Self> {
        let code = PropertyCode::from_u8(cprop.identifier as u8)?;
        unsafe {
            let prop = match code {
                PropertyCode::PayloadFormatIndicator => Property::PayloadFormatIndicator(cprop.value.byte),
                PropertyCode::MessageExpiryInterval => Property::MessageExpiryInterval(cprop.value.integer),
                PropertyCode::ContentType => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::ContentType(s)
                }
                PropertyCode::ResponseTopic => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::ResponseTopic(s)
                }
                PropertyCode::CorrelationData => {
                    let data = make_vec_from_len_string(&cprop.value.string_pair.data)?;
                    Property::CorrelationData(data)
                }
                PropertyCode::SubscriptionIdentifier => {
                    Property::SubscriptionIdentifier(cprop.value.integer)
                }
                PropertyCode::SessionExpiryInterval => {
                    Property::SessionExpiryInterval(cprop.value.integer)
                }
                PropertyCode::AssignedClientIdentifier => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::AssignedClientIdentifier(s)
                }
                PropertyCode::ServerKeepAlive => Property::ServerKeepAlive(cprop.value.short_integer),
                PropertyCode::AuthenticationMethod => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::AuthenticationMethod(s)
                }
                PropertyCode::AuthenticationData => {
                    let data = make_vec_from_len_string(&cprop.value.string_pair.data)?;
                    Property::AuthenticationData(data)
                }
                PropertyCode::RequestProblemInformation => {
                    Property::RequestProblemInformation(cprop.value.byte)
                }
                PropertyCode::WillDelayInterval => Property::WillDelayInterval(cprop.value.integer),
                PropertyCode::RequestResponseInformation => {
                    Property::RequestResponseInformation(cprop.value.byte)
                }
                PropertyCode::ResponseInformation => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::ResponseInformation(s)
                }
                PropertyCode::ServerReference => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::ServerReference(s)
                }
                PropertyCode::ReasonString => {
                    let s = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    Property::ReasonString(s)
                }
                PropertyCode::ReceiveMaximum => Property::ReceiveMaximum(cprop.value.short_integer),
                PropertyCode::TopicAliasMaximum => Property::TopicAliasMaximum(cprop.value.short_integer),
                PropertyCode::TopicAlias => Property::TopicAlias(cprop.value.short_integer),
                PropertyCode::MaximumQoS => Property::MaximumQoS(cprop.value.byte),
                PropertyCode::RetainAvailable => Property::RetainAvailable(cprop.value.byte),
                PropertyCode::UserProperty => {
                    let key = make_string_from_len_string(&cprop.value.string_pair.data)?;
                    let val = make_string_from_len_string(&cprop.value.string_pair.value)?;
                    Property::UserProperty(key, val)
                }
                PropertyCode::MaximumPacketSize => Property::MaximumPacketSize(cprop.value.integer),
                PropertyCode::WildcardSubscriptionAvailable => {
                    Property::WildcardSubscriptionAvailable(cprop.value.byte)
                }
                PropertyCode::SubscriptionIdentifierAvailable => {
                    Property::SubscriptionIdentifierAvailable(cprop.value.byte)
                }
                PropertyCode::SharedSubscriptionAvailable => {
                    Property::SharedSubscriptionAvailable(cprop.value.byte)
                }
            };
            Some(prop)
        }
    }
}

fn make_string_from_len_string(ls: &MQTTLenString) -> Option<String> {
    if ls.data.is_null() || ls.len <= 0 {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ls.data, ls.len as usize) };
    String::from_utf8(bytes.to_vec()).ok()
}

fn make_vec_from_len_string(ls: &MQTTLenString) -> Option<Vec<u8>> {
    if ls.data.is_null() || ls.len <= 0 {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ls.data, ls.len as usize) };
    Some(bytes.to_vec())
}

impl Properties {
    pub fn to_c_struct(&self) -> MQTTProperties {
        let mut cprops = MQTTProperties::default();
        for prop in &self.props {
            let cprop = prop.to_c_struct();
            let rc = unsafe { MQTTProperties_add(&mut cprops, &cprop) };
            if rc != MQTTASYNC_SUCCESS {
                // On failure, free the partially built properties and return empty.
                unsafe { MQTTProperties_free(&mut cprops); }
                cprops = MQTTProperties::default();
                break;
            }
        }
        cprops
    }

    pub fn from_c_struct(props: *const MQTTProperties) -> Self {
        if props.is_null() {
            return Properties::new();
        }
        let props = unsafe { &*props };
        if props.count == 0 || props.array.is_null() {
            return Properties::new();
        }
        let count = props.count as usize;
        let array = unsafe { std::slice::from_raw_parts(props.array, count) };
        let mut result = Properties::new();
        for cprop in array {
            if let Some(rprop) = Property::from_c_struct(cprop) {
                result.add(rprop);
            }
        }
        result
    }
}

/// Frees an MQTTProperties structure using the C library's MQTTProperties_free.
/// Caller must ensure the pointer is valid and that the properties were allocated
/// through MQTTProperties_add or equivalent.
pub fn mqtt_properties_free(props: &mut MQTTProperties) {
    unsafe { MQTTProperties_free(props as *mut MQTTProperties); }
}
