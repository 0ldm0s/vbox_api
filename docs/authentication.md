# VirtualBox WebService 认证配置

## 问题描述

默认情况下，VirtualBox WebService 启用认证，需要使用 VBoxAuth 库进行身份验证。在开发和测试环境中，这可能会带来不便。

## 解决方案：禁用认证

### 设置方法

使用 VBoxManage 命令将 WebService 认证库设置为 `null`：

```bash
VBoxManage setproperty websrvauthlibrary null
```

> **注意**：直接修改配置文件 `VirtualBox.xml` 的方法通常不会生效，请使用上述命令。

### 验证配置

检查配置是否成功：

```bash
VBoxManage getproperty websrvauthlibrary
```

应该输出：
```
WebService auth library: null
```

## 重新启动 WebService

修改配置后，需要重启 VirtualBox WebService：

### Windows
```bash
taskkill /F /IM VBoxWebSrv.exe
VBoxWebSrv.exe
```

### Linux
```bash
pkill vboxwebsrv
vboxwebsrv
```

## 使用方法

配置为 `null` 后，可以使用任意用户名和空密码登录：

### Rust
```rust
use vbox_api::connect;

// 用户名可以是任意值，密码为空
let vbox = connect("localhost", 18083, "any_user", "")?;
```

### Python (zeep)
```python
from zeep import Client

client = Client('http://localhost:18083/?wsdl')
service = client.create_service(
    '{http://www.virtualbox.org/}vboxBinding',
    'http://localhost:18083'
)

# 用户名可以是任意值，密码为空
vbox_handle = service.logon(username='', password='')
```

## 安全注意事项

⚠️ **警告**：禁用认证仅适用于开发和测试环境！

在生产环境中，请务必启用认证。可以配置以下认证库：
- `VBoxAuth`：默认认证
- `VBoxAuthSimple`：简单密码认证

### 恢复默认认证

```bash
VBoxManage setproperty websrvauthlibrary VBoxAuth
```

## 常见问题

### Q: 登录时仍然提示认证失败
A: 确保 WebService 已重启，并且配置文件修改正确。

### Q: 如何为特定用户设置密码？
A: 使用 `VBoxAuthSimple` 并设置密码哈希：
```bash
VBoxManage setproperty websrvauthlibrary VBoxAuthSimple
VBoxManage extpack install "Oracle VM VirtualBox Extension Pack"
VBoxManage setextradata global "VBoxAuthSimple/users/<用户名>" "密码的MD5哈希"
```
