// async_publish.rs - 异步发布示例
// 演示 AsyncClient 的基本用法

use paho_mqtt::*;
use std::time::Duration;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // 从命令行参数获取服务器地址，默认使用本地测试 broker
    let args: Vec<String> = std::env::args().collect();
    let server_uri = args.get(1).map(|s| s.as_str()).unwrap_or("mqtt://localhost:1883");
    let client_id = args.get(2).map(|s| s.as_str()).unwrap_or("rust_async_publish");

    println!("连接到 MQTT broker: {}", server_uri);

    // 创建异步客户端
    let client = AsyncClient::new(server_uri, client_id)?;

    // 设置连接选项
    let conn_opts = ConnectOptionsBuilder::new()
        .clean_start(true)
        .keep_alive_interval(Duration::from_secs(20))
        .finalize();

    // 连接
    println!("正在连接...");
    let token = client.connect(conn_opts)?;
    token.wait_for(Duration::from_secs(5))?;
    println!("连接成功!");

    // 发布消息
    let msg = MessageBuilder::new()
        .topic("test/topic")
        .payload_str("Hello from Rust Paho MQTT!")
        .qos(1)
        .finalize()?;

    println!("发布消息到 test/topic...");
    let delivery_token = client.publish_message(msg)?;
    delivery_token.wait_for(Duration::from_secs(5))?;
    println!("发布完成!");

    // 订阅并接收消息
    println!("订阅 test/topic...");
    let sub_token = client.subscribe("test/topic".to_string(), 1, None)?;
    sub_token.wait_for(Duration::from_secs(5))?;
    println!("订阅成功!");

    // 尝试接收消息（非阻塞）
    for _ in 0..5 {
        std::thread::sleep(Duration::from_secs(1));
        if let Some(msg) = client.try_consume_message() {
            println!("收到消息: topic={}, payload={}",
                msg.topic(),
                msg.payload_str()
            );
        }
    }

    // 取消订阅
    println!("取消订阅...");
    let unsub_token = client.unsubscribe_one("test/topic".to_string(), None)?;
    unsub_token.wait_for(Duration::from_secs(5))?;

    // 断开连接
    println!("断开连接...");
    let disconn_token = client.disconnect(None)?;
    disconn_token.wait_for(Duration::from_secs(5))?;
    println!("完成!");

    Ok(())
}
