//! 测试：只测试锁定虚拟机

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
    println!("✓ 登录成功!");

    let machines = client.get_machines(&vbox_handle).unwrap();
    if !machines.is_empty() {
        let machine_handle = &machines[0];
        println!("✓ 使用虚拟机: {}", machine_handle);

        // 获取会话
        let session_handle = client.get_session_object(&vbox_handle).unwrap();
        println!("✓ 获取会话: {}", session_handle);

        // 尝试锁定虚拟机 (Write)
        println!("\n=== 尝试锁定虚拟机 (Write) ===");
        match client.lock_machine(machine_handle, &session_handle, "Write") {
            Ok(_) => {
                println!("✓ 虚拟机已锁定!");

                // 解锁
                let _ = client.unlock_machine(&session_handle);
                println!("✓ 已解锁");
            }
            Err(e) => {
                println!("✗ 锁定失败: {}", e);
            }
        }

        // 尝试锁定虚拟机 (Shared)
        println!("\n=== 尝试锁定虚拟机 (Shared) ===");
        let session_handle2 = client.get_session_object(&vbox_handle).unwrap();
        println!("✓ 获取新会话: {}", session_handle2);

        match client.lock_machine(machine_handle, &session_handle2, "Shared") {
            Ok(_) => {
                println!("✓ 虚拟机已锁定!");

                // 解锁
                let _ = client.unlock_machine(&session_handle2);
                println!("✓ 已解锁");
            }
            Err(e) => {
                println!("✗ 锁定失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
