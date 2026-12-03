use bevy::prelude::*;

pub const BOUNDING_BOX: Rect = Rect::new(-800., -800., 800., 800.);

#[derive(Resource, Default, PartialEq, Clone)]
pub struct SelectedSkillDetail(pub Option<SkillDetailData>);

#[derive(Resource, Default, PartialEq, Clone, Copy, Debug)]
pub struct SkillTreeOffset(pub Vec2);

#[derive(Component, Clone, Copy, Default)]
pub struct SkillNode;
#[derive(Component, Clone, Copy, Default)]
pub struct SkillStatsContainer;
#[derive(Component, Clone, Copy, Default)]
pub struct UpgradeButtonNode;

#[derive(Component, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailField {
    #[default]
    Caption,
    Title,
    Level,
    Description,
    UpgradeLabel,
}

#[derive(Clone, Debug)]
pub struct SkillNodeData {
    pub name: String,
    pub is_unlocked: bool,
    pub position: Vec2,
    pub detail_view: SkillDetailData,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillDetailData {
    pub title: String,
    pub level_status: String,
    pub description: String,
    pub stats: Vec<String>,
    pub prerequisite: String,
    pub cost_points: u32,
    pub is_max_level: bool,
}

#[derive(Clone, Debug)]
pub struct SkillTreeUiData {
    pub selected_detail: SkillDetailData,
    pub nodes: Vec<SkillNodeData>,
}
