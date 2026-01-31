//! 测试：每次获取新会话

use std::env;
use vbox_api::SoapClient;

fn main() {
    let host = env::var("VBOX_HOST").unwrap_or_else(|_| "localhost".to_string());
    let port = env::var("VBOX_PORT")
        .unwrap_or_else(|_| "18083".to_string())
        .parse()
        .unwrap_or(18083);
    let username = env::var("VBOX_USER").unwrap_or_else(|_| "".to_string());
    let password = env::var("VBOX_PASSWORD").unwrap_or_else(|_| "".to_string());

    println!("连接到 VirtualBox WebService: {}:{}", host, port);

    let mut client = SoapClient::new(&host, port).unwrap();
    println!("✓ 客户端创建成功");

    let vbox_handle = client.logon(&username, &password).unwrap();
    println!("✓ 登录成功! 句柄: {}", vbox_handle);

    let machines = client.get_machines(&vbox_handle).unwrap();
    println!("✓ 获取到 {} 台虚拟机", machines.len());

    if !machines.is_empty() {
        let machine_handle = &machines[0];
        println!("✓ 使用虚拟机: {}", machine_handle);

        // 直接构造锁定请求，每次都获取新的会话
        println!("\n=== 测试：在同一请求中获取会话并锁定 ===");

        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<soap-env:Envelope xmlns:soap-env="http://schemas.xmlsoap.org/soap/envelope/">
<soap-env:Body>
    <ns0:IMachine_lockMachine xmlns:ns0="http://www.virtualbox.org/">
        <_this>{}</_this>
        <session>{}</session>
        <lockType>1</lockType>
    </ns0:IMachine_lockMachine>
</soap-env:Body>
</soap-env:Envelope>"#,
            machine_handle, vbox_handle
        );

        println!("尝试直接使用 vbox_handle 作为 session...");
        match client.call("IMachine_lockMachine", &body) {
            Ok(response) => {
                println!("✓ 锁定成功!");
                println!("响应: {}", response);
            }
            Err(e) => {
                println!("✗ 锁定失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
