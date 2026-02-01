//! SOAP 客户端实现

use reqwest::blocking::Client;
use reqwest::header::{CONTENT_TYPE, HeaderMap};
use crate::error::{Result, VboxError};

/// VirtualBox 命名空间
const VBOX_NS: &str = "http://www.virtualbox.org/";
/// SOAP 命名空间
const SOAP_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";

/// 介质附加信息
#[derive(Debug, Clone)]
pub struct MediumAttachment {
    /// 介质句柄
    pub medium: String,
    /// 设备类型 (DVD, HardDisk, Floppy)
    pub type_: String,
    /// 控制器名称
    pub controller: String,
    /// 端口号
    pub port: u32,
    /// 设备号
    pub device: u32,
}

/// VirtualBox SOAP 客户端
///
/// 负责与 VirtualBox WebService 进行 SOAP 通信
pub struct SoapClient {
    /// WebService URL
    url: String,
    /// HTTP 客户端
    http_client: Client,
}

impl SoapClient {
    /// 创建新的 SOAP 客户端
    ///
    /// # 参数
    /// - `host`: VirtualBox WebService 主机地址
    /// - `port`: VirtualBox WebService 端口
    pub fn new(host: impl Into<String>, port: u16) -> Result<Self> {
        let host = host.into();
        let url = format!("http://{}:{}/", host, port);
        Ok(Self {
            url,
            http_client: Client::new(),
        })
    }

    /// 登录 VirtualBox
    ///
    /// # 参数
    /// - `username`: 登录用户名
    /// - `password`: 登录密码
    ///
    /// # 返回
    /// VirtualBox 对象的句柄
    pub fn logon(&mut self, username: &str, password: &str) -> Result<String> {
        let body = Self::build_logon_request(username, password);
        let response = self.soap_request("IWebsessionManager_logon", &body)?;
        Self::extract_handle(&response)
    }

    /// 登出
    ///
    /// # 参数
    /// - `handle`: VirtualBox 对象句柄
    pub fn logoff(&self, handle: &str) -> Result<()> {
        let body = Self::build_logoff_request(handle);
        self.soap_request("IWebsessionManager_logoff", &body)?;
        Ok(())
    }

    /// 获取虚拟机列表
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    ///
    /// # 返回
    /// 虚拟机句柄列表
    pub fn get_machines(&self, vbox_handle: &str) -> Result<Vec<String>> {
        let body = Self::build_get_machines_request(vbox_handle);
        let response = self.soap_request("IVirtualBox_getMachines", &body)?;
        Self::extract_array_handle(&response)
    }

    /// 根据名称查找虚拟机
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    /// - `name`: 虚拟机名称
    ///
    /// # 返回
    /// 虚拟机句柄
    pub fn find_machine(&self, vbox_handle: &str, name: &str) -> Result<String> {
        let body = Self::build_find_machine_request(vbox_handle, name);
        let response = self.soap_request("IVirtualBox_findMachine", &body)?;
        Self::extract_handle(&response)
    }

    /// 启动虚拟机
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `session_handle`: 会话句柄
    ///
    /// # 返回
    /// 进程句柄（不是数字 PID）
    pub fn launch_vm_process(
        &self,
        machine_handle: &str,
        session_handle: &str,
    ) -> Result<String> {
        let body = Self::build_launch_vm_request(machine_handle, session_handle, "headless");
        println!("[DEBUG] SOAP 请求:\n{}", body);
        let response = self.soap_request("IMachine_launchVMProcess", &body)?;
        println!("[DEBUG] SOAP 响应:\n{}", response);
        Self::extract_handle(&response)
    }

    /// 停止虚拟机
    ///
    /// # 参数
    /// - `console_handle`: Console 对象句柄
    pub fn power_down(&self, console_handle: &str) -> Result<()> {
        let body = Self::build_power_down_request(console_handle);
        self.soap_request("IConsole_powerDown", &body)?;
        Ok(())
    }

    /// 获取会话对象
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    ///
    /// # 返回
    /// 会话句柄
    pub fn get_session_object(&self, vbox_handle: &str) -> Result<String> {
        let body = Self::build_get_session_object_request(vbox_handle);
        let response = self.soap_request("IWebsessionManager_getSessionObject", &body)?;
        Self::extract_handle(&response)
    }

    /// 锁定虚拟机进行会话
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `session_handle`: 会话句柄
    /// - `lock_type`: 锁定类型 ("shared" 或 "write")
    pub fn lock_machine(
        &self,
        machine_handle: &str,
        session_handle: &str,
        lock_type: &str,
    ) -> Result<()> {
        let body = Self::build_lock_machine_request(machine_handle, session_handle, lock_type);
        println!("[DEBUG] 锁定请求:\n{}", body);
        self.soap_request("IMachine_lockMachine", &body)?;
        Ok(())
    }

    /// 解锁虚拟机
    ///
    /// # 参数
    /// - `session_handle`: 会话句柄
    pub fn unlock_machine(&self, session_handle: &str) -> Result<()> {
        let body = Self::build_unlock_machine_request(session_handle);
        self.soap_request("ISession_unlockMachine", &body)?;
        Ok(())
    }

    /// 获取会话的 Console 对象
    ///
    /// # 参数
    /// - `session_handle`: 会话句柄
    ///
    /// # 返回
    /// Console 对象句柄，如果虚拟机未运行则返回空字符串
    pub fn get_console(&self, session_handle: &str) -> Result<String> {
        let body = Self::build_get_console_request(session_handle);
        let response = self.soap_request("ISession_getConsole", &body)?;
        Self::extract_handle(&response)
    }

    /// 获取 Console 的 Display 对象
    ///
    /// # 参数
    /// - `console_handle`: Console 对象句柄
    ///
    /// # 返回
    /// Display 对象句柄
    pub fn get_display(&self, console_handle: &str) -> Result<String> {
        let body = Self::build_get_display_request(console_handle);
        let response = self.soap_request("IConsole_getDisplay", &body)?;
        Self::extract_handle(&response)
    }

    /// 获取屏幕分辨率
    ///
    /// # 参数
    /// - `display_handle`: Display 对象句柄
    /// - `screen_id`: 屏幕 ID（通常为 0）
    ///
    /// # 返回
    /// (width, height, bitsPerPixel)
    pub fn get_screen_resolution(&self, display_handle: &str, screen_id: u32) -> Result<(u32, u32, u32)> {
        let body = Self::build_get_screen_resolution_request(display_handle, screen_id);
        let response = self.soap_request("IDisplay_getScreenResolution", &body)?;

        // 解析响应：width, height, bitsPerPixel
        let width = Self::extract_xml_field(&response, "width")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let height = Self::extract_xml_field(&response, "height")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let bpp = Self::extract_xml_field(&response, "bitsPerPixel")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);

