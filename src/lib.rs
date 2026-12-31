//! `patrol-proto` 跨后端共享契约层。
//!
//! 仅定义消息体、模式枚举与端口 Trait，不绑定具体传输实现（ROS 1 / ROS 2 / Zenoh）
//! 或内部状态机，供 `patrol-rs`、各桥接层及上层 `xrobot` 复用。

pub mod commands;
pub mod messages;
pub mod ports;
pub mod terrain;

pub use commands::{ModeKind, NavigationCommand, NavigationCommandKind};
pub use messages::{GoalFeedback, GoalResult, PublishError};
pub use ports::{
    CmdVelPublisher, ControllerCommandHandler, ControllerEventHandler, ControllerEventPublisher,
    ControllerPublisher, GoalStatusReporter, NavigationHandler, Path, Pose, Twist,
};
pub use terrain::{CloudPublisher, CostMapPublisher, TerrainHandler};
