use crate::factory::FactoryType;
use crate::ui::game::hotbar::tool_bar;
use crate::ui::game::hotbar::tool_bar_item_update;
use crate::ui::game::info_panel::update_info_items;
use crate::ui::menu::SelectedSkillDetail;
use crate::ui::menu::SkillDetailData;
use crate::ui::menu::update_menu_visibility;
use crate::ui::root::root_ui;
use crate::ui::systems::{
    slide_panel_animation, update_button_flashes, update_button_hover_styles,
    update_drag_ghost_position,
};
use crate::ui::ui_state::InMenuView;
use crate::ui::ui_state::UiState;
use crate::ui::ui_state::enter_menu_state;
use crate::ui::ui_state::exit_menu_state;
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::states::BuildSelection;
use crate::ui::menu::sync_skill_detail_view;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<UiState>()
            .add_computed_state::<InMenuView>();
        app.add_systems(Startup, root_ui.spawn());
        app.add_systems(
            Update,
            (
                update_button_hover_styles,
                update_button_flashes,
                slide_panel_animation,
                update_drag_ghost_position,
            ),
        );
        app.add_systems(Update, tool_bar_item_update);
        app.add_systems(Update, update_info_items);
        app.add_systems(OnEnter(InMenuView), enter_menu_state);
        app.add_systems(OnExit(InMenuView), exit_menu_state);
        app.add_systems(Update, (update_menu_visibility, sync_skill_detail_view));
        app.insert_resource(SelectedSkillDetail(None));
    }
}
