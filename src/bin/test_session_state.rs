//! 测试：检查虚拟机会话状态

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
    println!("✓ 登录成功!");

    let machines = client.get_machines(&vbox_handle).unwrap();
    if !machines.is_empty() {
        let machine_handle = &machines[0];
        println!("✓ 使用虚拟机: {}", machine_handle);

        // 获取虚拟机会话状态
        println!("\n=== 获取虚拟机会话状态 ===");
        let body = format!(
            r#"<ns0:IMachine_getSessionState xmlns:ns0="http://www.virtualbox.org/">
                <_this>{}</_this>
            </ns0:IMachine_getSessionState>"#,
            machine_handle
        );

        match client.call("IMachine_getSessionState", &body) {
            Ok(response) => {
                println!("✓ 会话状态响应: {}", response);
            }
            Err(e) => {
                println!("✗ 获取会话状态失败: {}", e);
            }
        }

        // 获取会话类型
        println!("\n=== 获取虚拟机会话类型 ===");
        let body2 = format!(
            r#"<ns0:IMachine_getSessionType xmlns:ns0="http://www.virtualbox.org/">
                <_this>{}</_this>
            </ns0:IMachine_getSessionType>"#,
            machine_handle
        );

        match client.call("IMachine_getSessionType", &body2) {
            Ok(response) => {
                println!("✓ 会话类型响应: {}", response);
            }
            Err(e) => {
                println!("✗ 获取会话类型失败: {}", e);
            }
        }
    }

    let _ = client.logoff(&vbox_handle);
}