        Ok((width, height, bpp))
    }

    /// 截取屏幕截图
    ///
    /// # 参数
    /// - `display_handle`: Display 对象句柄
    /// - `screen_id`: 屏幕 ID（通常为 0）
    /// - `bitmap_format`: 位图格式 ("PNG", "JPEG", "BGR", "BGRA", "RGBA")
    ///
    /// # 返回
    /// Base64 编码的图片数据
    pub fn take_screenshot(&self, display_handle: &str, screen_id: u32, bitmap_format: &str) -> Result<String> {
        // 先获取屏幕分辨率
        let (width, height, _) = self.get_screen_resolution(display_handle, screen_id)?;

        let body = Self::build_take_screenshot_request(display_handle, screen_id, width, height, bitmap_format);
        let response = self.soap_request("IDisplay_takeScreenShotToArray", &body)?;
        Self::extract_handle(&response)
    }

    /// 截取屏幕截图（指定尺寸）
    ///
    /// # 参数
    /// - `display_handle`: Display 对象句柄
    /// - `screen_id`: 屏幕 ID（通常为 0）
    /// - `width`: 图片宽度
    /// - `height`: 图片高度
    /// - `bitmap_format`: 位图格式 ("PNG", "JPEG", "BGR", "BGRA", "RGBA")
    ///
    /// # 返回
    /// Base64 编码的图片数据
    pub fn take_screenshot_scaled(
        &self,
        display_handle: &str,
        screen_id: u32,
        width: u32,
        height: u32,
        bitmap_format: &str,
    ) -> Result<String> {
        let body = Self::build_take_screenshot_request(display_handle, screen_id, width, height, bitmap_format);
        let response = self.soap_request("IDisplay_takeScreenShotToArray", &body)?;
        Self::extract_handle(&response)
    }

    /// 获取虚拟机名称
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_machine_name(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_name_request(machine_handle);
        let response = self.soap_request("IMachine_getName", &body)?;
        Self::extract_string_value(&response)
    }

    /// 获取虚拟机状态
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_machine_state(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_state_request(machine_handle);
        let response = self.soap_request("IMachine_getState", &body)?;
        Self::extract_string_value(&response)
    }

    /// 暂停虚拟机
    ///
    /// # 参数
    /// - `console_handle`: Console 对象句柄
    pub fn pause_vm(&self, console_handle: &str) -> Result<()> {
        let body = Self::build_pause_request(console_handle);
        self.soap_request("IConsole_pause", &body)?;
        Ok(())
    }

    /// 恢复虚拟机
    ///
    /// # 参数
    /// - `console_handle`: Console 对象句柄
    pub fn resume_vm(&self, console_handle: &str) -> Result<()> {
        let body = Self::build_resume_request(console_handle);
        self.soap_request("IConsole_resume", &body)?;
        Ok(())
    }

    /// 创建虚拟机
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    /// - `name`: 虚拟机名称
    /// - `settings_file`: 设置文件路径（可选）
    ///
    /// # 返回
    /// 创建的虚拟机句柄
    pub fn create_machine(&self, vbox_handle: &str, name: &str, settings_file: Option<&str>) -> Result<String> {
        let body = Self::build_create_machine_request(vbox_handle, name, settings_file);
        let response = self.soap_request("IVirtualBox_createMachine", &body)?;
        Self::extract_handle(&response)
    }

    /// 删除虚拟机
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn delete_machine(&self, machine_handle: &str) -> Result<()> {
        let body = Self::build_delete_machine_request(machine_handle);
        self.soap_request("IMachine_delete", &body)?;
        Ok(())
    }

    /// 创建快照
    ///
    /// # 参数
    /// - `console_handle`: Console 对象句柄
    /// - `name`: 快照名称
    /// - `description`: 快照描述
    ///
    /// # 返回
    /// 快照句柄
    pub fn take_snapshot(&self, console_handle: &str, name: &str, description: &str) -> Result<String> {
        let body = Self::build_take_snapshot_request(console_handle, name, description);
        let response = self.soap_request("IConsole_takeSnapshot", &body)?;
        Self::extract_handle(&response)
    }

    /// 恢复快照
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `snapshot_handle`: 快照句柄
    pub fn restore_snapshot(&self, machine_handle: &str, snapshot_handle: &str) -> Result<()> {
        let body = Self::build_restore_snapshot_request(machine_handle, snapshot_handle);
        self.soap_request("IMachine_restoreSnapshot", &body)?;
        Ok(())
    }

    /// 删除快照
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `snapshot_handle`: 快照句柄
    pub fn delete_snapshot(&self, machine_handle: &str, snapshot_handle: &str) -> Result<()> {
        let body = Self::build_delete_snapshot_request(machine_handle, snapshot_handle);
        self.soap_request("IMachine_deleteSnapshot", &body)?;
        Ok(())
    }

    /// 获取虚拟机快照列表
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    ///
    /// # 返回
    /// 快照句柄列表
    pub fn get_snapshots(&self, machine_handle: &str) -> Result<Vec<String>> {
        let body = Self::build_get_snapshots_request(machine_handle);
        let response = self.soap_request("IMachine_getSnapshots", &body)?;
        Self::extract_array_handle(&response)
    }

    /// 克隆虚拟机
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `name`: 新虚拟机名称
    /// - `mode`: 克隆模式
    ///
    /// # 返回
    /// 克隆的虚拟机句柄
    pub fn clone_machine(&self, machine_handle: &str, name: &str, mode: &str) -> Result<String> {
        let body = Self::build_clone_machine_request(machine_handle, name, mode);
        let response = self.soap_request("IMachine_cloneTo", &body)?;
        Self::extract_handle(&response)
    }

    /// 保存虚拟机状态
    ///
    /// # 参数
    /// - `console_handle`: Console 对象句柄
    pub fn save_state(&self, console_handle: &str) -> Result<()> {
        let body = Self::build_save_state_request(console_handle);
        self.soap_request("IConsole_saveState", &body)?;
        Ok(())
    }

    /// 通用 SOAP 方法调用
    ///
    /// # 参数
    /// - `operation`: SOAP 操作名称
    /// - `body`: 请求体内容
    pub fn call(&self, operation: &str, body: &str) -> Result<String> {
        self.soap_request(operation, body)
    }

    /// 获取虚拟机内存大小
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_machine_memory_size(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_memory_size_request(machine_handle);
        let response = self.soap_request("IMachine_getMemorySize", &body)?;
        Self::extract_string_value(&response)
    }

    /// 设置虚拟机内存大小
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `memory_size_mb`: 内存大小（MB）
    pub fn set_machine_memory_size(&self, machine_handle: &str, memory_size_mb: u32) -> Result<()> {
        let body = Self::build_set_memory_size_request(machine_handle, memory_size_mb);
        self.soap_request("IMachine_setMemorySize", &body)?;
        Ok(())
    }

    /// 获取虚拟机 CPU 数量
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_machine_cpu_count(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_cpu_count_request(machine_handle);
        let response = self.soap_request("IMachine_getCPUCount", &body)?;
        Self::extract_string_value(&response)
    }

    /// 设置虚拟机 CPU 数量
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `cpu_count`: CPU 数量
    pub fn set_machine_cpu_count(&self, machine_handle: &str, cpu_count: u32) -> Result<()> {
        let body = Self::build_set_cpu_count_request(machine_handle, cpu_count);
        self.soap_request("IMachine_setCPUCount", &body)?;
        Ok(())
    }

    /// 获取虚拟机 VRAM 大小
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_machine_vram_size(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_vram_size_request(machine_handle);
        let response = self.soap_request("IMachine_getGraphicsAdapter", &body)?;
        let adapter_handle = Self::extract_handle(&response)?;

        let vram_body = Self::build_graphics_adapter_get_vram_request(&adapter_handle);
        let vram_response = self.soap_request("IGraphicsAdapter_getVRAMSize", &vram_body)?;
        Self::extract_string_value(&vram_response)
    }

    /// 设置虚拟机 VRAM 大小
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `vram_size_mb`: VRAM 大小（MB）
    pub fn set_machine_vram_size(&self, machine_handle: &str, vram_size_mb: u32) -> Result<()> {
        let body = Self::build_get_vram_size_request(machine_handle);
        let response = self.soap_request("IMachine_getGraphicsAdapter", &body)?;
        let adapter_handle = Self::extract_handle(&response)?;

        let set_body = Self::build_graphics_adapter_set_vram_request(&adapter_handle, vram_size_mb);
        self.soap_request("IGraphicsAdapter_setVRAMSize", &set_body)?;
        Ok(())
    }

    /// 获取图形适配器
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_graphics_adapter(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_graphics_adapter_request(machine_handle);
        let response = self.soap_request("IMachine_getGraphicsAdapter", &body)?;
        Self::extract_handle(&response)
    }

    /// 通过图形适配器获取 VRAM 大小
    ///
    /// # 参数
    /// - `adapter_handle`: 图形适配器句柄
    pub fn graphics_adapter_get_vram(&self, adapter_handle: &str) -> Result<String> {
        let body = Self::build_graphics_adapter_get_vram_request(adapter_handle);
        let response = self.soap_request("IGraphicsAdapter_getVRAMSize", &body)?;
        Self::extract_string_value(&response)
    }

    /// 通过图形适配器设置 VRAM 大小
    ///
    /// # 参数
    /// - `adapter_handle`: 图形适配器句柄
    /// - `vram_size_mb`: VRAM 大小（MB）
    pub fn graphics_adapter_set_vram(&self, adapter_handle: &str, vram_size_mb: u32) -> Result<()> {
        let body = Self::build_graphics_adapter_set_vram_request(adapter_handle, vram_size_mb);
        self.soap_request("IGraphicsAdapter_setVRAMSize", &body)?;
        Ok(())
    }

    /// 注册虚拟机
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    /// - `machine_handle`: 虚拟机句柄
    pub fn register_machine(&self, vbox_handle: &str, machine_handle: &str) -> Result<()> {
        let body = Self::build_register_machine_request(vbox_handle, machine_handle);
        self.soap_request("IVirtualBox_registerMachine", &body)?;
        Ok(())
    }

    /// 注销虚拟机
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    /// - `machine_handle`: 虚拟机句柄
    pub fn unregister_machine(&self, vbox_handle: &str, machine_handle: &str) -> Result<()> {
        let body = Self::build_unregister_machine_request(vbox_handle, machine_handle);
        self.soap_request("IMachine_unregister", &body)?;
        Ok(())
    }

    /// 获取 Guest Additions ISO 路径
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    pub fn get_guest_additions_iso_path(&self, vbox_handle: &str) -> Result<String> {
        // 获取系统属性
        let body = Self::build_get_system_properties_request(vbox_handle);
        let response = self.soap_request("IVirtualBox_getSystemProperties", &body)?;
        let props_handle = Self::extract_handle(&response)?;

        // 获取 Guest Additions ISO 路径
        let iso_body = Self::build_get_guest_additions_iso_path_request(&props_handle);
        let iso_response = self.soap_request("ISystemProperties_getDefaultAdditionsISO", &iso_body)?;
        Self::extract_string_value(&iso_response)
    }

    /// 打开介质
    ///
    /// # 参数
    /// - `vbox_handle`: VirtualBox 对象句柄
    /// - `location`: 介质路径
    /// - `medium_type`: 介质类型 ("DVD", "HardDisk", "Floppy")
    pub fn open_medium(&self, vbox_handle: &str, location: &str, medium_type: &str) -> Result<String> {
        let body = Self::build_open_medium_request(vbox_handle, location, medium_type);
        let response = self.soap_request("IVirtualBox_openMedium", &body)?;
        Self::extract_handle(&response)
    }

    /// 附加介质到虚拟机
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `controller_name`: 存储控制器名称
    /// - `port`: 端口号
    /// - `device`: 设备号
    /// - `medium_handle`: 介质句柄
    pub fn attach_device(
        &self,
        machine_handle: &str,
        controller_name: &str,
        port: u32,
        device: u32,
        medium_handle: &str,
    ) -> Result<()> {
        let body = Self::build_attach_device_request(machine_handle, controller_name, port, device, medium_handle);
        self.soap_request("IMachine_attachDevice", &body)?;
        Ok(())
    }

    /// 获取存储控制器（按名称）
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `name`: 控制器名称
    pub fn get_storage_controller_by_name(&self, machine_handle: &str, name: &str) -> Result<String> {
        let body = Self::build_get_storage_controller_by_name_request(machine_handle, name);
        let response = self.soap_request("IMachine_getStorageControllerByName", &body)?;
        Self::extract_handle(&response)
    }

    /// 获取存储控制器上的介质
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `controller_name`: 控制器名称
    /// - `port`: 端口号
    /// - `device`: 设备号
    pub fn get_medium_attachment(
        &self,
        machine_handle: &str,
        controller_name: &str,
        port: u32,
        device: u32,
    ) -> Result<String> {
        let body = format!(
            r#"<ns0:IMachine_getMediumAttachment xmlns:ns0="{}">
                <_this>{}</_this>
                <name>{}</name>
                <port>{}</port>
                <device>{}</device>
            </ns0:IMachine_getMediumAttachment>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(controller_name),
            port,
            device
        );
        let response = self.soap_request("IMachine_getMediumAttachment", &body)?;
        Self::extract_handle(&response)
    }

    /// 获取介质位置
    ///
    /// # 参数
    /// - `medium_handle`: 介质句柄
    pub fn get_medium_location(&self, medium_handle: &str) -> Result<String> {
        let body = format!(
            r#"<ns0:IMedium_getLocation xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMedium_getLocation>"#,
            VBOX_NS,
            Self::escape_xml(medium_handle)
        );
        let response = self.soap_request("IMedium_getLocation", &body)?;
        Self::extract_string_value(&response)
    }

    /// 获取所有介质挂载
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    ///
    /// # 返回
    /// 介质附加信息数组
    pub fn get_medium_attachments(&self, machine_handle: &str) -> Result<Vec<MediumAttachment>> {
        let body = format!(
            r#"<ns0:IMachine_getMediumAttachments xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getMediumAttachments>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        );
        let response = self.soap_request("IMachine_getMediumAttachments", &body)?;
        Self::extract_medium_attachments(&response)
    }

    /// 获取会话中的可变虚拟机
    ///
    /// # 参数
    /// - `session_handle`: 会话句柄
    pub fn get_session_machine(&self, session_handle: &str) -> Result<String> {
        let body = format!(
            r#"<ns0:ISession_getMachine xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:ISession_getMachine>"#,
            VBOX_NS,
            Self::escape_xml(session_handle)
        );
        let response = self.soap_request("ISession_getMachine", &body)?;
        Self::extract_handle(&response)
    }

    /// 获取存储控制器（按索引）
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `index`: 控制器索引
    pub fn get_storage_controller_by_index(&self, machine_handle: &str, index: u32) -> Result<String> {
        let body = Self::build_get_storage_controller_by_index_request(machine_handle, index);
        let response = self.soap_request("IMachine_getStorageControllerByIndex", &body)?;
        Self::extract_handle(&response)
    }

    /// 保存虚拟机设置
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn save_settings(&self, machine_handle: &str) -> Result<()> {
        let body = Self::build_save_settings_request(machine_handle);
        self.soap_request("IMachine_saveSettings", &body)?;
        Ok(())
    }

    /// 获取平台架构
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_platform_architecture(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_platform_architecture_request(machine_handle);
        let response = self.soap_request("IMachine_getPlatformArchitecture", &body)?;
        Self::extract_string_value(&response)
    }

    /// 设置平台架构
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `architecture`: 平台架构 ("x86", "arm")
    pub fn set_platform_architecture(&self, machine_handle: &str, architecture: &str) -> Result<()> {
        let body = Self::build_set_platform_architecture_request(machine_handle, architecture);
        self.soap_request("IMachine_setPlatformArchitecture", &body)?;
        Ok(())
    }

    /// 获取芯片组类型
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_chipset_type(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_chipset_type_request(machine_handle);
        let response = self.soap_request("IMachine_getChipsetType", &body)?;
        Self::extract_string_value(&response)
    }

    /// 设置芯片组类型
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `chipset_type`: 芯片组类型 ("PIIX3", "PIIX4", "ICH9")
    pub fn set_chipset_type(&self, machine_handle: &str, chipset_type: &str) -> Result<()> {
        let body = Self::build_set_chipset_type_request(machine_handle, chipset_type);
        self.soap_request("IMachine_setChipsetType", &body)?;
        Ok(())
    }

    /// 获取显示控制器类型
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    pub fn get_graphics_controller_type(&self, machine_handle: &str) -> Result<String> {
        let body = Self::build_get_graphics_controller_type_request(machine_handle);
        let response = self.soap_request("IMachine_getGraphicsControllerType", &body)?;
        Self::extract_string_value(&response)
    }

    /// 设置显示控制器类型
    ///
    /// # 参数
    /// - `machine_handle`: 虚拟机句柄
    /// - `controller_type`: 显示控制器类型 ("Null", "VBoxVGA", "VMSVGA")
    pub fn set_graphics_controller_type(&self, machine_handle: &str, controller_type: &str) -> Result<()> {
        let body = Self::build_set_graphics_controller_type_request(machine_handle, controller_type);
        self.soap_request("IMachine_setGraphicsControllerType", &body)?;
        Ok(())
    }

    /// 调用 SOAP 方法
    ///
    /// # 参数
    /// - `operation`: SOAP 操作名称
    /// - `body`: 请求体内容
    fn soap_request(&self, operation: &str, body: &str) -> Result<String> {
        let envelope = Self::build_envelope(body);

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, "text/xml; charset=utf-8".parse().unwrap());
        headers.insert("SOAPAction", format!("\"{}\"", operation).parse().unwrap());

        let response = self
            .http_client
            .post(&self.url)
            .headers(headers)
            .body(envelope)
            .send()?;

        let status = response.status();
        let response_text = response.text()?;

        if !status.is_success() {
            println!("[DEBUG] HTTP 状态: {}", status);
            println!("[DEBUG] 响应内容:\n{}", response_text);
            // 尝试从响应中提取错误信息
            let error_msg = Self::extract_error_message(&response_text)
                .unwrap_or_else(|| format!("{} - {}", status, response_text));
            return Err(VboxError::SoapRequestFailed(error_msg));
        }

        Ok(response_text)
    }

    /// 构造 SOAP 信封
    ///
    /// # 参数
    /// - `body`: 请求体内容
    fn build_envelope(body: &str) -> String {
        // 匹配 zeep 的格式：没有 Header，Body 上没有命名空间
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<soap-env:Envelope xmlns:soap-env="{}">
<soap-env:Body>{}</soap-env:Body>
</soap-env:Envelope>"#,
            SOAP_NS, body
        )
    }

    /// 构造登录请求
    fn build_logon_request(username: &str, password: &str) -> String {
        format!(
            r#"<ns0:IWebsessionManager_logon xmlns:ns0="{}">
                <username>{}</username>
                <password>{}</password>
            </ns0:IWebsessionManager_logon>"#,
            VBOX_NS,
            Self::escape_xml(username),
            Self::escape_xml(password)
        )
    }

    /// 构造登出请求
    fn build_logoff_request(handle: &str) -> String {
        format!(
            r#"<ns0:IWebsessionManager_logoff xmlns:ns0="{}">
                <refIVirtualBox>{}</refIVirtualBox>
            </ns0:IWebsessionManager_logoff>"#,
            VBOX_NS,
            Self::escape_xml(handle)
        )
    }

    /// 构造查找虚拟机请求
    fn build_find_machine_request(vbox_handle: &str, name: &str) -> String {
        format!(
            r#"<ns0:IVirtualBox_findMachine xmlns:ns0="{}">
                <_this>{}</_this>
                <nameOrId>{}</nameOrId>
            </ns0:IVirtualBox_findMachine>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle),
            Self::escape_xml(name)
        )
    }

    /// 构造启动虚拟机请求
    fn build_launch_vm_request(
        machine_handle: &str,
        session_handle: &str,
        mode: &str,
    ) -> String {
        // 根据 WSDL，参数名是 environmentChanges，不需要 environment 参数
        format!(
            r#"<ns0:IMachine_launchVMProcess xmlns:ns0="{}">
                <_this>{}</_this>
                <session>{}</session>
                <name>{}</name>
            </ns0:IMachine_launchVMProcess>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(session_handle),
            Self::escape_xml(mode)
        )
    }

    /// 构造关闭虚拟机请求
    fn build_power_down_request(console_handle: &str) -> String {
        format!(
            r#"<ns0:IConsole_powerDown xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IConsole_powerDown>"#,
            VBOX_NS,
            Self::escape_xml(console_handle)
        )
    }

    /// 构造获取 Console 对象请求
    fn build_get_console_request(session_handle: &str) -> String {
        format!(
            r#"<ns0:ISession_getConsole xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:ISession_getConsole>"#,
            VBOX_NS,
            Self::escape_xml(session_handle)
        )
    }

    /// 构造获取 Display 对象请求
    fn build_get_display_request(console_handle: &str) -> String {
        format!(
            r#"<ns0:IConsole_getDisplay xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IConsole_getDisplay>"#,
            VBOX_NS,
            Self::escape_xml(console_handle)
        )
    }

    /// 构造获取屏幕分辨率请求
    fn build_get_screen_resolution_request(display_handle: &str, screen_id: u32) -> String {
        format!(
            r#"<ns0:IDisplay_getScreenResolution xmlns:ns0="{}">
                <_this>{}</_this>
                <screenId>{}</screenId>
            </ns0:IDisplay_getScreenResolution>"#,
            VBOX_NS,
            Self::escape_xml(display_handle),
            screen_id
        )
    }

    /// 构造截图请求
    fn build_take_screenshot_request(
        display_handle: &str,
        screen_id: u32,
        width: u32,
        height: u32,
        bitmap_format: &str,
    ) -> String {
        format!(
            r#"<ns0:IDisplay_takeScreenShotToArray xmlns:ns0="{}">
                <_this>{}</_this>
                <screenId>{}</screenId>
                <width>{}</width>
                <height>{}</height>
                <bitmapFormat>{}</bitmapFormat>
            </ns0:IDisplay_takeScreenShotToArray>"#,
            VBOX_NS,
            Self::escape_xml(display_handle),
            screen_id,
            width,
            height,
            bitmap_format
        )
    }

    /// 构造获取会话对象请求
    fn build_get_session_object_request(vbox_handle: &str) -> String {
        // 恢复使用 refIVirtualBox，但尝试添加命名空间到参数
        format!(
            r#"<ns0:IWebsessionManager_getSessionObject xmlns:ns0="{}">
                <refIVirtualBox xmlns="http://www.virtualbox.org/">{}</refIVirtualBox>
            </ns0:IWebsessionManager_getSessionObject>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle)
        )
    }

    /// 构造锁定虚拟机请求
    fn build_lock_machine_request(
        machine_handle: &str,
        session_handle: &str,
        lock_type: &str,
    ) -> String {
        // LockType 是字符串枚举：Shared, Write, VM, Null
        // 直接使用字符串值
        format!(
            r#"<ns0:IMachine_lockMachine xmlns:ns0="{}">
                <_this>{}</_this>
                <session>{}</session>
                <lockType>{}</lockType>
            </ns0:IMachine_lockMachine>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(session_handle),
            Self::escape_xml(lock_type)
        )
    }

    /// 构造解锁虚拟机请求
    fn build_unlock_machine_request(session_handle: &str) -> String {
        format!(
            r#"<ns0:ISession_unlockMachine xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:ISession_unlockMachine>"#,
            VBOX_NS,
            Self::escape_xml(session_handle)
        )
    }

    /// 构造获取虚拟机名称请求
    fn build_get_name_request(handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getName xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getName>"#,
            VBOX_NS,
            Self::escape_xml(handle)
        )
    }

    /// 构造获取虚拟机状态请求
    fn build_get_state_request(handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getState xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getState>"#,
            VBOX_NS,
            Self::escape_xml(handle)
        )
    }

    /// 构造获取虚拟机列表请求
    fn build_get_machines_request(vbox_handle: &str) -> String {
        format!(
            r#"<ns0:IVirtualBox_getMachines xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IVirtualBox_getMachines>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle)
        )
    }

    /// 构造暂停虚拟机请求
    fn build_pause_request(console_handle: &str) -> String {
        format!(
            r#"<ns0:IConsole_pause xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IConsole_pause>"#,
            VBOX_NS,
            Self::escape_xml(console_handle)
        )
    }

    /// 构造恢复虚拟机请求
    fn build_resume_request(console_handle: &str) -> String {
        format!(
            r#"<ns0:IConsole_resume xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IConsole_resume>"#,
            VBOX_NS,
            Self::escape_xml(console_handle)
        )
    }

    /// 构造创建虚拟机请求
    fn build_create_machine_request(vbox_handle: &str, name: &str, settings_file: Option<&str>) -> String {
        let settings_file_xml = if let Some(path) = settings_file {
            format!("<settingsFile>{}</settingsFile>", Self::escape_xml(path))
        } else {
            String::new()
        };

        // 添加平台架构参数，VirtualBox 7.x 需要指定
        format!(
            r#"<ns0:IVirtualBox_createMachine xmlns:ns0="{}">
                <_this>{}</_this>
                <settingsFile>{}</settingsFile>
                <name>{}</name>
                <flags>0</flags>
                <params></params>
                <platformArchitecture>x86</platformArchitecture>
            </ns0:IVirtualBox_createMachine>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle),
            settings_file_xml,
            Self::escape_xml(name)
        )
    }

    /// 构造删除虚拟机请求
    fn build_delete_machine_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_delete xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_delete>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造创建快照请求
    fn build_take_snapshot_request(console_handle: &str, name: &str, description: &str) -> String {
        format!(
            r#"<ns0:IConsole_takeSnapshot xmlns:ns0="{}">
                <_this>{}</_this>
                <name>{}</name>
                <description>{}</description>
            </ns0:IConsole_takeSnapshot>"#,
            VBOX_NS,
            Self::escape_xml(console_handle),
            Self::escape_xml(name),
            Self::escape_xml(description)
        )
    }

    /// 构造恢复快照请求
    fn build_restore_snapshot_request(machine_handle: &str, snapshot_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_restoreSnapshot xmlns:ns0="{}">
                <_this>{}</_this>
                <snapshot>{}</snapshot>
            </ns0:IMachine_restoreSnapshot>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(snapshot_handle)
        )
    }

    /// 构造删除快照请求
    fn build_delete_snapshot_request(machine_handle: &str, snapshot_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_deleteSnapshot xmlns:ns0="{}">
                <_this>{}</_this>
                <snapshot>{}</snapshot>
            </ns0:IMachine_deleteSnapshot>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(snapshot_handle)
        )
    }

    /// 构造获取快照列表请求
    fn build_get_snapshots_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getSnapshots xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getSnapshots>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造克隆虚拟机请求
    fn build_clone_machine_request(machine_handle: &str, name: &str, mode: &str) -> String {
        format!(
            r#"<ns0:IMachine_cloneTo xmlns:ns0="{}">
                <_this>{}</_this>
                <target>{}</target>
                <mode>{}</mode>
                <options>0</options>
            </ns0:IMachine_cloneTo>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(name),
            Self::escape_xml(mode)
        )
    }

    /// 构造保存状态请求
    fn build_save_state_request(console_handle: &str) -> String {
        format!(
            r#"<ns0:IConsole_saveState xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IConsole_saveState>"#,
            VBOX_NS,
            Self::escape_xml(console_handle)
        )
    }

    /// 构造获取内存大小请求
    fn build_get_memory_size_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getMemorySize xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getMemorySize>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造设置内存大小请求
    fn build_set_memory_size_request(machine_handle: &str, memory_size_mb: u32) -> String {
        format!(
            r#"<ns0:IMachine_setMemorySize xmlns:ns0="{}">
                <_this>{}</_this>
                <memorySize>{}</memorySize>
            </ns0:IMachine_setMemorySize>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            memory_size_mb
        )
    }

    /// 构造获取 CPU 数量请求
    fn build_get_cpu_count_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getCPUCount xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getCPUCount>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造设置 CPU 数量请求
    fn build_set_cpu_count_request(machine_handle: &str, cpu_count: u32) -> String {
        format!(
            r#"<ns0:IMachine_setCPUCount xmlns:ns0="{}">
                <_this>{}</_this>
                <cpuCount>{}</cpuCount>
            </ns0:IMachine_setCPUCount>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            cpu_count
        )
    }

    /// 构造获取 VRAM 大小请求（通过图形适配器）
    fn build_get_vram_size_request(machine_handle: &str) -> String {
        // 首先获取图形适配器，然后获取 VRAM
        format!(
            r#"<ns0:IMachine_getGraphicsAdapter xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getGraphicsAdapter>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造设置 VRAM 大小请求（通过图形适配器）
    fn build_set_vram_size_request(machine_handle: &str, vram_size_mb: u32) -> String {
        // 这个方法需要两步：先获取图形适配器，然后设置 VRAM
        format!(
            r#"<ns0:IMachine_getGraphicsAdapter xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getGraphicsAdapter>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造获取显示控制器类型请求
    fn build_get_graphics_controller_type_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getGraphicsControllerType xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getGraphicsControllerType>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造设置显示控制器类型请求
    fn build_set_graphics_controller_type_request(machine_handle: &str, controller_type: &str) -> String {
        format!(
            r#"<ns0:IMachine_setGraphicsControllerType xmlns:ns0="{}">
                <_this>{}</_this>
                <graphicsControllerType>{}</graphicsControllerType>
            </ns0:IMachine_setGraphicsControllerType>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(controller_type)
        )
    }

    /// 构造获取图形适配器请求
    fn build_get_graphics_adapter_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getGraphicsAdapter xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getGraphicsAdapter>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造获取 VRAM 大小请求（通过图形适配器）
    fn build_graphics_adapter_get_vram_request(adapter_handle: &str) -> String {
        format!(
            r#"<ns0:IGraphicsAdapter_getVRAMSize xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IGraphicsAdapter_getVRAMSize>"#,
            VBOX_NS,
            Self::escape_xml(adapter_handle)
        )
    }

    /// 构造设置 VRAM 大小请求（通过图形适配器）
    fn build_graphics_adapter_set_vram_request(adapter_handle: &str, vram_size_mb: u32) -> String {
        format!(
            r#"<ns0:IGraphicsAdapter_setVRAMSize xmlns:ns0="{}">
                <_this>{}</_this>
                <VRAMSize>{}</VRAMSize>
            </ns0:IGraphicsAdapter_setVRAMSize>"#,
            VBOX_NS,
            Self::escape_xml(adapter_handle),
            vram_size_mb
        )
    }

    /// 构造获取芯片组类型请求
    fn build_get_chipset_type_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getChipsetType xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getChipsetType>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造设置芯片组类型请求
    fn build_set_chipset_type_request(machine_handle: &str, chipset_type: &str) -> String {
        format!(
            r#"<ns0:IMachine_setChipsetType xmlns:ns0="{}">
                <_this>{}</_this>
                <chipsetType>{}</chipsetType>
            </ns0:IMachine_setChipsetType>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(chipset_type)
        )
    }

    /// 构造获取平台架构请求
    fn build_get_platform_architecture_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_getPlatformArchitecture xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_getPlatformArchitecture>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造设置平台架构请求
    fn build_set_platform_architecture_request(machine_handle: &str, architecture: &str) -> String {
        format!(
            r#"<ns0:IMachine_setPlatformArchitecture xmlns:ns0="{}">
                <_this>{}</_this>
                <platformArchitecture>{}</platformArchitecture>
            </ns0:IMachine_setPlatformArchitecture>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(architecture)
        )
    }

    /// 构造保存设置请求
    fn build_save_settings_request(machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_saveSettings xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_saveSettings>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造注册虚拟机请求
    fn build_register_machine_request(vbox_handle: &str, machine_handle: &str) -> String {
        format!(
            r#"<ns0:IVirtualBox_registerMachine xmlns:ns0="{}">
                <_this>{}</_this>
                <machine>{}</machine>
            </ns0:IVirtualBox_registerMachine>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle),
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造注销虚拟机请求
    fn build_unregister_machine_request(vbox_handle: &str, machine_handle: &str) -> String {
        format!(
            r#"<ns0:IMachine_unregister xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IMachine_unregister>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle)
        )
    }

    /// 构造获取系统属性请求
    fn build_get_system_properties_request(vbox_handle: &str) -> String {
        format!(
            r#"<ns0:IVirtualBox_getSystemProperties xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:IVirtualBox_getSystemProperties>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle)
        )
    }

    /// 构造获取 Guest Additions ISO 路径请求
    fn build_get_guest_additions_iso_path_request(props_handle: &str) -> String {
        format!(
            r#"<ns0:ISystemProperties_getDefaultAdditionsISO xmlns:ns0="{}">
                <_this>{}</_this>
            </ns0:ISystemProperties_getDefaultAdditionsISO>"#,
            VBOX_NS,
            Self::escape_xml(props_handle)
        )
    }

    /// 构造获取存储控制器请求（按名称）
    fn build_get_storage_controller_by_name_request(machine_handle: &str, name: &str) -> String {
        format!(
            r#"<ns0:IMachine_getStorageControllerByName xmlns:ns0="{}">
                <_this>{}</_this>
                <name>{}</name>
            </ns0:IMachine_getStorageControllerByName>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(name)
        )
    }

    /// 构造获取存储控制器请求（按索引）
    fn build_get_storage_controller_by_index_request(machine_handle: &str, index: u32) -> String {
        format!(
            r#"<ns0:IMachine_getStorageControllerByIndex xmlns:ns0="{}">
                <_this>{}</_this>
                <index>{}</index>
            </ns0:IMachine_getStorageControllerByIndex>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            index
        )
    }

    /// 构造打开介质请求
    fn build_open_medium_request(vbox_handle: &str, location: &str, medium_type: &str) -> String {
        format!(
            r#"<ns0:IVirtualBox_openMedium xmlns:ns0="{}">
                <_this>{}</_this>
                <location>{}</location>
                <deviceType>{}</deviceType>
                <accessMode>ReadOnly</accessMode>
                <forceNewUuid>false</forceNewUuid>
            </ns0:IVirtualBox_openMedium>"#,
            VBOX_NS,
            Self::escape_xml(vbox_handle),
            Self::escape_xml(location),
            medium_type
        )
    }

    /// 构造附加介质请求
    fn build_attach_device_request(
        machine_handle: &str,
        controller_name: &str,
        port: u32,
        device: u32,
        medium_handle: &str,
    ) -> String {
        format!(
            r#"<ns0:IMachine_attachDevice xmlns:ns0="{}">
                <_this>{}</_this>
                <name>{}</name>
                <controllerPort>{}</controllerPort>
                <device>{}</device>
                <type>DVD</type>
                <medium>{}</medium>
            </ns0:IMachine_attachDevice>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(controller_name),
            port,
            device,
            Self::escape_xml(medium_handle)
        )
    }

    /// 从 SOAP 响应中提取句柄
    fn extract_handle(response: &str) -> Result<String> {
        // 首先尝试匹配 <returnval>value</returnval>
        if let Some(start) = response.find("<returnval>") {
            if let Some(end) = response.find("</returnval>") {
                // 跳过 "<returnval>" 这个标签（11个字符）
                let handle = &response[start + 11..end];
                let trimmed = handle.trim();
                if !trimmed.is_empty() {
                    // 解码 XML 实体（如 &#xD; &#xA;）
                    let decoded = Self::decode_xml_entities(trimmed);
                    // 移除所有空白字符（base64 数据不应该包含换行等）
                    return Ok(decoded.chars().filter(|c| !c.is_whitespace()).collect());
                }
            }
        }

        // 尝试匹配 <returnval/>（空自闭合标签）
        if let Some(pos) = response.find("<returnval/>") {
            return Ok(String::new());
        }

        // 尝试匹配 <returnval value="xxx"/>（属性形式）
        if let Some(start) = response.find("<returnval ") {
            if let Some(end) = response.find("/>") {
                let tag_content = &response[start + 11..end];
                if let Some(value_start) = tag_content.find("value=\"") {
                    let value_part = &tag_content[value_start + 7..];
                    if let Some(value_end) = value_part.find("\"") {
                        return Ok(value_part[..value_end].to_string());
                    }
                }
            }
        }

        Err(VboxError::SoapRequestFailed(
            "无法从响应中提取句柄".to_string(),
        ))
    }

    /// 从 SOAP 响应中提取 PID（进程 ID）
    fn extract_pid(response: &str) -> Result<u32> {
        let handle = Self::extract_handle(response)?;
        handle.parse::<u32>().map_err(|_| {
            VboxError::SoapRequestFailed(format!("无法解析 PID: {}", handle))
        })
    }

    /// 从 SOAP 响应中提取句柄数组
    fn extract_array_handle(response: &str) -> Result<Vec<String>> {
        let mut handles = Vec::new();
        let mut search_start = 0;

        // 搜索所有 returnval 标签（不考虑命名空间）
        while let Some(start) = response[search_start..].find("<returnval>") {
            let absolute_start = search_start + start;
            if let Some(end) = response[absolute_start..].find("</returnval>") {
                let absolute_end = absolute_start + end;
                let handle = &response[absolute_start + 11..absolute_end];
                let trimmed = handle.trim();
                if !trimmed.is_empty() {
                    handles.push(trimmed.to_string());
                }
                search_start = absolute_end + 11;
            } else {
                break;
            }
        }

        // 如果没有找到任何 returnval，返回空数组而不是错误
        Ok(handles)
    }
    fn extract_string_value(response: &str) -> Result<String> {
        Self::extract_handle(response)
    }

    /// 从 SOAP 响应中提取介质附加列表
    ///
    /// IMediumAttachment 是一个结构体，包含以下字段：
    /// - medium: 介质句柄
    /// - type: 设备类型 (DVD, HardDisk, Floppy)
    /// - controller: 控制器名称
    /// - port: 端口号
    /// - device: 设备号
    fn extract_medium_attachments(response: &str) -> Result<Vec<MediumAttachment>> {
        let mut attachments = Vec::new();
        let mut search_start = 0;

        // 响应格式示例：
        // <returnval>
        //   <machine>xxx</machine>
        //   <medium>yyy</medium>
        //   <controller>IDE Controller</controller>
        //   <port>0</port>
        //   <device>0</device>
        //   <type>DVD</type>
        //   ...
        // </returnval>

        loop {
            // 查找下一个 returnval 开始标签
            let start_tag = "<returnval>";
            let Some(block_start) = response[search_start..].find(start_tag) else {
                break;
            };
            let absolute_start = search_start + block_start;

            // 查找对应的结束标签
            let end_tag = "</returnval>";
            let Some(block_end) = response[absolute_start..].find(end_tag) else {
                break;
            };
            let absolute_end = absolute_start + block_end + end_tag.len();

            // 提取整个 block
            let block = &response[absolute_start..absolute_end];

            // 解析各个字段
            let medium = Self::extract_xml_field(block, "medium").unwrap_or_default();
            let type_ = Self::extract_xml_field(block, "type").unwrap_or_default();
            let controller = Self::extract_xml_field(block, "controller").unwrap_or_default();
            let port = Self::extract_xml_field(block, "port")
                .and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
            let device = Self::extract_xml_field(block, "device")
                .and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);

            // 只有当 medium 不为空时才添加（空介质表示该位置没有挂载任何东西）
            if !medium.is_empty() {
                attachments.push(MediumAttachment {
                    medium,
                    type_,
                    controller,
                    port,
                    device,
                });
            }

            search_start = absolute_end;
        }

        Ok(attachments)
    }

    /// 从 XML 块中提取字段值
    fn extract_xml_field(block: &str, field_name: &str) -> Option<String> {
        let start_tag = format!("<{}>", field_name);
        let end_tag = format!("</{}>", field_name);

        if let Some(start) = block.find(&start_tag) {
            let value_start = start + start_tag.len();
            if let Some(end) = block[value_start..].find(&end_tag) {
                let value = &block[value_start..value_start + end];
                return Some(value.trim().to_string());
            }
        }
        None
    }

    /// 从 SOAP 错误响应中提取错误信息
    fn extract_error_message(response: &str) -> Option<String> {
        // 尝试提取 faultstring
        if let Some(start) = response.find("<faultstring>") {
            if let Some(end) = response.find("</faultstring>") {
                let msg = &response[start + 13..end];
                return Some(msg.trim().to_string());
            }
        }

        // 尝试提取描述信息
        if let Some(start) = response.find("<description>") {
            if let Some(end) = response.find("</description>") {
                let msg = &response[start + 13..end];
                return Some(msg.trim().to_string());
            }
        }

        None
    }

    /// XML 转义
    fn escape_xml(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }

    /// 解码 XML 实体
    ///
    /// 处理 &#xD; (回车)、&#xA; (换行) 等 XML 数值实体
    fn decode_xml_entities(s: &str) -> String {
        let mut result = String::with_capacity(s.len());
        let mut chars = s.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '&' {
                // 尝试解析数值实体 &#123; 或 &#x1A;
                if chars.next() == Some('#') {
                    let mut is_hex = false;
                    let mut value = 0u32;

                    if chars.peek() == Some(&'x') || chars.peek() == Some(&'X') {
                        // 十六进制 &#xHH;
                        chars.next();
                        is_hex = true;
                        while let Some(&ch) = chars.peek() {
                            if ch.is_ascii_hexdigit() {
                                chars.next();
                                value = value * 16 + ch.to_digit(16).unwrap_or(0);
                            } else if ch == ';' {
                                chars.next();
                                break;
                            } else {
                                break;
                            }
                        }
                    } else {
                        // 十进制 &#DD;
                        while let Some(&ch) = chars.peek() {
                            if ch.is_ascii_digit() {
                                chars.next();
                                value = value * 10 + ch.to_digit(10).unwrap_or(0);
                            } else if ch == ';' {
                                chars.next();
                                break;
                            } else {
                                break;
                            }
                        }
                    }

                    // 将码位转换为字符
                    if let Some(ch) = char::from_u32(value) {
                        result.push(ch);
                    }
                } else {
                    // 不是数值实体，保持原样
                    result.push(c);
                    if let Some(next) = chars.next() {
                        result.push(next);
                    }
                }
            } else {
                result.push(c);
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_xml() {
        assert_eq!(SoapClient::escape_xml("test"), "test");
        assert_eq!(SoapClient::escape_xml("<test>"), "&lt;test&gt;");
        assert_eq!(SoapClient::escape_xml("\"test\""), "&quot;test&quot;");
        assert_eq!(SoapClient::escape_xml("'test'"), "&apos;test&apos;");
        assert_eq!(SoapClient::escape_xml("a&b"), "a&amp;b");
    }

    #[test]
    fn test_build_envelope() {
        let body = "<test>content</test>";
        let envelope = SoapClient::build_envelope(body);
        assert!(envelope.contains("<soap-env:Envelope"));
        assert!(envelope.contains("<test>content</test>"));
        assert!(envelope.contains("</soap-env:Body>"));
    }

    #[test]
    fn test_extract_handle() {
        let response = r#"<?xml version="1.0"?><returnval>test-handle-123</returnval>"#;
        let handle = SoapClient::extract_handle(response).unwrap();
        assert_eq!(handle, "test-handle-123");
    }

    #[test]
    fn test_extract_handle_invalid() {
        let response = r#"<?xml version="1.0"?><nohandle>test</nohandle>"#;
        assert!(SoapClient::extract_handle(response).is_err());
    }

    #[test]
    fn test_extract_array_handle() {
        let response = r#"<?xml version="1.0"?>
            <returnval>handle1</returnval>
            <returnval>handle2</returnval>
            <returnval>handle3</returnval>"#;
        let handles = SoapClient::extract_array_handle(response).unwrap();
        assert_eq!(handles.len(), 3);
        assert_eq!(handles[0], "handle1");
        assert_eq!(handles[1], "handle2");
        assert_eq!(handles[2], "handle3");
    }

    #[test]
    fn test_extract_array_handle_empty() {
        let response = r#"<?xml version="1.0"?><nohandles></nohandles>"#;
        let handles = SoapClient::extract_array_handle(response).unwrap();
        assert_eq!(handles.len(), 0);
    }

    #[test]
    fn test_extract_pid() {
        let response = r#"<?xml version="1.0"?><returnval>12345</returnval>"#;
        let pid = SoapClient::extract_pid(response).unwrap();
        assert_eq!(pid, 12345);
    }

    #[test]
    fn test_extract_pid_invalid() {
        let response = r#"<?xml version="1.0"?><returnval>not-a-number</returnval>"#;
        assert!(SoapClient::extract_pid(response).is_err());
    }
}
