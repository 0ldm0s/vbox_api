//! SOAP 客户端实现

use reqwest::blocking::Client;
use reqwest::header::{CONTENT_TYPE, HeaderMap};
use crate::error::{Result, VboxError};

/// VirtualBox 命名空间
const VBOX_NS: &str = "http://www.virtualbox.org/";
/// SOAP 命名空间
const SOAP_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";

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
        // 注意：根据 VirtualBox WSDL，第二个参数应该是 session
        format!(
            r#"<ns0:IMachine_launchVMProcess xmlns:ns0="{}">
                <_this>{}</_this>
                <session>{}</session>
                <name>{}</name>
                <environment></environment>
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
        // 将锁类型字符串转换为对应的枚举值
        let lock_type_value = match lock_type {
            "Shared" => "2",  // LockType_Shared
            "Write" => "1",   // LockType_Write
            _ => "2",         // 默认使用 Shared
        };

        // 尝试使用 _this 作为 session 参数名
        format!(
            r#"<ns0:IMachine_lockMachine xmlns:ns0="{}">
                <_this>{}</_this>
                <_this xmlns="http://www.virtualbox.org/">{}</_this>
                <lockType>{}</lockType>
            </ns0:IMachine_lockMachine>"#,
            VBOX_NS,
            Self::escape_xml(machine_handle),
            Self::escape_xml(session_handle),
            lock_type_value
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

        format!(
            r#"<ns0:IVirtualBox_createMachine xmlns:ns0="{}">
                <_this>{}</_this>
                <settingsFile>{}</settingsFile>
                <name>{}</name>
                <flags>0</flags>
                <params></params>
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

    /// 从 SOAP 响应中提取句柄
    fn extract_handle(response: &str) -> Result<String> {
        // 首先尝试匹配 <returnval>value</returnval>
        if let Some(start) = response.find("<returnval>") {
            if let Some(end) = response.find("</returnval>") {
                // 跳过 "<returnval>" 这个标签（11个字符）
                let handle = &response[start + 11..end];
                let trimmed = handle.trim();
                if !trimmed.is_empty() {
                    return Ok(trimmed.to_string());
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
