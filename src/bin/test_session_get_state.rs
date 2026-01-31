//! 测试：检查会话对象状态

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

    // 获取会话对象
    let session_handle = client.get_session_object(&vbox_handle).unwrap();
    println!("✓ 获取会话: {}", session_handle);

    // 检查会话状态
    println!("\n=== 检查会话状态 ===");
    let body = format!(
        r#"<ns0:ISession_getState xmlns:ns0="http://www.virtualbox.org/">
                <_this>{}</_this>
            </ns0:ISession_getState>"#,
        session_handle
    );

    match client.call("ISession_getState", &body) {
        Ok(response) => {
            println!("✓ 会话状态响应: {}", response);
        }
        Err(e) => {
            println!("✗ 获取会话状态失败: {}", e);
        }
    }

    // 检查会话类型
    println!("\n=== 检查会话类型 ===");
    let body2 = format!(
        r#"<ns0:ISession_getType xmlns:ns0="http://www.virtualbox.org/">
                <_this>{}</_this>
            </ns0:ISession_getType>"#,
        session_handle
    );

    match client.call("ISession_getType", &body2) {
        Ok(response) => {
            println!("✓ 会话类型响应: {}", response);
        }
        Err(e) => {
            println!("✗ 获取会话类型失败: {}", e);
        }
    }

    let _ = client.logoff(&vbox_handle);
}
