//! 最小测试 - 直接启动虚拟机

use std::env;
use vbox_api::{SoapClient, VboxError};

fn main() {
    let host = env::var("VBOX_HOST").unwrap_or_else(|_| "localhost".to_string());
    let port = env::var("VBOX_PORT")
        .unwrap_or_else(|_| "18083".to_string())
        .parse()
        .unwrap_or(18083);
    let username = env::var("VBOX_USER").unwrap_or_else(|_| "".to_string());
    let password = env::var("VBOX_PASSWORD").unwrap_or_else(|_| "".to_string());

    println!("连接到 VirtualBox WebService: {}:{}", host, port);

    match SoapClient::new(&host, port) {
        Ok(mut client) => {
            println!("✓ 客户端创建成功");

            match client.logon(&username, &password) {
                Ok(vbox_handle) => {
                    println!("✓ 登录成功! 句柄: {}", vbox_handle);

                    // 直接查找虚拟机
                    match client.find_machine(&vbox_handle, "t") {
                        Ok(machine_handle) => {
                            println!("✓ 找到虚拟机: {}", machine_handle);

                            // 直接获取会话并启动
                            match client.get_session_object(&vbox_handle) {
                                Ok(session_handle) => {
                                    println!("✓ 获取会话: {}", session_handle);

                                    // 直接启动
                                    println!("尝试启动虚拟机...");
                                    match client.launch_vm_process(&machine_handle, &session_handle) {
                                        Ok(pid) => {
                                            println!("✓ 虚拟机已启动，PID: {}", pid);
                                        }
                                        Err(e) => {
                                            println!("✗ 启动失败: {}", e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    println!("✗ 获取会话失败: {}", e);
                                }
                            }
                        }
                        Err(e) => {
                            println!("✗ 查找虚拟机失败: {}", e);
                        }
                    }

                    let _ = client.logoff(&vbox_handle);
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
