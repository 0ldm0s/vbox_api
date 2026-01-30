//! VirtualBox 主模型

use std::sync::Arc;
use crate::context::Context;
use crate::handle::Handle;
use crate::error::{Result, VboxError};
use crate::models::base::BaseModel;
use super::Machine;

/// VirtualBox 主模型
///
/// 这是 VirtualBox API 的主要入口点
pub struct VirtualBox {
    /// 上下文
    ctx: Context,
    /// VirtualBox 对象句柄
    handle: Handle,
}

impl VirtualBox {
    /// 创建新的 VirtualBox 实例
    ///
    /// # 参数
    /// - `ctx`: 上下文
    pub fn new(mut ctx: Context) -> Self {
        // 注意：这里的 handle 应该在登录后设置
        // 暂时使用空字符串作为占位符
        let handle = Handle::new(String::new());
        Self { ctx, handle }
    }

    /// 设置句柄（用于登录后更新）
    pub(crate) fn set_handle(&mut self, handle: Handle) {
        self.handle = handle;
    }

    /// 获取所有虚拟机
    ///
    /// # 返回
    /// 虚拟机列表
    pub fn get_machines(&self) -> Result<Vec<Machine>> {
        // TODO: 实现 SOAP 调用获取虚拟机列表
        Ok(vec![])
    }

    /// 根据名称或 ID 查找虚拟机
    ///
    /// # 参数
    /// - `name_or_id`: 虚拟机名称或 ID
    ///
    /// # 返回
    /// 找到的虚拟机，如果不存在则返回错误
    pub fn find_machine(&self, name_or_id: &str) -> Result<Machine> {
        // TODO: 实现查找逻辑
        Err(VboxError::ObjectNotFound(name_or_id.to_string()))
    }

    /// 创建新虚拟机
    ///
    /// # 参数
    /// - `name`: 虚拟机名称
    ///
    /// # 返回
    /// 创建的虚拟机
    pub fn create_machine(&self, name: &str) -> Result<Machine> {
        // TODO: 实现创建逻辑
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }
}

impl BaseModel for VirtualBox {
    fn handle(&self) -> &Handle {
        &self.handle
    }

    fn context(&self) -> &Context {
        &self.ctx
    }

    fn to_dict(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "handle": self.handle.as_str(),
        }))
    }
}
