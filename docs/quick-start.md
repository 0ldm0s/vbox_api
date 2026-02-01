# 快速入门

## 环境准备

1. 安装 [VirtualBox](https://www.virtualbox.org/)
2. 启动 WebService：
   ```bash
   # Windows
   VBoxWebSrv.exe -A null -H 0.0.0.0

   # Linux
   vboxwebsrv --authentication null --host 0.0.0.0
   ```

## 安装依赖

```bash
cargo add vbox_api
```

## 基础用法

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

    // 启动虚拟机
    machine.start()?;

    // 停止虚拟机
    machine.stop()?;

    // 登出
    vbox.logout()?;

    Ok(())
}
```
