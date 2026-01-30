//! 基础模型 trait

use async_trait::async_trait;
use crate::context::Context;
use crate::handle::Handle;
use crate::error::Result;

/// 基础模型 trait
///
/// 所有 VirtualBox 对象模型的公共接口
#[async_trait]
pub trait BaseModel: Send + Sync {
    /// 获取对象句柄
    fn handle(&self) -> &Handle;

    /// 获取上下文
    fn context(&self) -> &Context;

    /// 将模型转换为字典表示
    fn to_dict(&self) -> Result<serde_json::Value>;
}
