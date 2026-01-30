//! 虚拟机模型

use crate::context::Context;
use crate::handle::Handle;
use crate::error::{Result, VboxError};
use crate::models::base::BaseModel;
use crate::constants::MachineState;

/// 虚拟机模型
pub struct Machine {
    /// 上下文
    ctx: Context,
    /// 虚拟机句柄
    handle: Handle,
    /// 虚拟机名称
    name: String,
    /// 虚拟机状态
    state: MachineState,
}

impl Machine {
    /// 创建新的虚拟机实例
    pub fn new(ctx: Context, handle: Handle, name: String) -> Self {
        Self {
            ctx,
            handle,
            name,
            state: MachineState::PoweredOff,
        }
    }

    /// 启动虚拟机
    pub fn start(&self) -> Result<()> {
        // TODO: 实现 SOAP 调用启动虚拟机
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }

    /// 停止虚拟机
    pub fn stop(&self) -> Result<()> {
        // TODO: 实现 SOAP 调用停止虚拟机
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }

    /// 暂停虚拟机
    pub fn pause(&self) -> Result<()> {
        // TODO: 实现暂停逻辑
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }

    /// 恢复虚拟机
    pub fn resume(&self) -> Result<()> {
        // TODO: 实现恢复逻辑
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }

    /// 获取虚拟机名称
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 获取虚拟机状态
    pub fn state(&self) -> MachineState {
        self.state
    }
}

impl BaseModel for Machine {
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
            "state": format!("{:?}", self.state),
        }))
    }
}
