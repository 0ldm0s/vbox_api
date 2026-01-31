//! 测试：使用原始 SOAP 请求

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
    println!("✓ 登录成功! 句柄: {}", vbox_handle);

    let machines = client.get_machines(&vbox_handle).unwrap();
    println!("✓ 获取到 {} 台虚拟机", machines.len());

    if !machines.is_empty() {
        let machine_handle = &machines[0];
        println!("✓ 使用虚拟机: {}", machine_handle);

        // 尝试使用 VBoxManage 启动虚拟机来对比
        println!("\n=== 先用 VBoxManage 启动虚拟机 ===");
        let result = std::process::Command::new("C:/VirtualBox/VBoxManage.exe")
            .args(&["startvm", "t", "--type", "headless"])
            .output();

        match result {
            Ok(output) => {
                println!("VBoxManage 输出: {}", String::from_utf8_lossy(&output.stdout));
                if !output.status.success() {
                    println!("VBoxManage 错误: {}", String::from_utf8_lossy(&output.stderr));
                }
            }
            Err(e) => {
                println!("执行 VBoxManage 失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
