use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use bevy::text::{InlineBox, InlineBoxKind, TextLayoutInfo};
use bevy::ui::UiSystems;

#[derive(Component)]
struct BadgeHostText;

#[derive(Component)]
struct CustomBadgeSlot;

#[derive(Component)]
struct CustomBadgeOverlay;

#[derive(Component)]
struct Text2dProbe;

#[derive(Component)]
struct Text2dBoxMarker;

#[derive(Resource, Default)]
struct FrameCounter(u32);

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Bevy 0.20.1 InlineImage & InlineBox Demo".into(),
            resolution: (960, 560).into(),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.09, 0.10, 0.13)))
    .init_resource::<FrameCounter>()
    .add_systems(Startup, setup)
    .add_systems(
        PostUpdate,
        (sync_custom_badge_overlay, sync_text2d_box_marker)
            .after(UiSystems::PostLayout),
    )
    .add_systems(Update, log_and_capture);
    app.run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);

    let keycap: Handle<Image> = asset_server.load("icons/keycap.png"); // 64x32 (2:1)
    let potion: Handle<Image> = asset_server.load("icons/potion.png"); // 32x48 (2:3)
    let arrow: Handle<Image> = asset_server.load("icons/arrow.png"); // 32x32 (1:1)

    let font_body = TextFont {
        font_size: FontSize::Px(24.0),
        ..default()
    };
    let font_label = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };

    commands
        .spawn((
            Node {
                width: percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(16.0),
                padding: UiRect::all(px(28.0)),
                ..default()
            },
        ))
        .with_children(|root| {
            // 标题
            root.spawn((
                Text::new("Bevy 0.20.1  InlineImage & InlineBox"),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.96, 0.98)),
            ));

            // 1. 基础：只设 height 或只设 width，保持原图宽高比
            root.spawn(card_node()).with_children(|card| {
                card.spawn((
                    Text::new("1. Aspect-preserving sizing: keycap (64x32, height=28) & potion (32x48, width=22)"),
                    font_label.clone(),
                    TextColor(Color::srgb(0.60, 0.68, 0.80)),
                ));
                card.spawn((
                    Text::new("Press "),
                    font_body.clone(),
                    TextColor(Color::WHITE),
                    children![
                        InlineImage {
                            image: keycap.clone(),
                            height: Some(28.0),
                            ..default()
                        },
                        (TextSpan::new(" to strike, drink "), font_body.clone()),
                        InlineImage {
                            image: potion.clone(),
                            width: Some(22.0),
                            ..default()
                        },
                        (TextSpan::new(" to heal."), font_body.clone()),
                    ],
                ));
            });

            // 2. color tint、flip_x、flip_y 与同时设 width/height 拉伸
            root.spawn(card_node()).with_children(|card| {
                card.spawn((
                    Text::new("2. Tint, flip_x, flip_y & explicit width+height stretch (arrow 32x32)"),
                    font_label.clone(),
                    TextColor(Color::srgb(0.60, 0.68, 0.80)),
                ));
                card.spawn((
                    Text::new("orig "),
                    font_body.clone(),
                    TextColor(Color::WHITE),
                    children![
                        InlineImage {
                            image: arrow.clone(),
                            height: Some(24.0),
                            ..default()
                        },
                        (TextSpan::new("  gold "), font_body.clone()),
                        InlineImage {
                            image: arrow.clone(),
                            color: Color::srgb(1.0, 0.82, 0.22),
                            height: Some(24.0),
                            ..default()
                        },
                        (TextSpan::new("  flip_x "), font_body.clone()),
                        InlineImage {
                            image: arrow.clone(),
                            color: Color::srgb(0.35, 0.85, 1.0),
                            height: Some(24.0),
                            flip_x: true,
                            ..default()
                        },
                        (TextSpan::new("  flip_y "), font_body.clone()),
                        InlineImage {
                            image: arrow.clone(),
                            color: Color::srgb(1.0, 0.45, 0.55),
                            height: Some(24.0),
                            flip_y: true,
                            ..default()
                        },
                        (TextSpan::new("  56x18 "), font_body.clone()),
                        InlineImage {
                            image: arrow.clone(),
                            color: Color::srgb(0.55, 0.95, 0.55),
                            width: Some(56.0),
                            height: Some(18.0),
                            ..default()
                        },
                    ],
                ));
            });

            // 3. InlineBox::default() (OutOfFlow 0x0) vs InFlow 占位 + 自绘徽章
            root.spawn(card_node()).with_children(|card| {
                card.spawn((
                    Text::new("3. InlineBox: default (OutOfFlow 0x0) vs InFlow 58x24 + custom UI overlay"),
                    font_label.clone(),
                    TextColor(Color::srgb(0.60, 0.68, 0.80)),
                ));
                card.spawn((
                    Node {
                        position_type: PositionType::Relative,
                        ..default()
                    },
                ))
                .with_children(|holder| {
                    holder.spawn((
                        BadgeHostText,
                        Text::new("Default[A"),
                        font_body.clone(),
                        TextColor(Color::WHITE),
                        children![
                            InlineBox::default(),
                            (TextSpan::new("B]   Custom badge: "), font_body.clone()),
                            (
                                CustomBadgeSlot,
                                InlineBox {
                                    kind: InlineBoxKind::InFlow,
                                    size: Vec2::new(58.0, 24.0),
                                },
                            ),
                            (TextSpan::new(" ready!"), font_body.clone()),
                        ],
                    ));

                    // 自绘徽章节点：位置和尺寸在 PostUpdate (after UiSystems::PostLayout) 按 inline_boxes 更新
                    holder.spawn((
                        CustomBadgeOverlay,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(58.0),
                            height: px(24.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(6.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.18, 0.48, 0.36)),
                        BorderColor::all(Color::srgb(0.45, 0.92, 0.72)),
                        children![(
                            Text::new("NEW"),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        )],
                    ));
                });
            });

            // 4. 下方 Text2d 实测说明条
            root.spawn((
                Text::new("4. Text2d: InlineBox (manual cyan sprite) vs InlineImage (gap reserved, NOT rendered)"),
                font_label,
                TextColor(Color::srgb(0.95, 0.75, 0.45)),
            ));
        });

    // 底部世界空间 Text2d 实测：同时挂一个 InFlow InlineBox 和一个 InlineImage
    commands.spawn((
        Text2dProbe,
        Text2d::new("Text2d: Box["),
        TextFont {
            font_size: FontSize::Px(26.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Transform::from_xyz(0.0, -185.0, 0.0),
        children![
            InlineBox {
                kind: InlineBoxKind::InFlow,
                size: Vec2::new(44.0, 24.0),
            },
            (
                TextSpan::new("]  InlineImage["),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
            ),
            InlineImage {
                image: keycap,
                height: Some(24.0),
                ..default()
            },
            (
                TextSpan::new("] <- empty gap!"),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
            ),
        ],
    ));

    // 给 Text2d 中的 InlineBox 自绘一个青色 Sprite 标记框
    commands.spawn((
        Text2dBoxMarker,
        Sprite::from_color(Color::srgba(0.25, 0.85, 0.95, 0.85), Vec2::new(44.0, 24.0)),
        Transform::from_xyz(0.0, -185.0, 1.0),
    ));
}

fn card_node() -> (Node, BackgroundColor, BorderColor) {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8.0),
            padding: UiRect::axes(px(18.0), px(14.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.14, 0.16, 0.21)),
        BorderColor::all(Color::srgb(0.24, 0.28, 0.36)),
    )
}

