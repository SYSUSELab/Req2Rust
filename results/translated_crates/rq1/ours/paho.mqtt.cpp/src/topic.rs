// 实现主题对象和主题过滤器匹配。

use std::sync::Arc;

// unit_id: unit.rust.topic.topic_filter
// description: 定义主题过滤器结构体 TopicFilter，存储原始过滤字符串、通配符标志和可选的字段向量。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_topic_h, requirements://paho.mqtt.cpp/files/src_topic_cpp, requirements://paho.mqtt.cpp/files/include_mqtt_topic_matcher_h
// BEGIN GENERATED BODY unit.rust.topic.topic_filter
pub struct TopicFilter {
    pub filter: String,
    pub has_wildcards: bool,
    pub fields: Option<Vec<String>>,
}
// END GENERATED BODY unit.rust.topic.topic_filter

// unit_id: unit.rust.topic.matching
// description: 实现 TopicFilter 的构造、通配符解析和 matches 方法，遵循 MQTT 主题过滤器匹配规则。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_topic_h, requirements://paho.mqtt.cpp/files/src_topic_cpp, requirements://paho.mqtt.cpp/files/include_mqtt_topic_matcher_h
// BEGIN GENERATED BODY unit.rust.topic.matching
impl TopicFilter {
    pub fn new(filter: &str) -> Self {
        if filter.is_empty() {
            Self {
                filter: String::new(),
                has_wildcards: false,
                fields: None,
            }
        } else {
            let has_wc = Self::has_wildcards(filter);
            let fields = if has_wc {
                Some(Self::split(filter))
            } else {
                None
            };
            Self {
                filter: filter.to_string(),
                has_wildcards: has_wc,
                fields,
            }
        }
    }

    fn has_wildcards(filter: &str) -> bool {
        if filter.is_empty() {
            false
        } else {
            filter.ends_with('#') || filter.contains('+')
        }
    }

    fn split(filter: &str) -> Vec<String> {
        if filter.is_empty() {
            return Vec::new();
        }
        let mut vec: Vec<String> = filter.split('/').map(|s| s.to_string()).collect();
        if filter.ends_with('/') {
            vec.push(String::new());
        }
        vec
    }

    pub fn matches(&self, topic: &str) -> bool {
        match &self.fields {
            None => self.filter == topic,
            Some(fields) => {
                let topic_fields: Vec<&str> = topic.split('/').collect();
                if !fields.is_empty() && !topic_fields.is_empty() {
                    let first = &fields[0];
                    if (first == "+" || first == "#") && topic_fields[0].starts_with('$') {
                        return false;
                    }
                }
                let f_len = fields.len();
                let t_len = topic_fields.len();
                if f_len > t_len {
                    if !(f_len == t_len + 1 && fields.last().map_or(false, |s| s == "#")) {
                        return false;
                    }
                } else if t_len > f_len {
                    if fields.last().map_or(true, |s| s != "#") {
                        return false;
                    }
                }
                let min = std::cmp::min(f_len, t_len);
                for i in 0..min {
                    let f_field = &fields[i];
                    if f_field == "#" {
                        break;
                    }
                    if f_field == "+" {
                        continue;
                    }
                    if f_field != topic_fields[i] {
                        return false;
                    }
                }
                true
            }
        }
    }
}
// END GENERATED BODY unit.rust.topic.matching

// unit_id: unit.rust.topic.topic_struct
// description: Define Topic struct wrapping a client reference, topic name, default QoS, and retained flag.
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_topic_h, requirements://paho.mqtt.cpp/files/src_topic_cpp
// BEGIN GENERATED BODY unit.rust.topic.topic_struct
pub struct Topic {
    client: std::sync::Arc<dyn crate::AsyncClient>,
    topic: String,
    default_qos: u8,
    retained: bool,
}

impl Topic {
    pub fn new(client: std::sync::Arc<dyn crate::AsyncClient>, topic: String, default_qos: u8, retained: bool) -> Self {
        Topic {
            client,
            topic,
            default_qos,
            retained,
        }
    }

    pub fn publish(&self, payload: &[u8]) -> Result<std::sync::Arc<crate::Token>, crate::Error> {
        let msg = crate::Message::new(&self.topic, payload, self.default_qos, self.retained, None)?;
        self.client.publish(msg)
    }

    pub fn publish_with_options(&self, payload: &[u8], qos: u8, retained: bool) -> Result<std::sync::Arc<crate::Token>, crate::Error> {
        let msg = crate::Message::new(&self.topic, payload, qos, retained, None)?;
        self.client.publish(msg)
    }

    pub fn topic(&self) -> &str {
        &self.topic
    }

    pub fn default_qos(&self) -> u8 {
        self.default_qos
    }

    pub fn retained(&self) -> bool {
        self.retained
    }
}
// END GENERATED BODY unit.rust.topic.topic_struct
