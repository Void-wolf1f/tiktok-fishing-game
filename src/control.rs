//! Live control state.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const MAX_SLOTS: usize = 16;
pub const DEFAULT_SESSION_MS: u64 = 100_000;
pub const BASE_CAST_MS: u64 = 5_000;
pub const MAX_SPEED: f64 = 100.0;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffSpec { #[serde(default="one")] pub speed_multiplier:f64, #[serde(default="one")] pub fish_chance_multiplier:f64, #[serde(default="one")] pub weight_chance_multiplier:f64, #[serde(default="default_duration")] pub duration_ms:u64 }
fn one()->f64{1.0} fn default_duration()->u64{10_000}
impl Default for BuffSpec { fn default()->Self{Self{speed_multiplier:1.0,fish_chance_multiplier:1.0,weight_chance_multiplier:1.0,duration_ms:default_duration()}} }
impl BuffSpec { fn sanitized(mut self)->Self{self.speed_multiplier=clamp(self.speed_multiplier,1.0,MAX_SPEED);self.fish_chance_multiplier=clamp(self.fish_chance_multiplier,0.0,100.0);self.weight_chance_multiplier=clamp(self.weight_chance_multiplier,0.0,100.0);self.duration_ms=self.duration_ms.clamp(1,86_400_000);self} }
fn clamp(v:f64,min:f64,max:f64)->f64{if v.is_finite(){v.clamp(min,max)}else{min}}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct GiftRule{pub id:String,#[serde(default)]pub name:String,#[serde(default)]pub diamond_count:u64,#[serde(default)]pub image_url:String,#[serde(default="yes")]pub enabled:bool,#[serde(default="individual")]pub scope:String,#[serde(default)]pub buff:BuffSpec}
fn yes()->bool{true} fn individual()->String{"individual".into()}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct GiftCatalogItem{pub id:String,#[serde(default)]pub name:String,#[serde(default)]pub diamond_count:u64,#[serde(default)]pub image_url:String}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct ControlSettings{pub session_ms:u64,pub cast_ms:u64,pub max_slots:usize,#[serde(default)]pub triggers:BTreeMap<String,BuffSpec>,#[serde(default)]pub gifts:BTreeMap<String,GiftRule>,#[serde(default="default_skills")]pub skills:BTreeMap<String,BuffSpec>}
fn default_skills()->BTreeMap<String,BuffSpec>{let mut m=BTreeMap::new();m.insert("speed".into(),BuffSpec{speed_multiplier:2.0,..BuffSpec::default()});m.insert("fish_chance".into(),BuffSpec{fish_chance_multiplier:2.0,..BuffSpec::default()});m.insert("weight_chance".into(),BuffSpec{weight_chance_multiplier:2.0,..BuffSpec::default()});m.insert("lucky_combo".into(),BuffSpec{speed_multiplier:2.0,fish_chance_multiplier:2.0,weight_chance_multiplier:2.0,..BuffSpec::default()});m}
impl Default for ControlSettings{fn default()->Self{let mut triggers=BTreeMap::new();triggers.insert("follow".into(),BuffSpec{duration_ms:15_000,fish_chance_multiplier:1.1,..BuffSpec::default()});triggers.insert("share".into(),BuffSpec{duration_ms:20_000,fish_chance_multiplier:1.2,..BuffSpec::default()});triggers.insert("likes:1000".into(),BuffSpec{duration_ms:30_000,fish_chance_multiplier:1.25,..BuffSpec::default()});Self{session_ms:DEFAULT_SESSION_MS,cast_ms:BASE_CAST_MS,max_slots:MAX_SLOTS,triggers,gifts:BTreeMap::new(),skills:default_skills()}}}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct ActiveBuff{pub source:String,pub remaining_ms:u64,pub spec:BuffSpec}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct PlayerSession{pub player_id:String,pub display_name:String,pub remaining_ms:u64,pub casts_completed:u64,pub buffs:Vec<ActiveBuff>,pub likes:u64,pub follows:u64,pub shares:u64,pub gift_units:u64,#[serde(skip)] cast_accumulator_ms:f64}
impl PlayerSession{
fn new(player_id:String,display_name:String,duration:u64)->Self{Self{player_id,display_name,remaining_ms:duration,casts_completed:0,buffs:vec![],likes:0,follows:0,shares:0,gift_units:0,cast_accumulator_ms:0.0}}
pub fn speed_multiplier(&self)->f64{self.buffs.iter().fold(1.0,|v,b|v*b.spec.speed_multiplier).clamp(1.0,MAX_SPEED)}
pub fn fish_chance_multiplier(&self)->f64{self.buffs.iter().fold(1.0,|v,b|v*b.spec.fish_chance_multiplier).clamp(0.0,10_000.0)}
pub fn weight_chance_multiplier(&self)->f64{self.buffs.iter().fold(1.0,|v,b|v*b.spec.weight_chance_multiplier).clamp(0.0,10_000.0)}
pub fn cast_interval_ms(&self,base:u64)->f64{base.max(1) as f64/self.speed_multiplier()}
fn grant(&mut self,source:String,spec:BuffSpec){self.buffs.push(ActiveBuff{source,remaining_ms:spec.duration_ms,spec});}
fn advance(&mut self,elapsed:u64,base:u64){let active=elapsed.min(self.remaining_ms);self.cast_accumulator_ms+=active as f64;let interval=(base.max(1) as f64/self.speed_multiplier()).max(10.0);let casts=(self.cast_accumulator_ms/interval).floor() as u64;self.cast_accumulator_ms-=casts as f64*interval;self.casts_completed=self.casts_completed.saturating_add(casts);self.remaining_ms-=active;for b in &mut self.buffs{b.remaining_ms=b.remaining_ms.saturating_sub(active);}self.buffs.retain(|b|b.remaining_ms>0);}
}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct ControlState{pub settings:ControlSettings,pub sessions:Vec<PlayerSession>,pub total_events:u64,pub rejected_joins:u64,pub room_likes:u64,pub total_gift_units:u64,pub total_follows:u64,pub total_shares:u64,pub paused:bool,pub last_event:String}
impl Default for ControlState{fn default()->Self{Self{settings:ControlSettings::default(),sessions:vec![],total_events:0,rejected_joins:0,room_likes:0,total_gift_units:0,total_follows:0,total_shares:0,paused:false,last_event:"Belum ada event".into()}}}
#[derive(Debug,Clone,Deserialize)]
#[serde(tag="type",rename_all="snake_case")]
pub enum LiveEvent{Join{player_id:String,display_name:String},Leave{player_id:String},Gift{player_id:String,gift_id:String,units:u64},Like{player_id:String,total_likes:u64},RoomLike{total_likes:u64},Follow{player_id:String},Share{player_id:String}}
#[derive(Debug,Clone,Deserialize)]
#[serde(tag="action",rename_all="snake_case")]
pub enum ControlAction{AddTime{player_id:String,seconds:u64},SetTime{player_id:String,seconds:u64},RemovePlayer{player_id:String},GrantBuff{player_id:String,source:String,buff:BuffSpec},ClearBuffs{player_id:String},Pause{paused:bool},ResetSessions}
impl ControlState{
pub fn apply_settings(&mut self,mut s:ControlSettings){s.session_ms=s.session_ms.clamp(1000,3_600_000);s.cast_ms=s.cast_ms.clamp(50,60_000);s.max_slots=s.max_slots.clamp(1,MAX_SLOTS);s.triggers=s.triggers.into_iter().map(|(k,v)|(k.trim().to_lowercase(),v.sanitized())).filter(|(k,_)|!k.is_empty()).collect();s.skills=s.skills.into_iter().map(|(k,v)|(k.trim().to_lowercase(),v.sanitized())).collect();for (id,g) in &mut s.gifts{g.id=id.clone();g.scope=if g.scope=="universal"{"universal".into()}else{"individual".into()};g.buff=g.buff.clone().sanitized();}self.settings=s;self.sessions.truncate(self.settings.max_slots);}
pub fn apply_event(&mut self,e:LiveEvent){self.total_events=self.total_events.saturating_add(1);match e{
LiveEvent::Join{player_id,display_name}=>{self.last_event=format!("{display_name} masuk");if self.sessions.iter().any(|p|p.player_id==player_id){return;}if self.sessions.len()>=self.settings.max_slots{self.rejected_joins+=1;self.last_event.push_str(" (slot penuh)");return;}self.sessions.push(PlayerSession::new(player_id,display_name,self.settings.session_ms));}
LiveEvent::Leave{player_id}=>{self.sessions.retain(|p|p.player_id!=player_id);self.last_event=format!("{player_id} keluar");}
LiveEvent::Gift{player_id,gift_id,units}=>{self.total_gift_units=self.total_gift_units.saturating_add(units);self.last_event=format!("Gift {gift_id} x{units} dari {player_id}");let rule=self.settings.gifts.get(&gift_id).cloned();if let Some(rule)=rule.filter(|g|g.enabled){if rule.scope=="universal"{for p in &mut self.sessions{p.grant(format!("gift:{gift_id}"),rule.buff.clone());}if let Some(sender)=self.sessions.iter_mut().find(|p|p.player_id==player_id){sender.gift_units=sender.gift_units.saturating_add(units);}}else if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.gift_units=p.gift_units.saturating_add(units);p.grant(format!("gift:{gift_id}"),rule.buff);}}else if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.gift_units=p.gift_units.saturating_add(units);}}
LiveEvent::Like{player_id,total_likes}=>{if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){let old=p.likes;p.likes=p.likes.max(total_likes);for(k,spec)in &self.settings.triggers{if let Some(t)=k.strip_prefix("likes:").and_then(|v|v.parse::<u64>().ok()){if old<t&&p.likes>=t{p.grant(k.clone(),spec.clone());}}}}}
LiveEvent::RoomLike{total_likes}=>{let old=self.room_likes;self.room_likes=self.room_likes.max(total_likes);let reached:Vec<_>=self.settings.triggers.iter().filter_map(|(k,v)|k.strip_prefix("likes:").and_then(|n|n.parse::<u64>().ok()).filter(|t|old<*t&&self.room_likes>=*t).map(|_|(k.clone(),v.clone()))).collect();for(k,spec)in reached{for p in &mut self.sessions{p.grant(k.clone(),spec.clone());}self.last_event=format!("Milestone Like tercapai: {k}");}}
LiveEvent::Follow{player_id}=>{self.total_follows+=1;self.last_event=format!("Follow dari {player_id}");if player_id=="*"{self.grant_all("follow");}else if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.follows+=1;if let Some(s)=self.settings.triggers.get("follow").cloned(){p.grant("follow".into(),s);}}}
LiveEvent::Share{player_id}=>{self.total_shares+=1;self.last_event=format!("Share dari {player_id}");if player_id=="*"{self.grant_all("share");}else if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.shares+=1;if let Some(s)=self.settings.triggers.get("share").cloned(){p.grant("share".into(),s);}}}
}}
fn grant_all(&mut self,key:&str){if let Some(s)=self.settings.triggers.get(key).cloned(){for p in &mut self.sessions{p.grant(key.into(),s.clone());}}}
pub fn apply_action(&mut self,a:ControlAction){match a{
ControlAction::AddTime{player_id,seconds}=>if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.remaining_ms=p.remaining_ms.saturating_add(seconds.min(3600)*1000).min(3_600_000);},
ControlAction::SetTime{player_id,seconds}=>if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.remaining_ms=seconds.min(3600)*1000;},
ControlAction::RemovePlayer{player_id}=>self.sessions.retain(|p|p.player_id!=player_id),
ControlAction::GrantBuff{player_id,source,buff}=>if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.grant(source,buff.sanitized());},
ControlAction::ClearBuffs{player_id}=>if let Some(p)=self.sessions.iter_mut().find(|p|p.player_id==player_id){p.buffs.clear();},
ControlAction::Pause{paused}=>self.paused=paused,ControlAction::ResetSessions=>self.sessions.clear()}}
pub fn advance_time(&mut self,elapsed:u64){if self.paused{return;}for p in &mut self.sessions{p.advance(elapsed,self.settings.cast_ms);}self.sessions.retain(|p|p.remaining_ms>0);}
}
#[cfg(test)]mod tests{use super::*;#[test]fn slots(){let mut s=ControlState::default();for i in 0..17{s.apply_event(LiveEvent::Join{player_id:i.to_string(),display_name:i.to_string()});}assert_eq!(s.sessions.len(),16);assert_eq!(s.rejected_joins,1);}#[test]fn twenty_casts(){let mut p=PlayerSession::new("p".into(),"P".into(),100_000);p.advance(100_000,5000);assert_eq!(p.casts_completed,20);}#[test]fn speed_cap(){let mut p=PlayerSession::new("p".into(),"P".into(),100_000);p.grant("x".into(),BuffSpec{speed_multiplier:999.0,..BuffSpec::default()});assert_eq!(p.speed_multiplier(),100.0);assert_eq!(p.cast_interval_ms(5000),50.0);}#[test]fn room_milestone(){let mut s=ControlState::default();s.apply_event(LiveEvent::Join{player_id:"p".into(),display_name:"P".into()});s.apply_event(LiveEvent::RoomLike{total_likes:1000});assert_eq!(s.sessions[0].buffs.len(),1);}#[test]fn pause(){let mut s=ControlState::default();s.apply_event(LiveEvent::Join{player_id:"p".into(),display_name:"P".into()});s.apply_action(ControlAction::Pause{paused:true});s.advance_time(5000);assert_eq!(s.sessions[0].remaining_ms,100000);}
#[test]fn leaderboard_updates_from_live_fish_and_level_events(){let mut s=ControlState::default();s.apply_event(LiveEvent::Join{player_id:"p".into(),display_name:"P".into()});s.apply_event(LiveEvent::LevelUpdated{player_id:"p".into(),display_name:"P".into(),level:42});s.apply_event(LiveEvent::FishCaught{player_id:"p".into(),display_name:"P".into(),fish:FishRecord{species_id:"blue_tang".into(),display_name:"Blue Tang".into(),weight_mg:2_500_000,rarity:crate::leaderboard::Rarity::Rare,caught_at_ms:123},level:42});let b=s.leaderboard();assert_eq!(b.highest_level.unwrap().metric,"Level 42");assert_eq!(b.biggest_fish.unwrap().display_name,"P");assert_eq!(b.highest_rarity.unwrap().metric,"Rare · 2500000 mg");}
#[test]fn gift_units_feed_the_gift_leaderboard(){let mut s=ControlState::default();s.apply_event(LiveEvent::Join{player_id:"p".into(),display_name:"P".into()});s.apply_event(LiveEvent::Gift{player_id:"p".into(),gift_id:"rose".into(),units:7});assert_eq!(s.leaderboard().most_gifts.unwrap().metric,"7 gift units");}}
