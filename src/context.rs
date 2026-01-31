//! 上下文管理

use std::sync::Arc;
use crate::client::SoapClient;
use crate::handle::Handle;

/// 操作上下文
///
/// 存储当前操作的状态和对象引用
#[derive(Clone)]
pub struct Context {
    /// SOAP 客户端
    client: Arc<SoapClient>,
    /// VirtualBox API 句柄
    api_handle: Option<Handle>,
}

impl Context {
    /// 创建新的上下文
    ///
    /// # 参数
    /// - `client`: SOAP 客户端
    pub fn new(client: Arc<SoapClient>) -> Self {
        Self {
            client,
            api_handle: None,
        }
    }

    /// 获取 SOAP 客户端引用
    pub fn client(&self) -> &Arc<SoapClient> {
        &self.client
    }

    /// 获取 API 句柄
    pub fn api_handle(&self) -> Option<&Handle> {
        self.api_handle.as_ref()
    }

    /// 设置 API 句柄
    ///
    /// # 参数
    /// - `handle`: VirtualBox API 句柄
    pub fn set_api_handle(&mut self, handle: Handle) {
        self.api_handle = Some(handle);
    }
}
