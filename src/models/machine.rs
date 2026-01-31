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
    pub fn new(ctx: Context, handle: Handle, name: String, state: MachineState) -> Self {
        Self {
            ctx,
            handle,
            name,
            state,
        }
    }

    /// 启动虚拟机
    pub fn start(&self) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 启动虚拟机
        client.launch_vm_process(self.handle.as_str(), &session_handle)?;

        // 解锁
        client.unlock_machine(&session_handle)?;

        Ok(())
    }

    /// 停止虚拟机
    pub fn stop(&self) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 锁定虚拟机（使用 Write 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Write")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 关闭虚拟机
        client.power_down(&console_handle)?;

        // 解锁
        client.unlock_machine(&session_handle)?;

        Ok(())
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

    /// 刷新虚拟机状态
    pub fn refresh_state(&mut self) -> Result<()> {
        let client = self.ctx.client();
        let state_str = client.get_machine_state(self.handle.as_str())
            .unwrap_or_else(|_| "PoweredOff".to_string());
        self.state = parse_machine_state(&state_str);
        Ok(())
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

/// 解析虚拟机状态字符串
fn parse_machine_state(state_str: &str) -> MachineState {
    match state_str {
        "Running" => MachineState::Starting,
        "PoweredOff" => MachineState::PoweredOff,
        "Saved" => MachineState::Saved,
        "Teleported" => MachineState::Teleported,
        "Aborted" => MachineState::PoweredOff,
        _ => MachineState::Stopped,
    }
}
