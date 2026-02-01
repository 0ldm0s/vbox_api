//! VirtualBox API 测试工具
//!
//! 这是一个用于测试 vbox_api 库的可执行文件

use std::env;
use vbox_api::{connect, VboxError, BaseModel};

fn print_usage() {
    println!("vbox_api_test - VirtualBox API 测试工具");
    println!();
    println!("用法:");
    println!("  vbox_api_test list              - 列出所有虚拟机");
    println!("  vbox_api_test info <name/id>    - 显示虚拟机信息");
    println!("  vbox_api_test start <name/id>   - 启动虚拟机");
    println!("  vbox_api_test stop <name/id>    - 停止虚拟机");
    println!("  vbox_api_test unlock <name/id>  - 强制解锁虚拟机会话");
    println!("  vbox_api_test mount <name/id>   - 挂载 Guest Additions ISO");
    println!("  vbox_api_test mount-iso <name/id> <iso路径> - 挂载指定的 ISO 文件");
    println!("  vbox_api_test screenshot <name/id> [输出文件.png] - 截取虚拟机屏幕");
    println!();
    println!("环境变量:");
    println!("  VBOX_HOST      - VirtualBox WebService 主机 (默认: localhost)");
    println!("  VBOX_PORT      - VirtualBox WebService 端口 (默认: 18083)");
    println!("  VBOX_USER      - 登录用户名");
    println!("  VBOX_PASSWORD  - 登录密码");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let host = env::var("VBOX_HOST").unwrap_or_else(|_| "localhost".to_string());
    let port = env::var("VBOX_PORT")
        .unwrap_or_else(|_| "18083".to_string())
        .parse()
        .unwrap_or(18083);
    let username = env::var("VBOX_USER").expect("请设置 VBOX_USER 环境变量");
    let password = env::var("VBOX_PASSWORD").expect("请设置 VBOX_PASSWORD 环境变量");

    if let Err(e) = run_command(&host, port, &username, &password, &args) {
        eprintln!("错误: {}", e);
        std::process::exit(1);
    }
}

fn run_command(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
    args: &[String],
) -> Result<(), VboxError> {
    let vbox = connect(host, port, username, password)?;

    match args[1].as_str() {
        "list" => {
            let machines = vbox.get_machines()?;
            println!("虚拟机列表:");
            for machine in machines {
                println!("  {} - {:?}", machine.name(), machine.state());
            }
        }
        "info" => {
            if args.len() < 3 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID".into()));
            }
            let machine = vbox.find_machine(&args[2])?;
            println!("虚拟机信息:");
            println!("{:?}", machine.to_dict()?);
        }
        "start" => {
            if args.len() < 3 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID".into()));
            }
            let machine = vbox.find_machine(&args[2])?;
            machine.start()?;
            println!("虚拟机已启动");
        }
        "stop" => {
            if args.len() < 3 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID".into()));
            }
            let machine = vbox.find_machine(&args[2])?;
            machine.stop()?;
            println!("虚拟机已停止");
        }
        "unlock" => {
            if args.len() < 3 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID".into()));
            }
            let machine = vbox.find_machine(&args[2])?;
            println!("正在强制解锁虚拟机...");
            machine.force_unlock_session()?;
            println!("解锁完成");
        }
        "mount" => {
            if args.len() < 3 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID".into()));
            }
            let machine = vbox.find_machine(&args[2])?;
            machine.mount_guest_additions_auto()?;
            println!("Guest Additions ISO 挂载完成");
        }
        "mount-iso" => {
            if args.len() < 4 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID 和 ISO 文件路径".into()));
            }
            let machine = vbox.find_machine(&args[2])?;
            machine.mount_iso(&args[3])?;
            println!("ISO 挂载完成");
        }
        "screenshot" => {
            if args.len() < 3 {
                return Err(VboxError::InvalidInput("请指定虚拟机名称或 ID".into()));
            }
            let machine = vbox.find_machine(&args[2])?;

            // 确定输出文件名
            let output_file = if args.len() >= 4 {
                args[3].clone()
            } else {
                format!("screenshot_{}.png", args[2])
            };

            println!("正在截取屏幕...");
            let base64_data = machine.screenshot("PNG")?;

            // 解码 base64 并保存为文件
            use base64::Engine;
            let image_bytes = base64::engine::general_purpose::STANDARD.decode(&base64_data)
                .map_err(|e| VboxError::SoapRequestFailed(format!("Base64 解码失败: {}", e)))?;

            std::fs::write(&output_file, &image_bytes)
                .map_err(|e| VboxError::Io(e))?;

            println!("截图已保存到: {}", output_file);
        }
        _ => {
            print_usage();
        }
    }

    Ok(())
}
