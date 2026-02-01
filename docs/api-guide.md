# API 参考

## 连接管理

### connect

```rust
pub fn connect(
    host: &str,
    port: u16,
    username: &str,
    password: &str
) -> Result<VirtualBox>
```

连接到 VirtualBox WebService。

## VirtualBox 模型

### get_machines

```rust
fn get_machines(&self) -> Result<Vec<Machine>>
```

获取所有虚拟机列表。

### find_machine

```rust
fn find_machine(&self, name_or_id: &str) -> Result<Machine>
```

根据名称或 UUID 查找虚拟机。

## Machine 模型

### 生命周期控制

| 方法 | 功能 |
|------|------|
| `start()` | 启动虚拟机（headless 模式） |
| `stop()` | 停止虚拟机 |
| `pause()` | 暂停虚拟机 |
| `resume()` | 恢复虚拟机 |
| `save_state()` | 保存虚拟机状态 |
| `delete()` | 删除虚拟机 |

### 快照管理

| 方法 | 功能 |
|------|------|
| `take_snapshot(name, desc)` | 创建快照 |
| `restore_snapshot(snapshot)` | 恢复快照 |
| `delete_snapshot(snapshot)` | 删除快照 |
| `get_snapshots()` | 获取快照列表 |

### 硬件配置

| 方法 | 功能 |
|------|------|
| `get_memory_size()` | 获取内存大小（MB） |
| `set_memory_size(size)` | 设置内存大小 |
| `get_cpu_count()` | 获取 CPU 数量 |
| `set_cpu_count(count)` | 设置 CPU 数量 |
| `get_vram_size()` | 获取 VRAM 大小 |
| `set_vram_size(size)` | 设置 VRAM 大小 |

### 截图功能

```rust
// 获取 PNG 格式截图
let screenshot = machine.screenshot()?;

// 获取缩放后的截图
let scaled = machine.screenshot_scaled(800, 600)?;

// 获取屏幕分辨率
let (width, height) = machine.screen_resolution()?;
```

### ISO 挂载

```rust
// 挂载 Guest Additions
machine.mount_guest_additions()?;

// 挂载任意 ISO
machine.mount_iso("/path/to/image.iso")?;
```

### 会话锁定

```rust
// 强制解锁会话（当会话卡住时使用）
machine.force_unlock_session()?;
```
