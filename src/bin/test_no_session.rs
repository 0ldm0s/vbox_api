//! 测试：不使用 session 对象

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
        println!("✓ 使用第一台虚拟机: {}", machine_handle);

        // 直接调用 SOAP，不预先获取会话
        println!("尝试启动虚拟机（使用空会话）...");

        // 构造 SOAP 请求，使用会话 ID "0"（零值会话）
        let body = format!(
            r#"<ns0:IMachine_launchVMProcess xmlns:ns0="http://www.virtualbox.org/">
                <_this>{}</_this>
                <session>00000000-0000-0000-0000-000000000000</session>
                <name>headless</name>
                <environment></environment>
            </ns0:IMachine_launchVMProcess>"#,
            machine_handle
        );

        match client.call("IMachine_launchVMProcess", &body) {
            Ok(response) => {
                println!("✓ 虚拟机已启动");
                println!("响应: {}", response);
            }
            Err(e) => {
                println!("✗ 启动失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
