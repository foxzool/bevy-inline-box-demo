use bevy::prelude::*;
use bevy::text::{InlineBox, InlineBoxKind, TextLayoutInfo};
use bevy::ui::{UiScale, UiSystems};

#[derive(Component)]
struct ProbeTag(&'static str);

#[derive(Component)]
struct TextRootTag(&'static str);

#[derive(Resource, Default)]
struct Frame(u32);

#[derive(Resource)]
struct DelayedLoad {
    handle: Handle<Image>,
    inserted: bool,
}

#[derive(Resource, Default)]
struct TimingLog {
    update_first_nonempty: Option<u32>,
    post_layout_first_nonempty: Option<u32>,
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Verify Edge Cases (Bevy 0.20.1)".into(),
            resolution: (640, 360).into(),
            ..default()
        }),
        ..default()
    }))
    .init_resource::<Frame>()
    .init_resource::<TimingLog>()
    .add_systems(Startup, setup)
    .add_systems(Update, check_in_update)
    .add_systems(
        PostUpdate,
        check_after_post_layout.after(UiSystems::PostLayout),
    );
    app.run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    commands.spawn(Camera2d);

    let keycap: Handle<Image> = asset_server.load("icons/keycap.png"); // 64x32
    let missing: Handle<Image> = asset_server.load("icons/does_not_exist.png");

    // 构造一个 0x0 异常 Image 测试 resolve_inline_box_size 的除零/过滤行为
    let zero_img = images.add(Image::default());

    // 构造一个延迟加载 handle：前 9 帧 Assets<Image> 中不存在，第 10 帧插入 64x32 贴图，观察文本是否重排跳动
    let delayed_handle = images.reserve_handle();
    commands.insert_resource(DelayedLoad {
        handle: delayed_handle.clone(),
        inserted: false,
    });

    commands.spawn((
        TextRootTag("delayed_reflow"),
        Text::new("Before["),
        TextFont { font_size: FontSize::Px(20.0), ..default() },
        children![
            (
                ProbeTag("delayed_img"),
                InlineImage { image: delayed_handle, height: Some(28.0), ..default() },
            ),
            TextSpan::new("]After"),
        ],
    ));

    // 1. 测试 4 种尺寸组合 + 默认 InlineImage + 未加载/缺失 handle + 非法尺寸
    commands.spawn((
        TextRootTag("ui_sizes"),
        Text::new("Start "),
        TextFont { font_size: FontSize::Px(20.0), ..default() },
        children![
            (
                ProbeTag("height_only_28"),
                InlineImage { image: keycap.clone(), height: Some(28.0), ..default() },
            ),
            (
                ProbeTag("width_only_32"),
                InlineImage { image: keycap.clone(), width: Some(32.0), ..default() },
            ),
            (
                ProbeTag("both_50x10"),
                InlineImage { image: keycap.clone(), width: Some(50.0), height: Some(10.0), ..default() },
            ),
            (
                ProbeTag("none_native"),
                InlineImage { image: keycap.clone(), ..default() },
            ),
            (
                ProbeTag("default_transparent"),
                InlineImage::default(),
            ),
            (
                ProbeTag("default_transparent_w40"),
                InlineImage { width: Some(40.0), ..default() },
            ),
            (
                ProbeTag("missing_asset"),
                InlineImage { image: missing, height: Some(24.0), ..default() },
            ),
            (
                ProbeTag("neg_width"),
                InlineImage { image: keycap.clone(), width: Some(-10.0), height: Some(20.0), ..default() },
            ),
            (
                ProbeTag("nan_width"),
                InlineImage { image: keycap.clone(), width: Some(f32::NAN), height: Some(20.0), ..default() },
            ),
            (
                ProbeTag("zero_size_image"),
                InlineImage { image: zero_img, height: Some(20.0), ..default() },
            ),
            (
                ProbeTag("bare_inline_box_default"),
                InlineBox::default(),
            ),
            (
                ProbeTag("inline_box_with_child_span"),
                InlineBox { kind: InlineBoxKind::InFlow, size: Vec2::new(30.0, 20.0) },
                children![TextSpan::new("SHOULD_NOT_APPEAR")],
            ),
            TextSpan::new(" End"),
        ],
    ));

    // 2. 测试 Text2d 挂 InlineBox 和 InlineImage
    commands.spawn((
        TextRootTag("text2d_root"),
        Text2d::new("T2D "),
        TextFont { font_size: FontSize::Px(20.0), ..default() },
        children![
            (
                ProbeTag("text2d_box"),
                InlineBox { kind: InlineBoxKind::InFlow, size: Vec2::new(40.0, 20.0) },
            ),
            (
                ProbeTag("text2d_inline_image"),
                InlineImage { image: keycap, height: Some(24.0), ..default() },
            ),
            TextSpan::new(" End"),
        ],
    ));
}