fn sync_custom_badge_overlay(
    text_query: Query<(&TextLayoutInfo, &ComputedNode), With<BadgeHostText>>,
    slot_query: Query<Entity, With<CustomBadgeSlot>>,
    mut overlay_query: Query<&mut Node, With<CustomBadgeOverlay>>,
) {
    let Ok((layout, computed)) = text_query.single() else {
        return;
    };
    let Ok(slot_entity) = slot_query.single() else {
        return;
    };
    let Ok(mut node) = overlay_query.single_mut() else {
        return;
    };

    for &(entity, _kind, rect) in &layout.inline_boxes {
        if entity == slot_entity {
            // inline_boxes 的 Rect 在物理像素空间（已乘 layout.scale_factor）；
            // UI Node 的 left/top/width/height 用逻辑像素，需要除以 scale_factor。
            let inv = computed.inverse_scale_factor();
            node.left = px(rect.min.x * inv);
            node.top = px(rect.min.y * inv);
            node.width = px(rect.width() * inv);
            node.height = px(rect.height() * inv);
        }
    }
}

fn sync_text2d_box_marker(
    text2d_query: Query<(&TextLayoutInfo, &GlobalTransform), With<Text2dProbe>>,
    inline_image_query: Query<(), With<InlineImage>>,
    mut marker_query: Query<(&mut Transform, &mut Sprite), With<Text2dBoxMarker>>,
) {
    let Ok((layout, gt)) = text2d_query.single() else {
        return;
    };
    let Ok((mut tf, mut sprite)) = marker_query.single_mut() else {
        return;
    };
    // 找第一个非 InlineImage 的纯 InlineBox，把它放到 Text2d 世界坐标里
    for &(entity, _kind, rect) in &layout.inline_boxes {
        if inline_image_query.get(entity).is_ok() {
            continue;
        }
        // Text2d 默认居中对齐（Anchor::CENTER），layout.size 和 rect 单位一致（带 scale_factor）
        let inv = if layout.scale_factor > 0.0 {
            1.0 / layout.scale_factor
        } else {
            1.0
        };
        let logical_size = layout.size * inv;
        let center_in_text = rect.center() * inv;
        let local_x = center_in_text.x - logical_size.x * 0.5;
        let local_y = logical_size.y * 0.5 - center_in_text.y;
        let origin = gt.translation();
        tf.translation = Vec3::new(origin.x + local_x, origin.y + local_y, 1.0);
        sprite.custom_size = Some(rect.size() * inv);
        break;
    }
}

