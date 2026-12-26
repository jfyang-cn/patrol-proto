use async_trait::async_trait;
pub use common::{Path, Pose, Twist};

use crate::commands::ModeKind;
use crate::messages::{GoalFeedback, GoalResult, PublishError};

// ==================== 上游（xrobot / 业务层） ====================

/// 上游 -> `patrol-rs`：接收控制命令。
pub trait NavigationHandler: Send + Sync {
    /// 处理上游节点下发的固定路线（路线点位已包含在 `Path` 中）。
    fn set_plan(&self, path: Path);

    /// 处理上游节点下发的单点目标。
    fn set_goal(&self, pose: Pose);

    /// 处理上游节点的取消指定目标执行请求。
    fn cancel(&self, goal_id: String);

    /// 处理上游节点的运行期模式切换（具体参数由下游闭环内部消化）。
    fn set_mode(&self, goal_id: String, mode: ModeKind);
}

/// `patrol-rs` -> 上游：上报过程反馈、执行结果与当前下发路径回显。
#[async_trait]
pub trait GoalStatusReporter: Send + Sync {
    /// 向上游节点回显当前下发给控制器的前瞻路径。
    async fn pub_follow_path(&self, path: &Path) -> Result<(), PublishError>;

    /// 向上游节点发布可解释的过程反馈。
    async fn pub_goal_feedback(&self, feedback: &GoalFeedback) -> Result<(), PublishError>;

    /// 向上游节点发布单点/路线执行结果。
    async fn pub_goal_result(&self, result: &GoalResult) -> Result<(), PublishError>;
}

// ==================== 下游（Nav2 / 控制器桥接层） ====================

/// 下游 -> `patrol-rs`：接收控制器执行回报。
pub trait ControllerEventHandler: Send + Sync {
    /// 处理下游节点返回的执行结果。
    fn handle_result(&self, result: GoalResult);

    /// 处理下游节点返回的过程反馈。
    fn handle_feedback(&self, feedback: GoalFeedback);
}

/// `patrol-rs` -> 下游：下发控制指令与心跳。
#[async_trait]
pub trait ControllerPublisher: Send + Sync {
    /// 向下游节点发布裁剪后的前瞻路径（低频抢占 / 续路）。
    async fn pub_path(&self, path: &Path) -> Result<(), PublishError>;

    /// 向下游控制器发布单点目标。
    async fn pub_goal(&self, pose: &Pose) -> Result<(), PublishError>;

    /// 向下游节点发送切换下游导航模式（不暴露图层、偏移、限速等内部参数）。
    async fn pub_mode(
        &self,
        goal: &str,
        mode: ModeKind,
        timestamp: &str,
    ) -> Result<(), PublishError>;

    /// 向下游节点发送 10Hz 心跳，否则控制器会拒绝执行导航。
    async fn pub_tick(&self) -> Result<(), PublishError>;

    /// 向下游节点发布取消当前下游执行。
    async fn pub_cancel(&self, goal: &str, timestamp: &str) -> Result<(), PublishError>;
}

// ==================== 控制器侧镜像契约（mppi-rs / 桥接层） ====================

/// 上游（`patrol-rs`）-> 控制器（`mppi-rs`）：接收控制指令与心跳。
pub trait ControllerCommandHandler: Send + Sync {
    /// 接收裁剪后的前瞻路径。
    fn on_path(&self, path: Path);

    /// 接收上游下发的单点目标。
    fn on_goal(&self, pose: Pose);

    /// 接收下游导航模式切换（`mppi-rs` v1 可先忽略）。
    fn on_mode(&self, goal: String, mode: ModeKind);

    /// 接收 10Hz 心跳。
    fn on_tick(&self);

    /// 接收取消指定目标执行请求。
    fn on_cancel(&self, goal: String);
}

/// 控制器（`mppi-rs`）-> 上游（`patrol-rs`）：上报执行反馈与结果。
#[async_trait]
pub trait ControllerEventPublisher: Send + Sync {
    /// 向上游发布过程反馈。
    async fn pub_feedback(&self, feedback: &GoalFeedback) -> Result<(), PublishError>;

    /// 向上游发布执行结果。
    async fn pub_result(&self, result: &GoalResult) -> Result<(), PublishError>;
}

// ==================== 控制器 -> 底盘（mppi-rs 等本地控制回路） ====================

/// `mppi-rs` -> 底盘：发布速度指令（cmd_vel / Twist）。
pub trait CmdVelPublisher: Send + Sync {
    /// 发送速度指令（高频控制回路使用同步接口，避免 async_trait 装箱开销）。
    fn pub_cmd_vel(&self, cmd: &Twist) -> Result<(), PublishError>;
}
EOF