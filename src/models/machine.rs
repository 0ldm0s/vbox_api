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

        // 直接调用 launch_vm_process，它会自动锁定会话
        let _progress = client.launch_vm_process(self.handle.as_str(), &session_handle)?;

        // launch_vm_process 后会话已移交给 VM 进程，不需要解锁

        Ok(())
    }

    /// 停止虚拟机
    pub fn stop(&self) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;
        println!("[DEBUG] 获取会话对象: {}", session_handle);

        // 锁定虚拟机（对于运行的 VM，使用 Shared 锁）
        println!("[DEBUG] 尝试锁定虚拟机（Shared）...");
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;
        println!("[DEBUG] 虚拟机已锁定");

        // 获取 Console
        println!("[DEBUG] 获取 Console...");
        let console_handle = client.get_console(&session_handle)?;
        println!("[DEBUG] Console: {}", console_handle);

        // 关闭虚拟机
        println!("[DEBUG] 关闭虚拟机...");
        client.power_down(&console_handle)?;
        println!("[DEBUG] 虚拟机已关闭");

        // 关闭后解锁
        client.unlock_machine(&session_handle)?;
        println!("[DEBUG] 会话已解锁");

        Ok(())
    }

    /// 暂停虚拟机
    pub fn pause(&self) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 暂停虚拟机
        client.pause_vm(&console_handle)?;

        // 解锁
        client.unlock_machine(&session_handle)?;

        Ok(())
    }

    /// 恢复虚拟机
    pub fn resume(&self) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 恢复虚拟机
        client.resume_vm(&console_handle)?;

        // 解锁
        client.unlock_machine(&session_handle)?;

        Ok(())
    }

    /// 保存虚拟机状态
    pub fn save_state(&self) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 保存状态
        client.save_state(&console_handle)?;

        // 解锁
        client.unlock_machine(&session_handle)?;

        Ok(())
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

    /// 创建快照
    ///
    /// # 参数
    /// - `name`: 快照名称
    /// - `description`: 快照描述
    pub fn take_snapshot(&self, name: &str, description: &str) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 创建快照
        client.take_snapshot(&console_handle, name, description)?;

        // 解锁
        client.unlock_machine(&session_handle)?;

        Ok(())
    }

    /// 恢复快照
    ///
    /// # 参数
    /// - `snapshot_handle`: 快照句柄
    pub fn restore_snapshot(&self, snapshot_handle: &str) -> Result<()> {
        let client = self.ctx.client();
        client.restore_snapshot(self.handle.as_str(), snapshot_handle)?;
        Ok(())
    }

    /// 删除快照
    ///
    /// # 参数
    /// - `snapshot_handle`: 快照句柄
    pub fn delete_snapshot(&self, snapshot_handle: &str) -> Result<()> {
        let client = self.ctx.client();
        client.delete_snapshot(self.handle.as_str(), snapshot_handle)?;
        Ok(())
    }

    /// 获取快照列表
    ///
    /// # 返回
    /// 快照句柄列表
    pub fn get_snapshots(&self) -> Result<Vec<String>> {
        let client = self.ctx.client();
        client.get_snapshots(self.handle.as_str())
    }

    /// 克隆虚拟机
    ///
    /// # 参数
    /// - `name`: 新虚拟机名称
    /// - `mode`: 克隆模式 ("machine", "snapshot", "all")
    pub fn clone(&self, name: &str, mode: &str) -> Result<()> {
        let client = self.ctx.client();
        client.clone_machine(self.handle.as_str(), name, mode)?;
        Ok(())
    }

    /// 删除虚拟机
    pub fn delete(&self) -> Result<()> {
        let client = self.ctx.client();
        client.delete_machine(self.handle.as_str())?;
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