fn log_and_capture(
    mut commands: Commands,
    mut frames: ResMut<FrameCounter>,
    badge_text: Query<(&TextLayoutInfo, &ComputedNode), With<BadgeHostText>>,
    text2d_q: Query<&TextLayoutInfo, With<Text2dProbe>>,
    inline_boxes_q: Query<(Entity, &InlineBox, Option<&InlineImage>)>,
    mut exit: MessageWriter<AppExit>,
) {
    frames.0 += 1;
    let screenshot_path = std::env::var("DEMO_SCREENSHOT").ok();

    if frames.0 == 45 {
        println!("=== FRAME 45 SNAPSHOT ===");
        if let Ok((layout, computed)) = badge_text.single() {
            println!(
                "UI BadgeHostText: scale_factor={}, inv_scale={}, content_box={:?}, layout_size={:?}",
                layout.scale_factor,
                computed.inverse_scale_factor(),
                computed.content_box(),
                layout.size
            );
            for (e, k, r) in &layout.inline_boxes {
                println!("  UI inline_box: entity={e:?} kind={k:?} rect={r:?} size={:?}", r.size());
            }
        }
        if let Ok(layout) = text2d_q.single() {
            println!(
                "Text2dProbe: scale_factor={}, layout_size={:?}, boxes={}",
                layout.scale_factor,
                layout.size,
                layout.inline_boxes.len()
            );
            for (e, k, r) in &layout.inline_boxes {
                let is_img = inline_boxes_q.get(*e).ok().and_then(|x| x.2).is_some();
                println!("  Text2d inline_box: entity={e:?} is_inline_image={is_img} kind={k:?} rect={r:?} size={:?}", r.size());
            }
        }
        if let Some(ref path) = screenshot_path {
            println!("Capturing screenshot to {path}");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path.clone()));
        }
    }

    if screenshot_path.is_some() && frames.0 == 75 {
        exit.write(AppExit::Success);
    }
}
