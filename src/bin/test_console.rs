//! 测试：获取运行中虚拟机的 Console

use std::env;
use std::thread;
use std::time::Duration;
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

    // 先用 VBoxManage 启动虚拟机
    println!("启动虚拟机...");
    let _ = std::process::Command::new("C:/VirtualBox/VBoxManage.exe")
        .args(&["startvm", "t", "--type", "headless"])
        .output();

    thread::sleep(Duration::from_secs(3));

    let machines = client.get_machines(&vbox_handle).unwrap();
    if !machines.is_empty() {
        let machine_handle = &machines[0];
        println!("✓ 使用虚拟机: {}", machine_handle);

        // 获取会话
        let session_handle = client.get_session_object(&vbox_handle).unwrap();
        println!("✓ 获取会话: {}", session_handle);

        // 尝试锁定（Shared）
        println!("尝试锁定虚拟机 (Shared)...");
        match client.lock_machine(machine_handle, &session_handle, "Shared") {
            Ok(_) => {
                println!("✓ 虚拟机已锁定");

                // 获取 Console
                println!("获取 Console...");
                match client.get_console(&session_handle) {
                    Ok(console) => {
                        println!("✓ 获取到 Console: {}", console);
                    }
                    Err(e) => {
                        println!("✗ 获取 Console 失败: {}", e);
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

    // 停止虚拟机
    println!("停止虚拟机...");
    let _ = std::process::Command::new("C:/VirtualBox/VBoxManage.exe")
        .args(&["controlvm", "t", "poweroff"])
        .output();

    let _ = client.logoff(&vbox_handle);
}
