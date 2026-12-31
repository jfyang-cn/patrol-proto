use async_trait::async_trait;
use common::{CostMap, Timestamp};

use crate::messages::PublishError;

/// 点云发布契约（面向地形处理 / 可视化桥接层）。
#[async_trait]
pub trait CloudPublisher: Send + Sync {
    /// 发布 XYZ 点云
    async fn pub_cloud(
        &self,
        points: &[[f32; 3]],
        frame_id: &str,
        seq: u32,
        ts: Timestamp,
    ) -> Result<(), PublishError>;

    /// 发布带强度的 XYZI 点云
    async fn pub_cloud_xyzi(
        &self,
        points: &[[f32; 4]],
        frame_id: &str,
        seq: u32,
        ts: Timestamp,
    ) -> Result<(), PublishError>;

    /// 发布自定义命名 FLOAT32 字段点云（data 按行优先展平，长度应为点数 * fields.len()）
    async fn pub_cloud_fields(
        &self,
        fields: &[&str],
        data: &[f32],
        frame_id: &str,
        seq: u32,
        ts: Timestamp,
    ) -> Result<(), PublishError>;
}

/// 归一化代价图发布契约。
#[async_trait]
pub trait CostMapPublisher: Send + Sync {
    /// 发布归一化代价图（0.0~1.0 表示自由~致命障碍，NaN 表示未知区域）
    async fn pub_costmap(
        &self,
        costmap: &CostMap,
        frame_id: &str,
        ts: Timestamp,
    ) -> Result<(), PublishError>;
}

/// 地形模块控制入口。
pub trait TerrainHandler: Send + Sync {
    /// 清除地图
    fn clear_map(&self);
}