fn check_in_update(
    mut frame: ResMut<Frame>,
    mut timing: ResMut<TimingLog>,
    mut ui_scale: ResMut<UiScale>,
    mut delayed: ResMut<DelayedLoad>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<(&TextRootTag, &TextLayoutInfo)>,
    probes: Query<(&ProbeTag, &InlineBox)>,
    mut exit: MessageWriter<AppExit>,
) {
    frame.0 += 1;
    let f = frame.0;

    if f == 10 && !delayed.inserted {
        let mut img = Image::default();
        img.resize(bevy::render::render_resource::Extent3d {
            width: 64,
            height: 32,
            depth_or_array_layers: 1,
        });
        let _ = images.insert(&delayed.handle, img);
        delayed.inserted = true;
        println!(">>> Inserted 64x32 image into delayed_handle at frame 10");
    }

    for (tag, layout) in &roots {
        if tag.0 == "delayed_reflow" && (f == 9 || f == 12) {
            println!(
                "[Reflow f={f:2}] layout_size={:?} boxes={:?}",
                layout.size,
                layout.inline_boxes.iter().map(|(_, k, r)| (*k, r.size())).collect::<Vec<_>>()
            );
        }
        if tag.0 == "ui_sizes" && !layout.inline_boxes.is_empty() && timing.update_first_nonempty.is_none() {
            timing.update_first_nonempty = Some(f);
        }
        if f == 1 || f == 2 || f == 30 || f == 45 {
            println!(
                "[Update f={f:2}] root={} glyphs={} inline_boxes={} layout_size={:?} scale={}",
                tag.0,
                layout.glyphs.len(),
                layout.inline_boxes.len(),
                layout.size,
                layout.scale_factor
            );
        }
    }

    if f == 1 || f == 30 {
        println!("--- Probes at Update f={f} ---");
        let mut rows: Vec<_> = probes.iter().map(|(t, b)| (t.0, b.kind, b.size)).collect();
        rows.sort_by_key(|r| r.0);
        for (name, kind, size) in rows {
            println!("  {name:28} => kind={kind:?}, size={size:?}");
        }
    }

    // 第 35 帧切换 UiScale 到 1.5 验证 inline_boxes Rect 缩放变化
    if f == 35 {
        ui_scale.0 = 1.5;
        println!(">>> Set UiScale = 1.5 at frame 35");
    }

    if f == 46 {
        println!(
            "=== TIMING SUMMARY === update_first_nonempty={:?}, post_layout_first_nonempty={:?}",
            timing.update_first_nonempty, timing.post_layout_first_nonempty
        );
        exit.write(AppExit::Success);
    }
}

fn check_after_post_layout(
    frame: Res<Frame>,
    mut timing: ResMut<TimingLog>,
    roots: Query<(&TextRootTag, &TextLayoutInfo, Option<&ComputedNode>)>,
    probes: Query<&ProbeTag>,
) {
    let f = frame.0;
    for (tag, layout, computed) in &roots {
        if tag.0 == "ui_sizes" && !layout.inline_boxes.is_empty() && timing.post_layout_first_nonempty.is_none() {
            timing.post_layout_first_nonempty = Some(f);
        }
        if f == 1 || f == 30 || f == 45 {
            println!(
                "[PostLayout f={f:2}] root={} scale={} inv={:?} layout_size={:?} boxes={}",
                tag.0,
                layout.scale_factor,
                computed.map(|c| c.inverse_scale_factor()),
                layout.size,
                layout.inline_boxes.len()
            );
            if f == 30 || f == 45 {
                for &(e, k, r) in &layout.inline_boxes {
                    let pname = probes.get(e).map(|p| p.0).unwrap_or("?");
                    println!("    box {pname:28} kind={k:?} rect={r:?} size={:?}", r.size());
                }
            }
        }
    }
}
