//! 密钥轮换调度

use crate::{Error, Result};
use crate::key_rotation::{KeyId, KeyVersion};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// 轮换结果
#[derive(Debug, Clone)]
pub struct RotationResult {
    /// 密钥 ID
    pub key_id: KeyId,
    /// 旧版本
    pub old_version: KeyVersion,
    /// 新版本
    pub new_version: KeyVersion,
    /// 轮换时间
    pub rotated_at: DateTime<Utc>,
}

/// 轮换计划
#[derive(Debug, Clone)]
pub struct RotationPlan {
    /// 密钥 ID
    pub key_id: KeyId,
    /// 计划轮换时间
    pub scheduled_time: DateTime<Utc>,
    /// 是否自动执行
    pub auto_execute: bool,
}

/// 轮换调度器
pub struct RotationScheduler {
    /// 默认轮换周期 (天)
    default_period_days: u32,
    /// 轮换计划
    plans: HashMap<KeyId, RotationPlan>,
    /// 轮换历史
    history: HashMap<KeyId, Vec<RotationResult>>,
}

impl RotationScheduler {
    /// 创建轮换调度器
    pub fn new(default_period_days: u32) -> Self {
        Self {
            default_period_days,
            plans: HashMap::new(),
            history: HashMap::new(),
        }
    }

    /// 设置密钥轮换计划
    pub fn schedule_rotation(&mut self, key_id: KeyId, scheduled_time: DateTime<Utc>) {
        self.plans.insert(key_id.clone(), RotationPlan {
            key_id,
            scheduled_time,
            auto_execute: true,
        });
    }

    /// 设置轮换周期
    pub fn schedule_with_period(&mut self, key_id: KeyId, period_days: u32) {
        let scheduled_time = Utc::now() + chrono::Duration::days(period_days as i64);
        self.schedule_rotation(key_id, scheduled_time);
    }

    /// 获取轮换计划
    pub fn get_plan(&self, key_id: &KeyId) -> Option<&RotationPlan> {
        self.plans.get(key_id)
    }

    /// 取消轮换计划
    pub fn cancel_plan(&mut self, key_id: &KeyId) {
        self.plans.remove(key_id);
    }

    /// 检查需要立即轮换的密钥
    pub fn check_immediate_rotations(&self) -> Vec<KeyId> {
        let now = Utc::now();
        self.plans.iter()
            .filter(|(_, plan)| plan.scheduled_time <= now && plan.auto_execute)
            .map(|(key_id, _)| key_id.clone())
            .collect()
    }

    /// 记录轮换结果
    pub fn record_rotation(&mut self, result: RotationResult) {
        self.history.entry(result.key_id.clone())
            .or_insert_with(Vec::new)
            .push(result);
    }

    /// 获取轮换历史
    pub fn get_history(&self, key_id: &KeyId) -> Option<&Vec<RotationResult>> {
        self.history.get(key_id)
    }

    /// 计算下次轮换时间
    pub fn calculate_next_rotation(&self, last_rotation: Option<DateTime<Utc>>, period_days: u32) -> DateTime<Utc> {
        let base = last_rotation.unwrap_or_else(Utc::now);
        base + chrono::Duration::days(period_days as i64)
    }

    /// 获取默认轮换周期
    pub fn default_period(&self) -> u32 {
        self.default_period_days
    }

    /// 更新轮换计划时间
    pub fn update_plan_time(&mut self, key_id: &KeyId, new_time: DateTime<Utc>) -> Result<()> {
        if let Some(plan) = self.plans.get_mut(key_id) {
            plan.scheduled_time = new_time;
            Ok(())
        } else {
            Err(Error::KeyRetrieval(format!("No rotation plan for key {}", key_id)))
        }
    }

    /// 获取所有计划
    pub fn all_plans(&self) -> &HashMap<KeyId, RotationPlan> {
        &self.plans
    }

    /// 清除过期计划
    pub fn clear_expired_plans(&mut self) {
        let now = Utc::now();
        self.plans.retain(|_, plan| plan.scheduled_time > now);
    }
}

impl Default for RotationScheduler {
    fn default() -> Self {
        Self::new(90)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_rotation() {
        let mut scheduler = RotationScheduler::new(90);
        let scheduled_time = Utc::now() + chrono::Duration::days(30);

        scheduler.schedule_rotation("key-001".to_string(), scheduled_time);

        let plan = scheduler.get_plan(&"key-001".to_string()).unwrap();
        assert_eq!(plan.scheduled_time, scheduled_time);
    }

    #[test]
    fn test_schedule_with_period() {
        let mut scheduler = RotationScheduler::new(90);

        scheduler.schedule_with_period("key-001".to_string(), 30);

        let plan = scheduler.get_plan(&"key-001".to_string()).unwrap();
        assert!(plan.scheduled_time > Utc::now());
    }

    #[test]
    fn test_record_rotation() {
        let mut scheduler = RotationScheduler::new(90);

        let result = RotationResult {
            key_id: "key-001".to_string(),
            old_version: 1,
            new_version: 2,
            rotated_at: Utc::now(),
        };

        scheduler.record_rotation(result);

        let history = scheduler.get_history(&"key-001".to_string()).unwrap();
        assert_eq!(history.len(), 1);
    }

    #[test]
    fn test_check_immediate_rotations() {
        let mut scheduler = RotationScheduler::new(90);

        // 设置一个已过期的时间
        let past_time = Utc::now() - chrono::Duration::hours(1);
        scheduler.schedule_rotation("key-001".to_string(), past_time);

        let immediate = scheduler.check_immediate_rotations();
        assert!(immediate.contains(&"key-001".to_string()));
    }
}