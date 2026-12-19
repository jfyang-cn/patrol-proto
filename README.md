# patrol-proto

跨后端共享的巡检导航协议契约与端口 Trait（Rust），供 `patrol-rs`、各传输桥接层（ROS 1 / ROS 2 / Zenoh）及上层调度应用（如 `xrobot`）独立复用。

## 设计边界

- **只放契约，不放实现**：包含 `ModeKind`、`NavigationCommand`、`GoalFeedback`、`GoalResult`、`PublishError` 以及 `NavigationHandler` / `NavigationPublisher` trait。
- **保持下游闭环独立**：跨层交互只围绕 **路径（`pub_follow_path`）**、**取消（`pub_cancel`）**、**切模式（`pub_mode`）** 展开；图层开关、shift level、speed limit、offset 档位与绕障策略由 Nav2/控制侧内部消化。
- **反馈可解释优先**：`GoalFeedback` 使用 `cur` / `total` 与 `timestamp: String`，不混入 `cte`、`cursor`、`applied_offset` 等算法内部诊断字段。
- **感知复用外部基础库**：不单独定义 `PerceptionSource`；位姿与地图直接复用 `common`（`traver-common`）中的 `TfBuffer` 与 `costmap`。

## 核心类型与序列化约定

### `ModeKind`

枚举变体序列化为 `snake_case` 字符串：

- `ModeKind::Wide` -> `"wide"`
- `ModeKind::Default` -> `"default"`
- `ModeKind::Narrow` -> `"narrow"`
- `ModeKind::Stair` -> `"stair"`

### 消息体摘要

- `GoalFeedback`：`code`、`goal`、`status`、`cur`、`total`、`scene: ModeKind`、`reason`、`timestamp: String`、`message`
- `GoalResult`：`code`、`goal`、`reason`、`timestamp: String`、`message`
- `NavigationCommand`：`goal`、`kind`（`set_mode` / `cancel`）、`mode: Option<ModeKind>`、`timestamp: String`

## 端口 Trait

- `NavigationHandler`（上层 -> `patrol-rs`）：`set_plan`、`set_goal`、`cancel`、`set_mode`
- `NavigationPublisher`（`patrol-rs` -> 下游/上层）：`pub_follow_path`、`pub_mode`、`pub_cancel`、`pub_goal_feedback`、`pub_goal_result`

## 本地联调与接入方式

开发期建议通过本地 `path` 依赖联调，避免频繁改协议推两次仓库：

```toml
[dependencies]
patrol-proto = { path = "../patrol-proto" }
```

协议冻结并打 tag 后，可切换为 Git 依赖：

```toml
[dependencies]
patrol-proto = { git = "https://github.com/jfyang-cn/patrol-proto.git", tag = "v0.1.0" }
```

> 说明：`src/ports.rs` 中的 `Path` / `Pose` 目前为占位类型，联调接入 `traver-common` 时替换为对应的 `common::{Path, Pose}`。
