# 功能教程

## 截图保存

```rust
use std::fs::File;
use std::io::Write;

fn main() -> vbox_api::Result<()> {
    let vbox = connect("localhost", 18083, "", "")?;
    let machine = vbox.find_machine("my-vm")?;

    // 确保虚拟机正在运行
    if machine.state() == MachineState::Running {
        // 获取截图
        let screenshot = machine.screenshot()?;

        // 保存到文件
        let mut file = File::create("screenshot.png")?;
        file.write_all(&screenshot)?;

        println!("截图已保存");
    }

    vbox.logout()?;
    Ok(())
}
```

## 快照管理

```rust
// 创建快照
let snapshot = machine.take_snapshot(
    "before-update",
    "安装前的备份"
)?;

// 恢复快照
machine.restore_snapshot(&snapshot)?;

// 删除快照
machine.delete_snapshot(&snapshot)?;
```

## 挂载 ISO

```rust
// 方式一：自动挂载 Guest Additions
machine.mount_guest_additions()?;

// 方式二：手动指定 ISO 路径
machine.mount_iso("D:/isos/ubuntu-22.04.iso")?;
```

## 强制解锁会话

当虚拟机会话卡住时：

```rust
// 使用路径强制解锁
machine.force_unlock_session_with_path(
    "C:/Users/Admin/VirtualBox VMs/my-vm/my-vm.vbox"
)?;
```
