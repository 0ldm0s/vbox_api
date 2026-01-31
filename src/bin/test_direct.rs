//! 直接测试 - 直接启动虚拟机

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

    // 获取所有虚拟机
    let machines = client.get_machines(&vbox_handle).unwrap();
    println!("✓ 获取到 {} 台虚拟机", machines.len());

    if !machines.is_empty() {
        let machine_handle = &machines[0];
        println!("✓ 使用第一台虚拟机: {}", machine_handle);

        // 获取会话
        let session_handle = client.get_session_object(&vbox_handle).unwrap();
        println!("✓ 获取会话: {}", session_handle);

        // 直接启动虚拟机（不先锁定）
        println!("\n=== 直接启动虚拟机 ===");
        println!("尝试启动虚拟机...");
        match client.launch_vm_process(machine_handle, &session_handle) {
            Ok(progress) => {
                println!("✓ 虚拟机已启动，progress: {}", progress);
            }
            Err(e) => {
                println!("✗ 启动失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
