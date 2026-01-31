//! 集成测试 - 实际连接到 VirtualBox WebService

use std::env;
use vbox_api::{SoapClient, VboxError};

fn main() {
    // 初始化日志
    tracing_subscriber::fmt::init();

    let host = env::var("VBOX_HOST").unwrap_or_else(|_| "localhost".to_string());
    let port = env::var("VBOX_PORT")
        .unwrap_or_else(|_| "18083".to_string())
        .parse()
        .unwrap_or(18083);
    let username = env::var("VBOX_USER").unwrap_or_else(|_| env::var("USER").unwrap_or_else(|_| env::var("USERNAME").unwrap_or("user".to_string())));
    let password = env::var("VBOX_PASSWORD").unwrap_or_else(|_| "".to_string());

    println!("连接到 VirtualBox WebService: {}:{}", host, port);
    println!("用户名: {}", username);
    println!();

    // 先测试客户端创建
    match SoapClient::new(&host, port) {
        Ok(mut client) => {
            println!("✓ 客户端创建成功");
            println!();

            // 尝试登录
            println!("尝试登录...");
            match client.logon(&username, &password) {
                Ok(handle) => {
                    println!("✓ 登录成功!");
                    println!("  句柄: {}", handle);
                    println!();

                    // 测试获取虚拟机列表
                    println!("获取虚拟机列表...");
                    match client.get_machines(&handle) {
                        Ok(handles) => {
                            println!("✓ 找到 {} 台虚拟机", handles.len());
                            for (i, h) in handles.iter().enumerate() {
                                println!("  [{}] {}", i, h);

                                // 获取名称
                                if let Ok(name) = client.get_machine_name(h) {
                                    println!("      名称: {}", name);
                                }
                                if let Ok(state) = client.get_machine_state(h) {
                                    println!("      状态: {}", state);
                                }
                            }
                        }
                        Err(e) => {
                            println!("✗ 获取虚拟机列表失败: {}", e);
                        }
                    }

                    // 登出
                    let _ = client.logoff(&handle);
                    println!();
                    println!("✓ 已登出");
                }
                Err(e) => {
                    println!("✗ 登录失败: {}", e);
                }
            }
        }
        Err(e) => {
            println!("✗ 创建客户端失败: {}", e);
        }
    }
}
