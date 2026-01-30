//! 会话模型

use crate::context::Context;
use crate::handle::Handle;
use crate::error::{Result, VboxError};
use crate::models::base::BaseModel;

/// 会话模型
///
/// 用于管理虚拟机会话的锁定和操作
pub struct Session {
    /// 上下文
    ctx: Context,
    /// 会话句柄
    handle: Handle,
}

impl Session {
    /// 创建新的会话实例
    pub fn new(ctx: Context, handle: Handle) -> Self {
        Self { ctx, handle }
    }

    /// 关闭会话
    pub fn close(&self) -> Result<()> {
        // TODO: 实现关闭会话逻辑
        Err(VboxError::InvalidInput("暂未实现".to_string()))
    }
}

impl BaseModel for Session {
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
