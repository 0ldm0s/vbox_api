//! VirtualBox 常量枚举定义

/// 访问模式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    /// 只读
    ReadOnly = 1,
    /// 读写
    ReadWrite = 2,
}

/// 介质设备类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediumDeviceType {
    /// 空
    Null = 0,
    /// 软盘
    Floppy = 1,
    /// DVD/CD
    Dvd = 2,
    /// 硬盘
    HardDisk = 3,
    /// 网络
    Network = 4,
}

/// 虚拟机状态枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineState {
    /// 已停止
    Stopped = 1,
    /// 已保存
    Saved = 2,
    /// 已传送
    Teleported = 3,
    /// 实时快照中
    LiveSnapshotting = 4,
    /// 启动中
    Starting = 5,
    /// 停止中
    Stopping = 6,
    /// 保存中
    Saving = 7,
    /// 恢复中
    Restoring = 8,
    /// 传送入
    TeleportingIn = 9,
    /// 传出
    TeleportingOut = 10,
    /// 在线快照中
    OnlineSnapshotting = 11,
    /// 删除中
    Deleting = 12,
    /// 设置中
    SettingUp = 13,
    /// 快照中
    Snapshotting = 14,
    /// 运行中
    Running = 15,
    /// 已关机
    PoweredOff = 16,
    /// 异常终止
    Aborted = 17,
}
