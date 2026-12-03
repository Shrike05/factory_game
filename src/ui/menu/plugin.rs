use crate::ui::menu::*;
use crate::ui::ui_state::*;
use bevy::{prelude::*, ui_widgets::MenuLayout};
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(InMenuView), enter_menu_state);
        app.add_systems(OnExit(InMenuView), exit_menu_state);
        app.add_systems(
            Update,
            (
                update_menu_visibility,
                sync_skill_detail_view,
                apply_skill_tree_offset,
            ),
        );
        app.insert_resource(SelectedSkillDetail(None));
        app.insert_resource(SkillTreeOffset::default());
    }
}
