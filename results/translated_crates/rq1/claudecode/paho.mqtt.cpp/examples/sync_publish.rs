// sync_publish.rs - 同步发布/订阅示例
// 演示同步 Client 的基本用法

use paho_mqtt::*;
use std::time::Duration;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let server_uri = args.get(1).map(|s| s.as_str()).unwrap_or("mqtt://localhost:1883");
    let client_id = args.get(2).map(|s| s.as_str()).unwrap_or("rust_sync_client");

    println!("连接 MQTT broker: {}", server_uri);

    // 创建同步客户端
    let mut client = Client::new(server_uri, client_id)?;
    client.set_timeout(Duration::from_secs(10));

    // 设置连接选项
    let conn_opts = ConnectOptionsBuilder::new()
        .clean_start(true)
        .keep_alive_interval(Duration::from_secs(20))
        .finalize();

    // 连接 (阻塞直到完成)
    println!("正在连接...");
    let rsp = client.connect_with_options(conn_opts)?;
    println!("连接成功! server_uri={}, session_present={}",
        rsp.server_uri, rsp.session_present);

    // 发布消息 (QoS 0，不等待确认)
    println!("发布消息到 test/hello...");
    client.publish_str("test/hello", "Hello MQTT from Rust!", 0, false)?;
    println!("发布完成!");

    // 订阅
    println!("订阅 test/# ...");
    let sub_rsp = client.subscribe("test/#", 1)?;
    println!("订阅成功! reason_codes={:?}", sub_rsp.reason_codes);

    // 启动消费并尝试接收消息
    client.start_consuming();

    // 发布另一条消息供自己接收
    client.publish_str("test/hello", "Self-test message", 1, false)?;

    // 尝试接收
    match client.try_consume_message() {
        Some(msg) => {
            println!("收到消息: topic={}, payload={}",
                msg.topic(),
                msg.payload_str()
            );
        }
        None => {
            println!("没有可用消息（可能 broker 不在本地运行）");
        }
    }

    // 取消订阅
    println!("取消订阅...");
    let unsub_rsp = client.unsubscribe("test/#")?;
    println!("取消订阅成功!");

    // 断开连接
    println!("断开连接...");
    client.disconnect()?;
    println!("完成!");

    Ok(())
}
