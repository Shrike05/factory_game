use crate::ui::menu::skill_tree_types::*;
use crate::ui::menu::types::*;
use crate::ui::types::*;
use bevy::prelude::*;
use bevy::text::FontSourceTemplate;
use bevy::ui_widgets::{Activate, Button};

pub fn sync_skill_detail_view(
    mut commands: Commands,
    selected: Res<SelectedSkillDetail>,
    mut fields_q: Query<(&DetailField, &mut Text, Option<&mut TextColor>)>,
    mut btn_bg_q: Query<&mut BackgroundColor, With<UpgradeButtonNode>>,
    stats_container_q: Query<Entity, With<SkillStatsContainer>>,
) {
    if !selected.is_changed() {
        return;
    }
    let Some(detail) = &selected.0 else {
        return;
    };

    let (btn_bg, btn_fg, upgrade_label) = if detail.is_max_level {
        (
            Color::srgb(0.1, 0.1, 0.1),
            Color::srgb(0.5, 0.5, 0.5),
            "MAX LEVEL REACHED".to_string(),
        )
    } else {
        (
            Color::WHITE,
            Color::BLACK,
            format!("UPGRADE SKILL [COST: {} SP]", detail.cost_points),
        )
    };

    for (field, mut text, maybe_color) in &mut fields_q {
        match field {
            DetailField::Caption => **text = format!("{} Upgrade", detail.title),
            DetailField::Title => **text = detail.title.clone(),
            DetailField::Level => **text = detail.level_status.clone(),
            DetailField::Description => **text = detail.description.clone(),
            DetailField::UpgradeLabel => {
                **text = upgrade_label.clone();
                if let Some(mut color) = maybe_color {
                    *color = TextColor(btn_fg);
                }
            }
        }
    }

    if let Ok(mut bg) = btn_bg_q.single_inner() {
        *bg = BackgroundColor(btn_bg);
    }

    if let Ok(stats_entity) = stats_container_q.single_inner() {
        commands.entity(stats_entity).despawn_related::<Children>();
        for stat in &detail.stats {
            let line = format!("+ {}", stat);
            commands.entity(stats_entity).with_children(|parent| {
                parent.spawn((
                    Text::new(line),
                    TextColor(Color::WHITE),
                    TextFont {
                        font_size: FontSize::Px(HEADING3_FONT_SIZE),
                        ..default()
                    },
                ));
            });
        }
    }
}

pub fn apply_skill_tree_offset(
    offset: Res<SkillTreeOffset>,
    mut query: Query<&mut UiTransform, With<SkillNode>>,
) {
    if !offset.is_changed() {
        return;
    }

    for mut ui_transform in &mut query {
        let pos = offset.0;
        ui_transform.translation = Val2::px(pos.x, pos.y);
    }
}

pub fn skill_detail_view() -> impl Scene {
    bsn! {
        Node {
            width: percent(30.0),
            height: percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(16.0)),
            border: UiRect {
                left: px(0.0),
                right: px(2.0),
                top: px(0.0),
                bottom: px(0.0),
            },
        }
        BackgroundColor(Color::srgb(0.02, 0.02, 0.02))
        BorderColor::all(Color::srgb(0.133, 0.133, 0.133))
        Children [
            // Header
            Node {
                width: percent(100.0),
                height: px(36.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
            }
            BackgroundColor(Color::srgb(0.039, 0.039, 0.039))
            Children [
                Node::default()
                Children [
                TextColor(Color::WHITE)
                TextFont{font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(HEADING3_FONT_SIZE) }
                    Text::new("SKILL SPECIFICATIONS")
                ]
            ]
            --
            // Thumbnail
            Node {
                width: percent(100.0),
                height: px(140.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect {
                    left: px(0.0),
                    right: px(0.0),
                    top: px(12.0),
                    bottom: px(16.0),
                },
                border: UiRect::all(px(1.0)),
            }
            BackgroundColor(Color::BLACK)
            BorderColor::all(Color::srgb(0.2, 0.2, 0.2))
            Children [
                Node::default()
                Children [
                TextColor(Color::WHITE)
                TextFont{font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(32.0) }
                    Text::new("[ + ]")
                ]
                --
                Node::default()
                Children [
                TextColor(Color::srgb(0.4, 0.4, 0.4))
                TextFont{
                    font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(SMALL_FONT_SIZE) }
                    Text::new("")
                    DetailField::Caption
                ]
            ]
            --
            // Descriptions & Tactical Modifiers
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
            }
            Children [
                Node::default()
                Children [
                TextColor(Color::WHITE)
                TextFont{
                    font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(HEADING3_FONT_SIZE) }
                    Text::new("")
                    DetailField::Title
                ]
                --
                Node::default()
                Children [
                TextColor(Color::srgb(0.533, 0.533, 0.533))
                TextFont{
                    font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(SMALL_FONT_SIZE) }
                    Text::new("")
                    DetailField::Level
                ]
                --
                Node::default()
                Children [
                TextColor(Color::srgb(0.8, 0.8, 0.8))
                TextFont {
                        font: FontSourceTemplate::Handle(FONT_PATH),
                    font_size: FontSize::Px(HEADING3_FONT_SIZE) }
                    Text::new("")
                    DetailField::Description
                ]
                --
                Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0),
                    padding: UiRect::all(px(10.0)),
                    margin: UiRect {
                        left: px(0.0),
                        right: px(0.0),
                        top: px(8.0),
                        bottom: px(8.0),
                    },
                    border: UiRect::all(px(1.0)),
                }
                SkillStatsContainer
                BackgroundColor(Color::srgb(0.039, 0.039, 0.039))
                BorderColor::all(Color::srgb(0.133, 0.133, 0.133))
            ]
            --
            // Action Button
            Button
            Node {
                width: percent(100.0),
                height: px(40.0),
                border: UiRect::all(px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center
            }
            BackgroundColor(Color::srgb(0.1, 0.1, 0.1))
            BorderColor::all(Color::WHITE)
            UpgradeButtonNode
            Children [
                Node::default()
                Children[
                    TextColor(Color::BLACK)
                    TextFont{font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(HEADING3_FONT_SIZE) }
                    Text::new("")
                    DetailField::UpgradeLabel
                ]
            ]
        ]
    }
}

