//! VirtualBox 主模型

use std::sync::Arc;
use crate::context::Context;
use crate::handle::Handle;
use crate::error::{Result, VboxError};
use crate::models::base::BaseModel;
use crate::constants::MachineState;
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
        let client = self.ctx.client();
        let handles = client.get_machines(self.handle.as_str())?;

        let mut machines = Vec::new();
        for machine_handle in handles {
            // 获取虚拟机名称
            let name = client
                .get_machine_name(&machine_handle)
                .unwrap_or_else(|_| "Unknown".to_string());

            // 获取虚拟机状态
            let state_str = client
                .get_machine_state(&machine_handle)
                .unwrap_or_else(|_| "PoweredOff".to_string());
            let state = parse_machine_state(&state_str);

            machines.push(Machine::new(
                self.ctx.clone(),
                Handle::new(machine_handle),
                name,
                state,
            ));
        }

        Ok(machines)
    }

    /// 根据名称或 ID 查找虚拟机
    ///
    /// # 参数
    /// - `name_or_id`: 虚拟机名称或 ID
    ///
    /// # 返回
    /// 找到的虚拟机，如果不存在则返回错误
    pub fn find_machine(&self, name_or_id: &str) -> Result<Machine> {
        let client = self.ctx.client();

        // 尝试按名称查找
        let machine_handle = client.find_machine(self.handle.as_str(), name_or_id)?;

        // 获取虚拟机名称
        let name = client
            .get_machine_name(&machine_handle)
            .unwrap_or_else(|_| name_or_id.to_string());

        // 获取虚拟机状态
        let state_str = client
            .get_machine_state(&machine_handle)
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let state = parse_machine_state(&state_str);

        Ok(Machine::new(
            self.ctx.clone(),
            Handle::new(machine_handle),
            name,
            state,
        ))
    }

    /// 创建新虚拟机
    ///
    /// # 参数
    /// - `name`: 虚拟机名称
    ///
    /// # 返回
    /// 创建的虚拟机
    pub fn create_machine(&self, name: &str) -> Result<Machine> {
        let client = self.ctx.client();
        let machine_handle = client.create_machine(self.handle.as_str(), name, None)?;

        // 获取虚拟机状态
        let state_str = client
            .get_machine_state(&machine_handle)
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let state = parse_machine_state(&state_str);

        Ok(Machine::new(
            self.ctx.clone(),
            Handle::new(machine_handle),
            name.to_string(),
            state,
        ))
    }

    /// 创建带设置文件路径的新虚拟机
    ///
    /// # 参数
    /// - `name`: 虚拟机名称
    /// - `settings_file`: 设置文件路径
    ///
    /// # 返回
    /// 创建的虚拟机
    pub fn create_machine_with_settings(&self, name: &str, settings_file: &str) -> Result<Machine> {
        let client = self.ctx.client();
        let machine_handle = client.create_machine(self.handle.as_str(), name, Some(settings_file))?;

        // 获取虚拟机状态
        let state_str = client
            .get_machine_state(&machine_handle)
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let state = parse_machine_state(&state_str);

        Ok(Machine::new(
            self.ctx.clone(),
            Handle::new(machine_handle),
            name.to_string(),
            state,
        ))
    }

    /// 根据句柄获取虚拟机
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    ///
    /// # 返回
    /// 虚拟机对象
    pub fn get_machine_by_handle(&self, machine_handle: &str) -> Result<Machine> {
        let client = self.ctx.client();

        // 获取虚拟机名称
        let name = client
            .get_machine_name(machine_handle)
            .unwrap_or_else(|_| "Unknown".to_string());

        // 获取虚拟机状态
        let state_str = client
            .get_machine_state(machine_handle)
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let state = parse_machine_state(&state_str);

        Ok(Machine::new(
            self.ctx.clone(),
            Handle::new(machine_handle.to_string()),
            name,
            state,
        ))
    }

    /// 登出
    pub fn logout(&self) -> Result<()> {
        let client = self.ctx.client();
        client.logoff(self.handle.as_str())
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
