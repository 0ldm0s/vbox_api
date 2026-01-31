//! 直接测试 - 尝试先锁定再启动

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

        // 方法1：尝试先锁定虚拟机，然后启动
        println!("\n=== 方法1: 先锁定再启动 ===");
        println!("尝试锁定虚拟机 (Write)...");
        match client.lock_machine(machine_handle, &session_handle, "Write") {
            Ok(_) => {
                println!("✓ 虚拟机已锁定");

                // 现在尝试启动
                println!("尝试启动虚拟机...");
                match client.launch_vm_process(machine_handle, &session_handle) {
                    Ok(progress) => {
                        println!("✓ 虚拟机已启动，progress: {}", progress);
                    }
                    Err(e) => {
                        println!("✗ 启动失败: {}", e);
                    }
                }

                // 解锁
                let _ = client.unlock_machine(&session_handle);
            }
            Err(e) => {
                println!("✗ 锁定失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
