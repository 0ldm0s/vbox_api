//! 虚拟机增删改查演示程序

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

    println!("连接到 VirtualBox WebService: {}:{}", host, port);
    println!();

    match connect(&host, port, &username, &password) {
        Ok(vbox) => {
            println!("✓ 连接成功!");
            println!();

            // ============ 查询（Read）：列出所有虚拟机 ============
            println!("=== 查询所有虚拟机 ===");
            match vbox.get_machines() {
                Ok(machines) => {
                    println!("找到 {} 台虚拟机:", machines.len());
                    for machine in &machines {
                        println!("  - {} ({:?})", machine.name(), machine.state());
                    }
                    println!();
                }
                Err(e) => {
                    println!("✗ 获取虚拟机列表失败: {}", e);
                }
            }

            // ============ 查询（Read）：获取虚拟机详细信息 ============
            println!("=== 查询虚拟机详细信息 ===");
            if let Ok(machine) = vbox.find_machine("t") {
                match machine.get_info() {
                    Ok(info) => {
                        println!("虚拟机信息:");
                        println!("  名称: {}", info["name"]);
                        println!("  状态: {}", info["state"]);
                        println!("  内存: {} MB", info["memory_size_mb"]);
                        println!("  CPU: {}", info["cpu_count"]);
                        println!("  VRAM: {} MB", info["vram_size_mb"]);
                        println!();
                    }
                    Err(e) => {
                        println!("✗ 获取虚拟机信息失败: {}", e);
                    }
                }
            }

            // ============ 更新（Update）：修改虚拟机配置 ============
            println!("=== 更新虚拟机配置 ===");
            if let Ok(machine) = vbox.find_machine("t") {
                // 获取当前内存大小
                if let Ok(current_memory) = machine.get_memory_size() {
                    println!("当前内存: {} MB", current_memory);

                    // 修改内存大小
                    let new_memory = if current_memory == 512 { 1024 } else { 512 };
                    println!("设置内存为: {} MB", new_memory);
                    match machine.set_memory_size(new_memory) {
                        Ok(_) => {
                            println!("✓ 内存大小已更新");
                            if let Ok(updated_memory) = machine.get_memory_size() {
                                println!("新内存大小: {} MB", updated_memory);
                            }
                        }
                        Err(e) => {
                            println!("✗ 更新内存大小失败: {}", e);
                        }
                    }
                    println!();
                }
            }

            // ============ 创建（Create）：创建新虚拟机 ============
            println!("=== 创建新虚拟机 ===");
            let test_vm_name = "test-vm-rust";
            match vbox.create_machine(test_vm_name) {
                Ok(machine) => {
                    println!("✓ 虚拟机创建成功: {}", machine.name());

                    // 设置虚拟机属性
                    println!("设置虚拟机配置...");
                    if let Err(e) = machine.set_memory_size(1024) {
                        println!("✗ 设置内存失败: {}", e);
                    }
                    if let Err(e) = machine.set_cpu_count(2) {
                        println!("✗ 设置 CPU 失败: {}", e);
                    }
                    if let Err(e) = machine.set_vram_size(16) {
                        println!("✗ 设置 VRAM 失败: {}", e);
                    }
                    println!();
                }
                Err(e) => {
                    println!("✗ 创建虚拟机失败: {}", e);
                    println!();
                }
            }

            // 再次列出所有虚拟机
            println!("=== 更新后的虚拟机列表 ===");
            match vbox.get_machines() {
                Ok(machines) => {
                    println!("找到 {} 台虚拟机:", machines.len());
                    for machine in &machines {
                        println!("  - {} ({:?})", machine.name(), machine.state());
                    }
                    println!();
                }
                Err(e) => {
                    println!("✗ 获取虚拟机列表失败: {}", e);
                }
            }

            // ============ 删除（Delete）：删除测试虚拟机 ============
            println!("=== 删除测试虚拟机 ===");
            if let Ok(machine) = vbox.find_machine(test_vm_name) {
                println!("删除虚拟机: {}", machine.name());
                match machine.delete() {
                    Ok(_) => {
                        println!("✓ 虚拟机已删除");
                        println!();
                    }
                    Err(e) => {
                        println!("✗ 删除虚拟机失败: {}", e);
                        println!();
                    }
                }
            }

            // 最终列表
            println!("=== 最终虚拟机列表 ===");
            match vbox.get_machines() {
                Ok(machines) => {
                    println!("找到 {} 台虚拟机:", machines.len());
                    for machine in &machines {
                        println!("  - {} ({:?})", machine.name(), machine.state());
                    }
                }
                Err(e) => {
                    println!("✗ 获取虚拟机列表失败: {}", e);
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
