use serde::{Deserialize, Serialize};

/// 导航子系统支持的运行模式。
///
/// 具体参数（图层开关、shift level、speed limit、offset 档位、绕障策略）
/// 由下游 Nav2/控制闭环内部消化，不在跨层契约中暴露。
///
/// serde 序列化固定为 `"wide"` / `"default"` / `"narrow"` / `"stair"`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeKind {
    /// 宽距场景
    Wide,
    /// 普通默认场景
    Default,
    /// 窄道场景
    Narrow,
    /// 楼梯场景
    Stair,
}

/// 导航命令类型，用于序列化/传输层的控制指令分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavigationCommandKind {
    /// 切换导航模式（需配合 `mode` 字段）
    SetMode,
    /// 取消当前目标执行
    Cancel,
}

/// 跨层导航命令消息（适用于 Zenoh/JSON 序列化与桥接层转发）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationCommand {
    /// 关联的目标或路线标识，用于串联反馈与结果
    pub goal: String,
    /// 命令类型
    pub kind: NavigationCommandKind,
    /// 目标模式；仅当 `kind == NavigationCommandKind::SetMode` 时有意义
    pub mode: Option<ModeKind>,
    /// 时间戳字符串（建议统一使用 ISO 8601 / RFC 3339）
    pub timestamp: String,
}

impl NavigationCommand {
    /// 构造切换模式命令。
    pub fn set_mode(
        goal: impl Into<String>,
        mode: ModeKind,
        timestamp: impl Into<String>,
    ) -> Self {
        Self {
            goal: goal.into(),
            kind: NavigationCommandKind::SetMode,
            mode: Some(mode),
            timestamp: timestamp.into(),
        }
    }

    /// 构造取消执行命令。
    pub fn cancel(goal: impl Into<String>, timestamp: impl Into<String>) -> Self {
        Self {
            goal: goal.into(),
            kind: NavigationCommandKind::Cancel,
            mode: None,
            timestamp: timestamp.into(),
        }
    }
}
