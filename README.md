# vbox_api

VirtualBox SOAP API 的 Rust 语言包装库。

## 文档

- [快速入门](docs/quick-start.md)
- [API 参考](docs/api-guide.md)
- [功能教程](docs/tutorials.md)

## 功能

### 已实现功能

#### 连接管理
- ✅ 连接到 VirtualBox WebService
- ✅ 用户登录/登出

#### 虚拟机查询（Read）
- ✅ 列出所有虚拟机
- ✅ 根据名称或 UUID 查找虚拟机
- ✅ 获取虚拟机状态
- ✅ 获取虚拟机详细信息
  - 内存大小
  - CPU 数量
  - VRAM 大小

#### 虚拟机控制
- ✅ 启动虚拟机（headless 模式）
- ✅ 停止虚拟机
- ✅ 暂停虚拟机
- ✅ 恢复虚拟机
- ✅ 保存虚拟机状态
- ✅ 创建快照
- ✅ 恢复快照
- ✅ 删除快照
- ✅ 获取快照列表

#### 虚拟机修改（Update）
- ✅ 设置内存大小
- ✅ 设置 CPU 数量
- ✅ 设置 VRAM 大小

#### 虚拟机管理
- ✅ 注册虚拟机
- ✅ 注销虚拟机
- ✅ 删除虚拟机
- ✅ 克隆虚拟机

#### 存储管理
- ✅ 挂载 Guest Additions ISO
- ✅ 挂载任意 ISO 文件

#### 屏幕功能
- ✅ 虚拟机截图

#### 会话管理
- ✅ 强制解锁虚拟机会话

## 使用示例

```rust
use vbox_api::connect;

fn main() -> vbox_api::Result<()> {
    // 连接到 VirtualBox
    let vbox = connect("localhost", 18083, "", "")?;

    // 列出所有虚拟机
    let machines = vbox.get_machines()?;
    for machine in &machines {
        println!("{} ({:?})", machine.name(), machine.state());
    }

    // 查找虚拟机
    let machine = vbox.find_machine("my-vm")?;

    // 获取虚拟机信息
    println!("内存: {} MB", machine.get_memory_size()?);
    println!("CPU: {}", machine.get_cpu_count()?);

    // 启动虚拟机
    machine.start()?;

    // 停止虚拟机
    machine.stop()?;

    // 登出
    vbox.logout()?;

    Ok(())
}
```

## 运行示例程序

```bash
# 查看虚拟机列表和控制功能
cargo run --bin working_crud

# 测试虚拟机启动和停止
cargo run --bin test_vm_control

# 设置环境变量（可选）
export VBOX_HOST=localhost
export VBOX_PORT=18083
export VBOX_USER=""
export VBOX_PASSWORD=""
```

## 前置要求

1. 安装 VirtualBox
2. 启动 VirtualBox WebService：

```bash
# Windows
VBoxWebSrv.exe -A null -H 0.0.0.0

# Linux
vboxwebsrv --authentication null --host 0.0.0.0
```

## 注意事项

- 虚拟机配置修改需要正确的会话锁定机制
- 建议使用 `VBoxManage` 命令行工具进行复杂的配置操作
- 某些操作（如克隆）需要先创建目标虚拟机

## 许可证

LGPL v3
