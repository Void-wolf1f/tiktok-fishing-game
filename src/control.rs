//! Central live-control state: 16 concurrent fishing slots, session clocks and event buffs.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_SLOTS: usize = 16;
pub const DEFAULT_SESSION_MS: u64 = 100_000;
pub const BASE_CAST_MS: u64 = 5_000;
pub const MAX_SPEED: f64 = 100.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffSpec {
    #[serde(default = "one")] pub speed_multiplier: f64,
    #[serde(default = "one")] pub fish_chance_multiplier: f64,
    #[serde(default = "one")] pub weight_chance_multiplier: f64,
    #[serde(default = "default_duration")] pub duration_ms: u64,
}
fn one() -> f64 { 1.0 }
fn default_duration() -> u64 { 10_000 }
impl Default for BuffSpec {
    fn default() -> Self { Self { speed_multiplier: 1.0, fish_chance_multiplier: 1.0, weight_chance_multiplier: 1.0, duration_ms: default_duration() } }
}
impl BuffSpec {
    fn sanitized(mut self) -> Self {
        self.speed_multiplier = finite_clamp(self.speed_multiplier, 1.0, MAX_SPEED);
        self.fish_chance_multiplier = finite_clamp(self.fish_chance_multiplier, 0.0, 100.0);
        self.weight_chance_multiplier = finite_clamp(self.weight_chance_multiplier, 0.0, 100.0);
        self.duration_ms = self.duration_ms.clamp(1, 86_400_000);
        self
    }
}
fn finite_clamp(v: f64, min: f64, max: f64) -> f64 { if v.is_finite() { v.clamp(min, max) } else { min } }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlSettings {
    pub session_ms: u64,
    pub cast_ms: u64,
    pub max_slots: usize,
    /// Trigger keys: gift:<gift_id>, likes:<threshold>, follow, share, manual.
    pub triggers: BTreeMap<String, BuffSpec>,
}
impl Default for ControlSettings {
    fn default() -> Self {
        let mut triggers = BTreeMap::new();
        triggers.insert("follow".into(), BuffSpec { duration_ms: 15_000, fish_chance_multiplier: 1.1, ..BuffSpec::default() });
        triggers.insert("share".into(), BuffSpec { duration_ms: 20_000, fish_chance_multiplier: 1.2, ..BuffSpec::default() });
        triggers.insert("likes:1000".into(), BuffSpec { duration_ms: 30_000, fish_chance_multiplier: 1.25, ..BuffSpec::default() });
        Self { session_ms: DEFAULT_SESSION_MS, cast_ms: BASE_CAST_MS, max_slots: MAX_SLOTS, triggers }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBuff { pub source: String, pub remaining_ms: u64, pub spec: BuffSpec }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSession {
    pub player_id: String,
    pub display_name: String,
    pub remaining_ms: u64,
    pub casts_completed: u64,
    pub buffs: Vec<ActiveBuff>,
    pub likes: u64,
    pub follows: u64,
    pub shares: u64,
    pub gift_units: u64,
    #[serde(skip)] cast_accumulator_ms: f64,
}
impl PlayerSession {
    fn new(player_id: String, display_name: String, duration: u64) -> Self {
        Self { player_id, display_name, remaining_ms: duration, casts_completed: 0, buffs: vec![], likes: 0, follows: 0, shares: 0, gift_units: 0, cast_accumulator_ms: 0.0 }
    }
    pub fn speed_multiplier(&self) -> f64 {
        self.buffs.iter().fold(1.0, |v, b| v * b.spec.speed_multiplier).clamp(1.0, MAX_SPEED)
    }
    pub fn fish_chance_multiplier(&self) -> f64 {
        self.buffs.iter().fold(1.0, |v, b| v * b.spec.fish_chance_multiplier).clamp(0.0, 10_000.0)
    }
    pub fn weight_chance_multiplier(&self) -> f64 {
        self.buffs.iter().fold(1.0, |v, b| v * b.spec.weight_chance_multiplier).clamp(0.0, 10_000.0)
    }
    pub fn cast_interval_ms(&self, base_ms: u64) -> f64 { base_ms.max(1) as f64 / self.speed_multiplier() }
    fn grant(&mut self, source: String, spec: BuffSpec) {
        self.buffs.push(ActiveBuff { source, remaining_ms: spec.duration_ms, spec });
    }
    fn advance(&mut self, elapsed: u64, base_cast_ms: u64) {
        let active = elapsed.min(self.remaining_ms);
        let speed = self.speed_multiplier();
        self.cast_accumulator_ms += active as f64;
        let interval = (base_cast_ms.max(1) as f64 / speed).max(10.0);
        let casts = (self.cast_accumulator_ms / interval).floor() as u64;
        self.cast_accumulator_ms -= casts as f64 * interval;
        self.casts_completed = self.casts_completed.saturating_add(casts);
        self.remaining_ms -= active;
        for buff in &mut self.buffs { buff.remaining_ms = buff.remaining_ms.saturating_sub(active); }
        self.buffs.retain(|b| b.remaining_ms > 0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlState {
    pub settings: ControlSettings,
    pub sessions: Vec<PlayerSession>,
    pub total_events: u64,
    pub rejected_joins: u64,
}
impl Default for ControlState {
    fn default() -> Self { Self { settings: ControlSettings::default(), sessions: vec![], total_events: 0, rejected_joins: 0 } }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LiveEvent {
    Join { player_id: String, display_name: String },
    Leave { player_id: String },
    Gift { player_id: String, gift_id: String, units: u64 },
    Like { player_id: String, total_likes: u64 },
    Follow { player_id: String },
    Share { player_id: String },
    ManualBuff { player_id: String, buff: BuffSpec },
}
impl ControlState {
    pub fn apply_settings(&mut self, mut settings: ControlSettings) {
        settings.session_ms = settings.session_ms.clamp(1_000, 3_600_000);
        settings.cast_ms = settings.cast_ms.clamp(50, 60_000);
        settings.max_slots = settings.max_slots.clamp(1, MAX_SLOTS);
        settings.triggers = settings.triggers.into_iter().map(|(k,v)| (k, v.sanitized())).collect();
        self.settings = settings;
        self.sessions.truncate(self.settings.max_slots);
    }
    pub fn apply_event(&mut self, event: LiveEvent) {
        self.total_events = self.total_events.saturating_add(1);
        match event {
            LiveEvent::Join { player_id, display_name } => {
                if self.sessions.iter().any(|p| p.player_id == player_id) { return; }
                if self.sessions.len() >= self.settings.max_slots { self.rejected_joins += 1; return; }
                self.sessions.push(PlayerSession::new(player_id, display_name, self.settings.session_ms));
            }
            LiveEvent::Leave { player_id } => self.sessions.retain(|p| p.player_id != player_id),
            LiveEvent::Gift { player_id, gift_id, units } => {
                if let Some(p) = self.sessions.iter_mut().find(|p| p.player_id == player_id) {
                    p.gift_units = p.gift_units.saturating_add(units);
                    let key = format!("gift:{gift_id}");
                    if let Some(spec) = self.settings.triggers.get(&key).cloned() { p.grant(key, spec); }
                }
            }
            LiveEvent::Like { player_id, total_likes } => {
                if let Some(p) = self.sessions.iter_mut().find(|p| p.player_id == player_id) {
                    let old = p.likes; p.likes = p.likes.max(total_likes);
                    for (key, spec) in &self.settings.triggers {
                        if let Some(threshold) = key.strip_prefix("likes:").and_then(|v| v.parse::<u64>().ok()) {
                            if old < threshold && p.likes >= threshold { p.grant(key.clone(), spec.clone()); }
                        }
                    }
                }
            }
            LiveEvent::Follow { player_id } => self.trigger_player(&player_id, "follow"),
            LiveEvent::Share { player_id } => self.trigger_player(&player_id, "share"),
            LiveEvent::ManualBuff { player_id, buff } => {
                if let Some(p) = self.sessions.iter_mut().find(|p| p.player_id == player_id) { p.grant("manual".into(), buff.sanitized()); }
            }
        }
    }
    fn trigger_player(&mut self, id: &str, key: &str) {
        if let (Some(p), Some(spec)) = (self.sessions.iter_mut().find(|p| p.player_id == id), self.settings.triggers.get(key).cloned()) { p.grant(key.into(), spec); }
    }
    pub fn advance_time(&mut self, elapsed_ms: u64) {
        for p in &mut self.sessions { p.advance(elapsed_ms, self.settings.cast_ms); }
        self.sessions.retain(|p| p.remaining_ms > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sixteen_slots_are_enforced() {
        let mut s=ControlState::default();
        for i in 0..17 { s.apply_event(LiveEvent::Join{player_id:i.to_string(),display_name:i.to_string()}); }
        assert_eq!(s.sessions.len(),16); assert_eq!(s.rejected_joins,1);
    }
    #[test] fn default_session_allows_twenty_base_casts() {
        let mut s=ControlState::default();
        s.apply_event(LiveEvent::Join{player_id:"p".into(),display_name:"P".into()});
        s.advance_time(100_000);
        assert_eq!(s.sessions.len(),0);
    }
    #[test] fn base_session_completes_twenty_cast_intervals_in_one_hundred_seconds() {\n        let mut p=PlayerSession::new("p".into(),"P".into(),100_000);\n        p.advance(100_000,5_000);\n        assert_eq!(p.casts_completed,20);\n        assert_eq!(p.remaining_ms,0);\n    }\n    #[test] fn speed_is_capped_at_one_hundred() {
        let mut p=PlayerSession::new("p".into(),"P".into(),100_000);
        p.grant("test".into(),BuffSpec{speed_multiplier:999.0,..BuffSpec::default()});
        assert_eq!(p.speed_multiplier(),100.0);
        assert_eq!(p.cast_interval_ms(5_000),50.0);
    }
    #[test] fn follow_and_gift_triggers_grant_buffs() {
        let mut s=ControlState::default();
        s.apply_event(LiveEvent::Join{player_id:"p".into(),display_name:"P".into()});
        s.apply_event(LiveEvent::Follow{player_id:"p".into()});
        s.apply_event(LiveEvent::Gift{player_id:"p".into(),gift_id:"rose".into(),units:2});
        assert_eq!(s.sessions[0].gift_units,2);
        assert_eq!(s.sessions[0].buffs.len(),1); // follow configured; rose requires admin mapping
    }
}
