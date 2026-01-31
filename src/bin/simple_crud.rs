//! 虚拟机增删改查简化演示程序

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
                println!("虚拟机名称: {}", machine.name());
                println!("虚拟机状态: {:?}", machine.state());
                println!("虚拟机句柄: {}", machine.handle().as_str());

                // 获取内存大小
                if let Ok(memory) = machine.get_memory_size() {
                    println!("内存大小: {} MB", memory);
                }

                // 获取 CPU 数量
                if let Ok(cpu) = machine.get_cpu_count() {
                    println!("CPU 数量: {}", cpu);
                }

                // 获取 VRAM 大小
                if let Ok(vram) = machine.get_vram_size() {
                    println!("VRAM 大小: {} MB", vram);
                }
                println!();
            }

            // ============ 更新（Update）：使用 VBoxManage 修改虚拟机配置 ============
            println!("=== 更新虚拟机配置 ===");
            println!("注意：修改虚拟机配置需要复杂的会话锁定管理");
            println!("建议使用 VBoxManage 命令行工具进行配置修改");
            println!();

            // ============ 创建（Create）：创建新虚拟机（演示） ============
            println!("=== 创建新虚拟机（演示） ===");
            println!("注意：创建虚拟机需要指定完整的平台和硬件配置");
            println!("建议使用 VBoxManage 命令行工具创建虚拟机");
            println!();

            // ============ 克隆（Clone）：克隆虚拟机 ============
            println!("=== 克隆虚拟机 ===");
            if let Ok(machine) = vbox.find_machine("t") {
                println!("克隆虚拟机: {}", machine.name());
                match machine.clone("t-clone", "MachineState") {
                    Ok(_) => {
                        println!("✓ 虚拟机克隆成功");

                        // 再次列出所有虚拟机
                        println!();
                        println!("=== 更新后的虚拟机列表 ===");
                        if let Ok(machines) = vbox.get_machines() {
                            println!("找到 {} 台虚拟机:", machines.len());
                            for machine in &machines {
                                println!("  - {} ({:?})", machine.name(), machine.state());
                            }
                        }
                    }
                    Err(e) => {
                        println!("✗ 克隆虚拟机失败: {}", e);
                    }
                }
                println!();
            }

            // ============ 删除（Delete）：删除克隆的虚拟机 ============
            println!("=== 删除克隆的虚拟机 ===");
            if let Ok(machine) = vbox.find_machine("t-clone") {
                println!("删除虚拟机: {}", machine.name());
                match machine.delete() {
                    Ok(_) => {
                        println!("✓ 虚拟机已删除");

                        // 最终列表
                        println!();
                        println!("=== 最终虚拟机列表 ===");
                        if let Ok(machines) = vbox.get_machines() {
                            println!("找到 {} 台虚拟机:", machines.len());
                            for machine in &machines {
                                println!("  - {} ({:?})", machine.name(), machine.state());
                            }
                        }
                    }
                    Err(e) => {
                        println!("✗ 删除虚拟机失败: {}", e);
                    }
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
