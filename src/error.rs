//! 错误类型定义

use thiserror::Error;

/// VirtualBox API 错误类型
#[derive(Error, Debug)]
pub enum VboxError {
    /// SOAP 请求失败
    #[error("SOAP 请求失败: {0}")]
    SoapRequestFailed(String),

    /// 认证失败
    #[error("认证失败")]
    AuthenticationFailed,

    /// 未找到对象
    #[error("未找到对象: {0}")]
    ObjectNotFound(String),

    /// 无效的句柄
    #[error("无效的句柄: {0}")]
    InvalidHandle(String),

    /// 无效输入
    #[error("无效输入: {0}")]
    InvalidInput(String),

    /// IO 错误
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 网络错误
    #[error("网络错误: {0}")]
    Network(#[from] reqwest::Error),

    /// XML 解析错误
    #[error("XML 解析错误: {0}")]
    XmlParse(String),

    /// 介质已挂载
    #[error("介质已挂载")]
    AlreadyAttached,
}

/// VirtualBox API 结果类型
pub type Result<T> = std::result::Result<T, VboxError>;
