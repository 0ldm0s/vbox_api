//! Guest Additions ISO 挂载演示

use std::env;
use vbox_api::{connect, models::base::BaseModel};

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

    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║       VirtualBox Rust API - Guest Additions 演示           ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();

    match connect(&host, port, &username, &password) {
        Ok(vbox) => {
            println!("✓ 连接成功!");
            println!();

            // 查找虚拟机
            match vbox.find_machine(&vm_name) {
                Ok(mut machine) => {
                    println!("虚拟机: {}", machine.name());
                    println!("状态: {:?}", machine.state());
                    println!();

                    // 获取 Guest Additions ISO 路径
                    println!("=== 获取 Guest Additions ISO 路径 ===");
                    let client = machine.context().client();
                    let vbox_handle = machine.context().api_handle().unwrap().as_str();
                    match client.get_guest_additions_iso_path(vbox_handle) {
                        Ok(iso_path) => {
                            println!("Guest Additions ISO 路径:");
                            println!("  {}", iso_path);
                            println!();
                        }
                        Err(e) => {
                            println!("✗ 获取 ISO 路径失败: {}", e);
                        }
                    }

                    // 挂载 Guest Additions ISO
                    println!("=== 挂载 Guest Additions ISO ===");
                    println!("尝试自动挂载到默认光驱位置...");
                    match machine.mount_guest_additions_auto() {
                        Ok(_) => {
                            println!("✓ Guest Additions ISO 挂载成功!");
                            println!();
                            println!("后续步骤:");
                            println!("1. 启动虚拟机");
                            println!("2. 在虚拟机内运行安装程序:");
                            println!("   - Windows: 运行 VBoxWindowsAdditions.exe");
                            println!("   - Linux: 运行 sudo sh /media/cdrom/VBoxLinuxAdditions.run");
                            println!("3. 安装完成后重启虚拟机");
                        }
                        Err(e) => {
                            println!("✗ 挂载失败: {}", e);
                            println!();
                            println!("尝试手动指定挂载位置...");
                            // 尝试常见的光驱位置
                            let locations = vec![
                                ("IDE Controller", 0, 0),
                                ("IDE", 0, 0),
                                ("SATA", 0, 0),
                            ];
                            for (controller, port, device) in locations {
                                println!("尝试挂载到 {}:{}...", controller, port);
                                match machine.mount_guest_additions(controller, port, device) {
                                    Ok(_) => {
                                        println!("✓ 成功挂载到 {}:{}", controller, port);
                                        break;
                                    }
                                    Err(_) => continue,
                                }
                            }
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
