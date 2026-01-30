//! 存储介质模型

use crate::context::Context;
use crate::handle::Handle;
use crate::error::{Result, VboxError};
use crate::models::base::BaseModel;
use crate::constants::MediumDeviceType;

/// 存储介质模型
pub struct Medium {
    /// 上下文
    ctx: Context,
    /// 介质句柄
    handle: Handle,
    /// 介质名称
    name: String,
    /// 介质设备类型
    device_type: MediumDeviceType,
}

impl Medium {
    /// 创建新的介质实例
    pub fn new(ctx: Context, handle: Handle, name: String, device_type: MediumDeviceType) -> Self {
        Self {
            ctx,
            handle,
            name,
            device_type,
        }
    }

    /// 获取介质名称
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 获取设备类型
    pub fn device_type(&self) -> MediumDeviceType {
        self.device_type
    }

    /// 删除介质
    pub fn delete(&self) -> Result<()> {
        // TODO: 实现删除逻辑
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }

    /// 压缩介质（仅适用于动态分配的硬盘）
    pub fn compact(&self) -> Result<()> {
        // TODO: 实现压缩逻辑
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }
}

impl BaseModel for Medium {
    fn handle(&self) -> &Handle {
        &self.handle
    }

    fn context(&self) -> &Context {
        &self.ctx
    }

    fn to_dict(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "handle": self.handle.as_str(),
            "name": self.name,
            "device_type": format!("{:?}", self.device_type),
        }))
    }
}
