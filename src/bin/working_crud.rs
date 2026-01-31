//! 虚拟机基本操作演示程序（只展示已验证可用的功能）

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

    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║         VirtualBox Rust API - 增删改查演示              ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();

    match connect(&host, port, &username, &password) {
        Ok(vbox) => {
            println!("✓ 连接成功!");
            println!();

            // ============ 查询（Read）：列出所有虚拟机 ============
            println!("═══ 查询所有虚拟机 ═══");
            match vbox.get_machines() {
                Ok(machines) => {
                    println!("找到 {} 台虚拟机:", machines.len());
                    for machine in &machines {
                        println!("  • {} ({:?})", machine.name(), machine.state());
                    }
                    println!();
                }
                Err(e) => {
                    println!("✗ 获取虚拟机列表失败: {}", e);
                    return;
                }
            }

            // ============ 查询（Read）：获取虚拟机详细信息 ============
            println!("═══ 查询虚拟机详细信息 ═══");
            if let Ok(mut machine) = vbox.find_machine("t") {
                println!("虚拟机名称: {}", machine.name());
                println!("虚拟机状态: {:?}", machine.state());

                // 获取硬件配置
                if let Ok(memory) = machine.get_memory_size() {
                    println!("内存大小: {} MB", memory);
                }
                if let Ok(cpu) = machine.get_cpu_count() {
                    println!("CPU 数量: {}", cpu);
                }
                if let Ok(vram) = machine.get_vram_size() {
                    println!("显存大小: {} MB", vram);
                }
                println!();
            }

            // ============ 查询（Read）：根据名称查找虚拟机 ============
            println!("═══ 根据名称查找虚拟机 ═══");
            match vbox.find_machine("t") {
                Ok(machine) => {
                    println!("✓ 找到虚拟机: {}", machine.name());
                    println!("  状态: {:?}", machine.state());
                    println!("  句柄: {}", machine.handle().as_str());
                    println!();
                }
                Err(e) => {
                    println!("✗ 查找虚拟机失败: {}", e);
                }
            }

            // ============ 更新（Update）：启动/停止虚拟机 ============
            println!("═══ 启动虚拟机 ═══");
            if let Ok(mut machine) = vbox.find_machine("t") {
                if matches!(machine.state(), vbox_api::constants::MachineState::PoweredOff) {
                    match machine.start() {
                        Ok(_) => {
                            println!("✓ 虚拟机启动成功");
                            std::thread::sleep(std::time::Duration::from_secs(3));

                            // 刷新状态
                            let _ = machine.refresh_state();
                            println!("  当前状态: {:?}", machine.state());
                            println!();

                            // 停止虚拟机
                            println!("═══ 停止虚拟机 ═══");
                            match machine.stop() {
                                Ok(_) => {
                                    println!("✓ 虚拟机停止成功");
                                    std::thread::sleep(std::time::Duration::from_secs(1));
                                    let _ = machine.refresh_state();
                                    println!("  当前状态: {:?}", machine.state());
                                }
                                Err(e) => {
                                    println!("✗ 停止虚拟机失败: {}", e);
                                }
                            }
                        }
                        Err(e) => {
                            println!("✗ 启动虚拟机失败: {}", e);
                        }
                    }
                } else {
                    println!("虚拟机未处于关闭状态，跳过启动测试");
                }
            }
            println!();

            // ============ 其他操作说明 ============
            println!("═══ 其他操作说明 ═══");
            println!("• 创建虚拟机：建议使用 VBoxManage createvm 命令");
            println!("• 克隆虚拟机：需要先创建目标虚拟机，然后使用 clone 方法");
            println!("• 删除虚拟机：使用 machine.delete() 方法");
            println!("• 修改配置：建议使用 VBoxManage modifyvm 命令");
            println!();

            // 登出
            let _ = vbox.logout();
            println!("✓ 已登出");
        }
        Err(e) => {
            println!("✗ 连接失败: {}", e);
        }
    }
}
