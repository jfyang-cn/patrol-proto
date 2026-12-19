use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::commands::ModeKind;

/// 面向应用层与运维的可解释过程反馈。
///
/// 刻意不暴露 `cte`、`cursor`、`applied_offset` 等算法内部诊断字段，
/// 这些诊断信息应走独立日志或遥测通道。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalFeedback {
    /// 状态码（约定由各端统一码表，如 0 表示正常推进）
    pub code: i32,
    /// 关联的目标或路线标识
    pub goal: String,
    /// 当前执行状态（如 `"moving"` / `"waiting"` / `"detouring"` / `"returning"` / `"blocked"`）
    pub status: String,
    /// 当前进度计数（与 `total` 配合；无路线或未开始时可为 0）
    pub cur: i32,
    /// 总进度计数（与 `cur` 配合；下游计算占比前需判零）
    pub total: i32,
    /// 当前生效场景模式（序列化为 `"wide"` / `"default"` / `"narrow"` / `"stair"`）
    pub scene: ModeKind,
    /// 状态成因（如 `"obstacle_ahead"` / `"waiting_timeout"` / `"stair_no_detour"`）
    pub reason: String,
    /// 时间戳字符串（建议统一使用 ISO 8601 / RFC 3339）
    pub timestamp: String,
    /// 人类可读补充说明
    pub message: String,
}

/// 单点/单条路线执行的终态结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalResult {
    /// 结果码（如 0 到达、1 取消、2 阻塞/超时、3 禁绕受阻、4 异常）
    pub code: i32,
    /// 关联的目标或路线标识
    pub goal: String,
    /// 结束原因标识
    pub reason: String,
    /// 时间戳字符串（建议统一使用 ISO 8601 / RFC 3339）
    pub timestamp: String,
    /// 人类可读补充说明
    pub message: String,
}

/// 发布通道错误定义。
#[derive(Debug, Error, Clone, Serialize, Deserialize)]
pub enum PublishError {
    /// 底层传输不可用（如连接断开、节点未就绪）
    #[error("transport unavailable: {0}")]
    TransportUnavailable(String),
    /// 消息序列化或格式转换失败
    #[error("serialization failed: {0}")]
    Serialization(String),
    /// 下游拒绝接收或执行
    #[error("rejected by downstream: {0}")]
    Rejected(String),
}
