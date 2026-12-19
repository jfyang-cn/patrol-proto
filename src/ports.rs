use async_trait::async_trait;

use crate::commands::ModeKind;
use crate::messages::{GoalFeedback, GoalResult, PublishError};

/// 占位路径类型：本地联调时替换为 `common::Path`（`traver-common`）。
#[derive(Debug, Clone)]
pub struct Path {
    /// 参考坐标系（如 `"map"`）
    pub frame_id: String,
}

/// 占位位姿类型：本地联调时替换为 `common::Pose`（`traver-common`）。
#[derive(Debug, Clone)]
pub struct Pose {
    /// 参考坐标系（如 `"map"`）
    pub frame_id: String,
}

/// 上层应用（如 `xrobot`）调用 `patrol-rs` 的控制入口。
pub trait NavigationHandler: Send + Sync {
    /// 下发固定路线（路线点位已包含在 `Path` 中）。
    fn set_plan(&self, path: Path);

    /// 下发单点目标。
    fn set_goal(&self, pose: Pose);

    /// 取消指定目标的执行。
    fn cancel(&self, goal_id: String);

    /// 切换运行期模式（具体参数由下游闭环内部消化）。
    fn set_mode(&self, goal_id: String, mode: ModeKind);
}

/// `patrol-rs` 向外发布的契约（面向 Nav2/控制桥接层与上层遥测）。
///
/// 保持最小交互原语：路径下发（`pub_follow_path`）、切模式（`pub_mode`）、
/// 取消（`pub_cancel`）、反馈（`pub_goal_feedback`）与结果（`pub_goal_result`）。
#[async_trait]
pub trait NavigationPublisher: Send + Sync {
    /// 发布裁剪后的前瞻路径（低频抢占 / 续路）。
    async fn pub_follow_path(&self, path: &Path) -> Result<(), PublishError>;

    /// 切换下游导航模式（不暴露图层、偏移、限速等内部参数）。
    async fn pub_mode(
        &self,
        goal: &str,
        mode: ModeKind,
        timestamp: &str,
    ) -> Result<(), PublishError>;

    /// 取消当前下游执行。
    async fn pub_cancel(&self, goal: &str, timestamp: &str) -> Result<(), PublishError>;

    /// 发布可解释的过程反馈。
    async fn pub_goal_feedback(&self, feedback: &GoalFeedback) -> Result<(), PublishError>;

    /// 发布单点/路线执行结果。
    async fn pub_goal_result(&self, result: &GoalResult) -> Result<(), PublishError>;
}