/// Single reusable skill node widget.
pub fn skill_node_view(node: SkillNodeData) -> impl Scene {
    let border_color = if node.is_unlocked {
        Color::srgb(0.6, 0.6, 0.6)
    } else {
        Color::srgb(0.2, 0.2, 0.2)
    };

    let bg_color = if node.is_unlocked {
        Color::srgb(0.05, 0.05, 0.05)
    } else {
        Color::srgb(0.015, 0.015, 0.015)
    };

    bsn! {
        SkillNode
        Button
        Node {
            width: px(130.0),
            height: px(70.0),
            position_type: PositionType::Absolute,
            left: px(node.position.x * 150. + 30.),
            top: px(node.position.y * 90. + 30.),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(6.0)),
            border: UiRect::all(px(1.0)),
        }
        on(move |event: On<Activate>, mut skill_selection: ResMut<SelectedSkillDetail>|{
            *skill_selection = SelectedSkillDetail(
                Some(node.detail_view.clone())
            );
        })
        BackgroundColor(bg_color)
        BorderColor::all(border_color)
        Children [
            Node::default()
            Children [
                TextColor(Color::WHITE)
                TextFont{font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(HEADING3_FONT_SIZE) }
                Text::new(node.name.clone())
            ]
            --
            Node::default()
            Children [
            TextColor(Color::srgb(0.667, 0.667, 0.667))
            TextFont{font: FontSourceTemplate::Handle(FONT_PATH),  font_size: FontSize::Px(SMALL_FONT_SIZE) }
                Text::new(if node.is_unlocked {""} else {"Locked"})
            ]
        ]
    }
}

/// The 60-70% Node Canvas section rendering all node items.
pub fn skill_tree_canvas(nodes: &[SkillNodeData]) -> impl Scene {
    bsn! {
        Node {
            width: percent(70.0),
            height: percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
        }
        BackgroundColor(Color::BLACK)
        Children [
            Node {
                height: percent(100.0),
                padding: UiRect::all(px(24.0)),
                overflow: Overflow::clip(),
            }
            on(|drag: On<PointerDrag>, mut offset: ResMut<SkillTreeOffset>| {
                offset.0 += drag.delta;
                offset.0 = BOUNDING_BOX.clamp_point(offset.0);
            })
            Children [
                {
                    nodes
                        .iter()
                        .map(|node|
                            bsn!
                            {
                                @skill_node_view(node.clone())
                            }
                        ).collect::<Vec<_>>()
                }
            ]
        ]
    }
}

pub fn skill_tree_ui(data: Vec<SkillNodeData>) -> impl Scene {
    bsn! {
        Node {
            width: percent(100.0),
            height: percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
        }
        Children [
            // 30% Detail View
            @skill_detail_view()
            --
            // 60-70% Node Canvas
            @skill_tree_canvas(data.as_slice())
        ]
    }
}
