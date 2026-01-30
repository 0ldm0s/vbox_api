//! 句柄类型定义

use std::fmt;

/// VirtualBox 对象句柄
///
/// VirtualBox WebService 使用字符串形式的句柄来引用各种对象
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Handle(String);

impl Handle {
    /// 创建新的句柄
    pub fn new(s: String) -> Self {
        Self(s)
    }

    /// 获取句柄的字符串引用
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 检查句柄是否为空
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for Handle {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for Handle {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

impl AsRef<str> for Handle {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
