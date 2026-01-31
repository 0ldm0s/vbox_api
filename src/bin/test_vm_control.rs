//! 测试虚拟机启动和停止功能

use std::env;
use std::thread;
use std::time::Duration;
use vbox_api::connect;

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
    let vm_name = env::var("VM_NAME").unwrap_or_else(|_| "t".to_string());

    println!("连接到 VirtualBox WebService: {}:{}", host, port);
    println!("测试虚拟机: {}", vm_name);
    println!();

    match connect(&host, port, &username, &password) {
        Ok(vbox) => {
            println!("✓ 连接成功!");
            println!();

            // 查找虚拟机
            match vbox.find_machine(&vm_name) {
                Ok(mut machine) => {
                    println!("✓ 找到虚拟机: {} ({:?})", machine.name(), machine.state());
                    println!();

                    // 刷新状态
                    let _ = machine.refresh_state();
                    println!("当前状态: {:?}", machine.state());
                    println!();

                    // 如果虚拟机已关闭，尝试启动
                    if matches!(machine.state(), vbox_api::constants::MachineState::PoweredOff) {
                        println!("=== 测试启动虚拟机 ===");
                        match machine.start() {
                            Ok(_) => {
                                println!("✓ 启动命令发送成功");
                                println!("等待 5 秒...");
                                thread::sleep(Duration::from_secs(5));

                                // 刷新状态
                                let _ = machine.refresh_state();
                                println!("当前状态: {:?}", machine.state());
                            }
                            Err(e) => {
                                println!("✗ 启动失败: {}", e);
                            }
                        }
                    } else {
                        println!("虚拟机正在运行，跳过启动测试");
                    }
                    println!();

                    // 等待再停止
                    println!("等待 5 秒后停止...");
                    thread::sleep(Duration::from_secs(5));

                    // 停止虚拟机
                    println!("=== 测试停止虚拟机 ===");
                    match machine.stop() {
                        Ok(_) => {
                            println!("✓ 停止命令发送成功");
                            thread::sleep(Duration::from_secs(2));

                            // 刷新状态
                            let _ = machine.refresh_state();
                            println!("当前状态: {:?}", machine.state());
                        }
                        Err(e) => {
                            println!("✗ 停止失败: {}", e);
                        }
                    }
                }
                Err(e) => {
                    println!("✗ 查找虚拟机失败: {}", e);
                }
            }

            // 登出
            let _ = vbox.logout();
            println!();
            println!("✓ 已登出");
        }
        Err(e) => {
            println!("✗ 连接失败: {}", e);
        }
    }
}
