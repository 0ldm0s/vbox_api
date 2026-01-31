//! VirtualBox API Rust 包装库
//!
//! 这是一个 Rust 语言的 VirtualBox SOAP API 包装库，
//! 提供了对 VirtualBox 功能的程序化访问。

pub mod error;
pub mod client;
pub mod handle;
pub mod context;
pub mod models;
pub mod constants;

// 导出常用类型
pub use error::{VboxError, Result};
pub use handle::Handle;
pub use context::Context;
pub use client::SoapClient;
pub use models::{
    base::BaseModel,
    virtualbox::VirtualBox,
    machine::Machine,
    medium::Medium,
    session::Session,
};
pub use constants::{AccessMode, MediumDeviceType, MachineState};

/// 连接到 VirtualBox WebService 并登录
///
/// # 参数
/// - `host`: VirtualBox WebService 主机地址，默认 "localhost"
/// - `port`: VirtualBox WebService 端口，默认 18083
/// - `username`: 登录用户名
/// - `password`: 登录密码
///
/// # 返回
/// 已登录的 VirtualBox 实例
///
/// # 示例
/// ```no_run
/// # use vbox_api::{connect, VirtualBox, VboxError};
/// # fn try_main() -> vbox_api::Result<VirtualBox> {
/// connect("localhost", 18083, "user", "pass")
/// # }
/// ```
pub fn connect(
    host: &str,
    port: u16,
    username: &str,
    password: &str,
) -> Result<VirtualBox> {
    let mut client = SoapClient::new(host, port)?;
    let handle_str = client.logon(username, password)?;
    let handle = Handle::new(handle_str);

    let mut ctx = Context::new(std::sync::Arc::new(client));
    ctx.set_api_handle(handle.clone());

    let mut vbox = VirtualBox::new(ctx);
    vbox.set_handle(handle);

    Ok(vbox)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_creation() {
        let handle = Handle::new("test-handle".to_string());
        assert_eq!(handle.as_str(), "test-handle");
        assert!(!handle.is_empty());
    }

    #[test]
    fn test_handle_empty() {
        let handle = Handle::new(String::new());
        assert!(handle.is_empty());
    }

    #[test]
    fn test_handle_from_str() {
        let handle: Handle = "test-handle".into();
        assert_eq!(handle.as_str(), "test-handle");
    }

    #[test]
    fn test_handle_display() {
        let handle = Handle::new("test-handle".to_string());
        assert_eq!(format!("{}", handle), "test-handle");
    }

    #[test]
    fn test_error_display() {
        let err = VboxError::ObjectNotFound("test-vm".to_string());
        assert_eq!(format!("{}", err), "未找到对象: test-vm");
    }

    #[test]
    fn test_machine_state_display() {
        // MachineState 应该能够正常显示
        let state = MachineState::PoweredOff;
        assert_eq!(format!("{:?}", state), "PoweredOff");
    }
}
