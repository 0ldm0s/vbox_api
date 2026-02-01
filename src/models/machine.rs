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

    /// 强制解锁虚拟机会话
    ///
    /// # 说明
    /// 此方法使用 VBoxManage 命令行工具强制清除虚拟机的会话锁定。
    /// 用于处理会话状态异常（Locked 但虚拟机未运行）的情况。
    ///
    /// # 注意
    /// 此方法会调用外部命令，需要在系统中安装 VirtualBox 并配置好路径。
    pub fn force_unlock_session(&self) -> Result<()> {
        self.force_unlock_session_with_path(None)
    }

    /// 强制解锁虚拟机会话（指定 VBoxManage 路径）
    ///
    /// # 参数
    /// - `vboxmanage_path`: VBoxManage 可执行文件的路径，如果为 None 则自动检测
    ///
    /// # 说明
    /// 此方法使用 VBoxManage 命令行工具强制清除虚拟机的会话锁定。
    pub fn force_unlock_session_with_path(&self, vboxmanage_path: Option<&str>) -> Result<()> {
        let vboxmanage = if let Some(path) = vboxmanage_path {
            path.to_string()
        } else {
            // 自动检测 VBoxManage 路径
            Self::find_vboxmanage()?
        };

        println!("使用 VBoxManage: {}", vboxmanage);

        // 获取虚拟机名称
        let vm_name = self.name();

        // 构造命令：VBoxManage controlvm <vmname> poweroff
        // 这会尝试关闭虚拟机，如果虚拟机未运行则会清除锁定状态
        let output = std::process::Command::new(&vboxmanage)
            .args(["controlvm", vm_name, "poweroff", "--force"])
            .output();

        match output {
            Ok(result) => {
                let stdout = String::from_utf8_lossy(&result.stdout);
                let stderr = String::from_utf8_lossy(&result.stderr);
                println!("VBoxManage 输出: {}", stdout);
                if !stderr.is_empty() {
                    println!("VBoxManage 错误: {}", stderr);
                }
                Ok(())
            }
            Err(e) => {
                Err(VboxError::Io(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("无法执行 VBoxManage: {}", e)
                )))
            }
        }
    }

    /// 查找 VBoxManage 可执行文件
    fn find_vboxmanage() -> Result<String> {
        // 常见的 VBoxManage 路径
        let possible_paths = vec![
            // Windows
            "C:\\VirtualBox\\VBoxManage.exe",
            "C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe",
            "C:\\Program Files (x86)\\Oracle\\VirtualBox\\VBoxManage.exe",
            // Linux/macOS
            "vboxmanage",
            "/usr/bin/vboxmanage",
            "/usr/local/bin/vboxmanage",
            "/usr/local/bin/VBoxManage",
        ];

        for path in possible_paths {
            // 检查是否可直接执行
            if let Ok(result) = std::process::Command::new(path)
                .arg("--version")
                .output()
            {
                if result.status.success() {
                    return Ok(path.to_string());
                }
            }
        }

        Err(VboxError::SoapRequestFailed(
            "无法找到 VBoxManage，请手动指定路径或确保 VirtualBox 已正确安装".to_string()
        ))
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

    /// 截取屏幕截图
    ///
    /// # 参数
    /// - `format`: 图片格式 ("PNG", "JPEG", "BGR", "BGRA", "RGBA")，默认 "PNG"
    ///
    /// # 返回
    /// Base64 编码的图片数据
    ///
    /// # 说明
    /// 此方法需要虚拟机处于运行状态，会自动使用 Shared 锁获取 Console
    pub fn screenshot(&self, format: &str) -> Result<String> {
        let client = self.ctx.client();
        let vbox_handle = self.ctx.api_handle().unwrap().as_str();

        // 先获取当前实际状态
        let current_state_str = client.get_machine_state(self.handle.as_str())
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let current_state = parse_machine_state(&current_state_str);

        // 检查虚拟机是否运行
        if current_state != MachineState::Running {
            return Err(VboxError::SoapRequestFailed(
                format!("虚拟机未运行，当前状态: {:?}", current_state)
            ));
        }

        // 获取会话对象
        let session_handle = client.get_session_object(vbox_handle)?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 获取 Display
        let display_handle = client.get_display(&console_handle)?;

        // 截图
        let result = client.take_screenshot(&display_handle, 0, format);

        // 解锁
        let _ = client.unlock_machine(&session_handle);

        result
    }

    /// 截取屏幕截图（指定尺寸）
    ///
    /// # 参数
    /// - `width`: 图片宽度
    /// - `height`: 图片高度
    /// - `format`: 图片格式 ("PNG", "JPEG", "BGR", "BGRA", "RGBA")，默认 "PNG"
    ///
    /// # 返回
    /// Base64 编码的图片数据
    ///
    /// # 说明
    /// 此方法需要虚拟机处于运行状态，会自动使用 Shared 锁获取 Console
    pub fn screenshot_scaled(&self, width: u32, height: u32, format: &str) -> Result<String> {
        let client = self.ctx.client();
        let vbox_handle = self.ctx.api_handle().unwrap().as_str();

        // 先获取当前实际状态
        let current_state_str = client.get_machine_state(self.handle.as_str())
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let current_state = parse_machine_state(&current_state_str);

        // 检查虚拟机是否运行
        if current_state != MachineState::Running {
            return Err(VboxError::SoapRequestFailed(
                format!("虚拟机未运行，当前状态: {:?}", current_state)
            ));
        }

        // 获取会话对象
        let session_handle = client.get_session_object(vbox_handle)?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 获取 Display
        let display_handle = client.get_display(&console_handle)?;

        // 截图
        let result = client.take_screenshot_scaled(&display_handle, 0, width, height, format);

        // 解锁
        let _ = client.unlock_machine(&session_handle);

        result
    }

    /// 获取屏幕分辨率
    ///
    /// # 返回
    /// (width, height, bitsPerPixel)
    ///
    /// # 说明
    /// 此方法需要虚拟机处于运行状态
    pub fn screen_resolution(&self) -> Result<(u32, u32, u32)> {
        let client = self.ctx.client();
        let vbox_handle = self.ctx.api_handle().unwrap().as_str();

        // 先获取当前实际状态
        let current_state_str = client.get_machine_state(self.handle.as_str())
            .unwrap_or_else(|_| "PoweredOff".to_string());
        let current_state = parse_machine_state(&current_state_str);

        // 检查虚拟机是否运行
        if current_state != MachineState::Running {
            return Err(VboxError::SoapRequestFailed(
                format!("虚拟机未运行，当前状态: {:?}", current_state)
            ));
        }

        // 获取会话对象
        let session_handle = client.get_session_object(vbox_handle)?;

        // 锁定虚拟机（使用 Shared 锁）
        client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

        // 获取 Console
        let console_handle = client.get_console(&session_handle)?;

        // 获取 Display
        let display_handle = client.get_display(&console_handle)?;

        // 获取分辨率
        let result = client.get_screen_resolution(&display_handle, 0);

        // 解锁
        let _ = client.unlock_machine(&session_handle);

        result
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

    /// 获取虚拟机内存大小（MB）
    pub fn get_memory_size(&self) -> Result<u32> {
        let client = self.ctx.client();
        let value = client.get_machine_memory_size(self.handle.as_str())?;
        value.parse::<u32>().map_err(|_| {
            VboxError::SoapRequestFailed(format!("无法解析内存大小: {}", value))
        })
    }

    /// 设置虚拟机内存大小（MB）
    ///
    /// # 参数
    /// - `memory_size_mb`: 内存大小（MB）
    ///
    /// 注意：此方法需要虚拟机处于可变状态，需要使用会话锁定
    pub fn set_memory_size(&self, memory_size_mb: u32) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 使用写锁锁定虚拟机
        client.lock_machine(self.handle.as_str(), &session_handle, "Write")?;

        // 设置内存大小
        let result = client.set_machine_memory_size(self.handle.as_str(), memory_size_mb);

        // 保存设置
        let _ = client.save_settings(self.handle.as_str());

        // 解锁
        let _ = client.unlock_machine(&session_handle);

        result
    }

    /// 获取虚拟机 CPU 数量
    pub fn get_cpu_count(&self) -> Result<u32> {
        let client = self.ctx.client();
        let value = client.get_machine_cpu_count(self.handle.as_str())?;
        value.parse::<u32>().map_err(|_| {
            VboxError::SoapRequestFailed(format!("无法解析 CPU 数量: {}", value))
        })
    }

    /// 设置虚拟机 CPU 数量
    ///
    /// # 参数
    /// - `cpu_count`: CPU 数量
    ///
    /// 注意：此方法需要虚拟机处于可变状态，需要使用会话锁定
    pub fn set_cpu_count(&self, cpu_count: u32) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 使用写锁锁定虚拟机
        client.lock_machine(self.handle.as_str(), &session_handle, "Write")?;

        // 设置 CPU 数量
        let result = client.set_machine_cpu_count(self.handle.as_str(), cpu_count);

        // 保存设置
        let _ = client.save_settings(self.handle.as_str());

        // 解锁
        let _ = client.unlock_machine(&session_handle);

        result
    }

    /// 获取虚拟机 VRAM 大小（MB）
    pub fn get_vram_size(&self) -> Result<u32> {
        let client = self.ctx.client();

        // 先获取图形适配器
        let adapter_handle = client.get_graphics_adapter(self.handle.as_str())?;

        // 再获取 VRAM 大小
        let value = client.graphics_adapter_get_vram(&adapter_handle)?;
        value.parse::<u32>().map_err(|_| {
            VboxError::SoapRequestFailed(format!("无法解析 VRAM 大小: {}", value))
        })
    }

    /// 设置虚拟机 VRAM 大小（MB）
    ///
    /// # 参数
    /// - `vram_size_mb`: VRAM 大小（MB）
    pub fn set_vram_size(&self, vram_size_mb: u32) -> Result<()> {
        let client = self.ctx.client();

        // 获取会话对象
        let session_handle = client.get_session_object(self.ctx.api_handle().unwrap().as_str())?;

        // 使用写锁锁定虚拟机
        client.lock_machine(self.handle.as_str(), &session_handle, "Write")?;

        // 获取图形适配器
        let adapter_handle = client.get_graphics_adapter(self.handle.as_str())?;

        // 设置 VRAM 大小
        let result = client.graphics_adapter_set_vram(&adapter_handle, vram_size_mb);

        // 保存设置
        let _ = client.save_settings(self.handle.as_str());

        // 解锁
        let _ = client.unlock_machine(&session_handle);

        result
    }

    /// 注册虚拟机
    ///
    /// 将虚拟机注册到 VirtualBox
    pub fn register(&self) -> Result<()> {
        let client = self.ctx.client();
        client.register_machine(self.ctx.api_handle().unwrap().as_str(), self.handle.as_str())?;
        Ok(())
    }

    /// 注销虚拟机
    ///
    /// 从 VirtualBox 注销虚拟机（不删除文件）
    pub fn unregister(&self) -> Result<()> {
        let client = self.ctx.client();
        client.unregister_machine(self.ctx.api_handle().unwrap().as_str(), self.handle.as_str())?;
        Ok(())
    }

    /// 获取虚拟机信息字典
    ///
    /// # 返回
    /// 包含虚拟机详细信息的 JSON 对象
    pub fn get_info(&self) -> Result<serde_json::Value> {
        let memory = self.get_memory_size().unwrap_or(0);
        let cpu_count = self.get_cpu_count().unwrap_or(0);
        let vram = self.get_vram_size().unwrap_or(0);

        Ok(serde_json::json!({
            "name": self.name,
            "state": format!("{:?}", self.state),
            "handle": self.handle.as_str(),
            "memory_size_mb": memory,
            "cpu_count": cpu_count,
            "vram_size_mb": vram,
        }))
    }

    /// 挂载 Guest Additions ISO 到虚拟机光驱
    ///
    /// # 参数
    /// - `controller_name`: 存储控制器名称（如 "IDE Controller", "SATA"）
    /// - `port`: 端口号（通常 IDE 的主设备是 0，SATA 的第一个设备是 0）
    /// - `device`: 设备号（通常 0 代表主设备，1 代表从设备）
    ///
    /// # 示例
    /// ```no_run
    /// # use vbox_api::Machine;
    /// # fn test(machine: &Machine) -> vbox_api::Result<()> {
    /// // 挂载到 IDE 控制器的第一个光驱（端口 0，设备 0）
    /// machine.mount_guest_additions("IDE Controller", 0, 0)?;
    /// # Ok(())
    /// # }
    /// ```
    /// 挂载 Guest Additions ISO 到虚拟机光驱
    ///
    /// # 参数
    /// - `controller_name`: 存储控制器名称（如 "IDE Controller", "SATA"）
    /// - `port`: 端口号
    /// - `device`: 设备号
    ///
    /// 会根据虚拟机状态自动选择处理方式：
    /// - PoweredOff: 直接修改配置
    /// - Running: 使用 Shared 锁挂载
    pub fn mount_guest_additions(&self, controller_name: &str, port: u32, device: u32) -> Result<()> {
        let client = self.ctx.client();
        let vbox_handle = self.ctx.api_handle().unwrap().as_str();

        // 获取 Guest Additions ISO 路径
        let iso_path = client.get_guest_additions_iso_path(vbox_handle)?;
        println!("Guest Additions ISO 路径: {}", iso_path);

        // 打开介质
        let medium_handle = client.open_medium(vbox_handle, &iso_path, "DVD")?;
        println!("介质句柄: {}", medium_handle);

        // 根据虚拟机状态选择处理方式
        match self.state {
            MachineState::PoweredOff | MachineState::Aborted => {
                // 关闭状态：使用 VM 锁进行配置修改
                println!("虚拟机已关闭，使用 VM 锁进行配置修改...");
                let session_handle = client.get_session_object(vbox_handle)?;
                client.lock_machine(self.handle.as_str(), &session_handle, "VM")?;

                // 获取会话中的可变虚拟机句柄（关键！）
                let mutable_vm = client.get_session_machine(&session_handle)?;
                println!("可变虚拟机句柄: {}", mutable_vm);

                let result = client.attach_device(&mutable_vm, controller_name, port, device, &medium_handle);
                client.unlock_machine(&session_handle)?;
                result
            }
            MachineState::Running => {
                // 运行状态：使用 Shared 锁挂载
                println!("虚拟机运行中，使用 Shared 锁挂载...");
                let session_handle = client.get_session_object(vbox_handle)?;
                client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

                // 获取会话中的可变虚拟机句柄
                let mutable_vm = client.get_session_machine(&session_handle)?;
                println!("可变虚拟机句柄: {}", mutable_vm);

                let result = client.attach_device(&mutable_vm, controller_name, port, device, &medium_handle)?;
                client.unlock_machine(&session_handle)?;
                Ok(result)
            }
            _ => {
                Err(VboxError::SoapRequestFailed(
                    format!("无法在当前状态 {:?} 下挂载 Guest Additions", self.state)
                ))
            }
        }
    }

    /// 挂载 Guest Additions ISO 到虚拟机的默认光驱位置
    ///
    /// 这是一个便捷方法，尝试自动找到合适的光驱位置
    pub fn mount_guest_additions_auto(&self) -> Result<()> {
        let client = self.ctx.client();
        let vbox_handle = self.ctx.api_handle().unwrap().as_str();

        // 获取 Guest Additions ISO 路径
        let iso_path = client.get_guest_additions_iso_path(vbox_handle)?;
        println!("Guest Additions ISO 路径: {}", iso_path);

        self.mount_iso(&iso_path)
    }

    /// 挂载指定的 ISO 文件到虚拟机的光驱
    ///
    /// # 参数
    /// - `iso_path`: ISO 文件的路径
    ///
    /// # 说明
    /// 此方法会自动检测是否已挂载该 ISO，如果已挂载则直接返回成功。
    /// 根据虚拟机状态自动选择合适的挂载方式：
    /// - PoweredOff/Aborted: 使用 VM 锁进行配置修改
    /// - Running: 使用 Shared 锁进行热插拔
    pub fn mount_iso(&self, iso_path: &str) -> Result<()> {
        let client = self.ctx.client();
        let vbox_handle = self.ctx.api_handle().unwrap().as_str();

        println!("挂载 ISO: {}", iso_path);

        // 打开介质
        let medium_handle = client.open_medium(vbox_handle, iso_path, "DVD")?;
        println!("介质句柄: {}", medium_handle);

        // 提取 ISO 文件名用于检测
        let iso_filename = std::path::Path::new(iso_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // 根据虚拟机状态选择处理方式
        match self.state {
            MachineState::PoweredOff | MachineState::Aborted => {
                // 关闭状态：使用 VM 锁进行配置修改
                println!("虚拟机已关闭/异常，使用 VM 锁进行配置修改...");
                let session_handle = client.get_session_object(vbox_handle)?;
                client.lock_machine(self.handle.as_str(), &session_handle, "VM")?;

                // 获取可变虚拟机句柄（关键！）
                let mutable_vm = client.get_session_machine(&session_handle)?;
                println!("可变虚拟机句柄: {}", mutable_vm);

                // 遍历所有介质附加，检查是否已挂载该 ISO
                let attachments = client.get_medium_attachments(self.handle.as_str())?;
                println!("介质附加数量: {}", attachments.len());

                for attachment in &attachments {
                    // 只检查 DVD 类型的设备
                    if attachment.type_ == "DVD" {
                        // 获取介质位置
                        if let Ok(location) = client.get_medium_location(&attachment.medium) {
                            println!("发现光驱介质: {} ({} 端口 {} 设备 {})", location, attachment.controller, attachment.port, attachment.device);
                            // 检查是否是同一个 ISO 文件
                            if location.contains(iso_filename) || location == iso_path {
                                println!("ISO 已挂载");
                                client.unlock_machine(&session_handle)?;
                                return Ok(());
                            }
                        }
                    }
                }

                // 没有找到已挂载的 ISO，执行挂载
                println!("未找到已挂载的 ISO，开始挂载...");

                let locations = vec![("IDE Controller", 0, 0), ("IDE Controller", 0, 1), ("SATA", 1, 0)];
                let mut attached = false;
                for (controller, port, device) in &locations {
                    match client.attach_device(&mutable_vm, controller, *port, *device, &medium_handle) {
                        Ok(_) => {
                            println!("成功挂载到 {} 端口 {} 设备 {}", controller, port, device);
                            attached = true;
                            break;
                        }
                        Err(e) => {
                            println!("尝试 {} 失败: {}", controller, e);
                        }
                    }
                }

                // 保存设置
                if attached {
                    let _ = client.save_settings(&mutable_vm);
                }

                client.unlock_machine(&session_handle)?;

                if attached {
                    Ok(())
                } else {
                    Err(VboxError::SoapRequestFailed("无法找到合适的光驱位置".to_string()))
                }
            }
            MachineState::Running => {
                // 运行状态：使用 Shared 锁挂载
                println!("虚拟机运行中，使用 Shared 锁挂载...");
                let session_handle = client.get_session_object(vbox_handle)?;
                client.lock_machine(self.handle.as_str(), &session_handle, "Shared")?;

                // 获取可变虚拟机句柄
                let mutable_vm = client.get_session_machine(&session_handle)?;

                // 遍历所有介质附加，检查是否已挂载该 ISO
                let attachments = client.get_medium_attachments(self.handle.as_str())?;
                println!("介质附加数量: {}", attachments.len());

                for attachment in &attachments {
                    // 只检查 DVD 类型的设备
                    if attachment.type_ == "DVD" {
                        // 获取介质位置
                        if let Ok(location) = client.get_medium_location(&attachment.medium) {
                            println!("发现光驱介质: {} ({} 端口 {} 设备 {})", location, attachment.controller, attachment.port, attachment.device);
                            // 检查是否是同一个 ISO 文件
                            if location.contains(iso_filename) || location == iso_path {
                                println!("ISO 已挂载");
                                client.unlock_machine(&session_handle)?;
                                return Ok(());
                            }
                        }
                    }
                }

                // 没有找到已挂载的 ISO，执行挂载
                println!("未找到已挂载的 ISO，开始挂载...");

                let locations = vec![("IDE Controller", 0, 0), ("IDE Controller", 0, 1), ("SATA", 1, 0)];
                let mut attached = false;
                for (controller, port, device) in &locations {
                    match client.attach_device(&mutable_vm, controller, *port, *device, &medium_handle) {
                        Ok(_) => {
                            println!("成功挂载到 {} 端口 {} 设备 {}", controller, port, device);
                            attached = true;
                            break;
                        }
                        Err(e) => {
                            println!("尝试 {} 失败: {}", controller, e);
                        }
                    }
                }

                // 保存设置
                if attached {
                    let _ = client.save_settings(&mutable_vm);
                }

                client.unlock_machine(&session_handle)?;

                if attached {
                    Ok(())
                } else {
                    Err(VboxError::SoapRequestFailed("无法找到合适的光驱位置".to_string()))
                }
            }
            _ => {
                Err(VboxError::SoapRequestFailed(
                    format!("无法在当前状态 {:?} 下挂载 ISO", self.state)
                ))
            }
        }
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
        "Running" => MachineState::Running,
        "PoweredOff" | "powered off" => MachineState::PoweredOff,
        "Saved" => MachineState::Saved,
        "Teleported" => MachineState::Teleported,
        "Aborted" | "aborted" => MachineState::Aborted,
        _ => MachineState::Stopped,
    }
}
