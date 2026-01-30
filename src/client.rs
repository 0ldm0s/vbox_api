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

        // 解析响应获取 VirtualBox 句柄
        let handle = Self::extract_handle(&response)?;
        Ok(handle)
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

        if !response.status().is_success() {
            return Err(VboxError::SoapRequestFailed(response.status().to_string()));
        }

        Ok(response.text()?)
    }

    /// 构造 SOAP 信封
    ///
    /// # 参数
    /// - `body`: 请求体内容
    fn build_envelope(body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<soapenv:Envelope xmlns:soapenv="{}" xmlns:vbox="{}">
    <soapenv:Header/>
    <soapenv:Body>{}</soapenv:Body>
</soapenv:Envelope>"#,
            SOAP_NS, VBOX_NS, body
        )
    }

    /// 构造登录请求
    ///
    /// # 参数
    /// - `username`: 用户名
    /// - `password`: 密码
    fn build_logon_request(username: &str, password: &str) -> String {
        format!(
            r#"<vbox:IWebsessionManager_logon>
                <vbox:username>{}</vbox:username>
                <vbox:password>{}</vbox:password>
            </vbox:IWebsessionManager_logon>"#,
            Self::escape_xml(username),
            Self::escape_xml(password)
        )
    }

    /// 构造登出请求
    ///
    /// # 参数
    /// - `handle`: VirtualBox 对象句柄
    fn build_logoff_request(handle: &str) -> String {
        format!(
            r#"<vbox:IWebsessionManager_logoff>
                <vbox:ref>{}</vbox:ref>
            </vbox:IWebsessionManager_logoff>"#,
            Self::escape_xml(handle)
        )
    }

    /// 从 SOAP 响应中提取句柄
    ///
    /// # 参数
    /// - `response`: SOAP 响应 XML
    fn extract_handle(response: &str) -> Result<String> {
        // 简化解析：查找 returnval 标签
        if let Some(start) = response.find("<returnval>") {
            if let Some(end) = response.find("</returnval>") {
                let handle = &response[start + 10..end];
                return Ok(handle.trim().to_string());
            }
        }
        Err(VboxError::SoapRequestFailed(
            "无法从响应中提取句柄".to_string(),
        ))
    }

    /// XML 转义
    ///
    /// # 参数
    /// - `s`: 需要转义的字符串
    fn escape_xml(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }
}
