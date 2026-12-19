//! Day 28 題 2 參考解答
//!
//! 執行：MINI_SHOT=shot.png cargo run --example q2
//!
//! 天色會變的方塊世界：天空的亮度、霧的顏色、眼睛的位置放在一個 storage buffer，
//! 每幀只改這個 buffer，材質一次都不碰。數 60 幀裡材質、buffer 各被當成改過幾次，
//! 和要重新準備的區塊實體。黃昏時截一張圖。

use bevy::asset::RenderAssetUsages;
use bevy::pbr::EntitiesNeedingSpecialization;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::shader::ShaderRef;
use day28::stream::{Chunks, StreamPlugin};
use day28::tex::LitMaterial;

/// 有天色和霧的方塊材質：天空的參數不在材質裡，只放一個 buffer 的 handle
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct SkyMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    tex: Handle<Image>,
    #[storage(2, read_only)]
    sky: Handle<ShaderBuffer>,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }
}

/// 天空的參數，跟著色器的 struct Sky 一樣的順序：三個 vec4
#[derive(Clone, Copy, Default)]
struct SkyU {
    light: Vec4,
    fog: Vec4,
    eye: Vec4,
}

impl SkyU {
    fn words(&self) -> [Vec4; 3] {
        [self.light, self.fog, self.eye]
    }
}

#[derive(Resource)]
struct SkyParams {
    u: SkyU,
    buf: Handle<ShaderBuffer>,
    mat: Handle<SkyMaterial>,
}

impl SkyParams {
    /// 寫進 buffer：大小不變，Bevy 沿用同一個 GPU buffer，只把新的資料寫進去
    fn upload(&self, buffers: &mut Assets<ShaderBuffer>) {
        if let Some(mut b) = buffers.get_mut(&self.buf) {
            b.clear();
            b.extend_from_slice(&self.u.words());
        }
    }
}

/// 一天的第 t 個時刻（0 半夜、0.5 中午）：天空多亮、霧是什麼顏色
fn sky_at(t: f32) -> (f32, Vec3) {
    let sun = (t * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2).sin(); // -1 半夜 .. 1 中午
    let day = (sun * 0.5 + 0.5).clamp(0.0, 1.0);
    let night = Vec3::new(0.05, 0.07, 0.15);
    let noon = Vec3::new(0.55, 0.7, 0.9);
    let dusk = Vec3::new(0.95, 0.55, 0.35);
    // 太陽在地平線附近（sun 接近 0）時偏橘
    let glow = (1.0 - sun.abs() * 3.0).clamp(0.0, 1.0);
    let fog = night.lerp(noon, day).lerp(dusk, glow * 0.6);
    (0.2 + 0.8 * day, fog)
}

#[derive(Resource, Default)]
struct Test {
    calm: u32,
    last: usize,
    frame: u32,
    need: usize,
    mat_changed: usize,
    buf_changed: usize,
}

fn setup(
    mut commands: Commands,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    ch: Res<Chunks>,
    lit: Res<Assets<LitMaterial>>,
) {
    let u = SkyU::default();
    let buf = buffers.add(ShaderBuffer::new(
        u.words().to_vec(),
        RenderAssetUsages::default(),
    ));
    // 材質陣列沿用 StreamPlugin 做好的那一張
    let tex = lit.get(&ch.mat).unwrap().tex.clone();
    let mat = materials.add(SkyMaterial {
        tex,
        sky: buf.clone(),
    });
    commands.insert_resource(SkyParams { u, buf, mat });
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(8.0, 60.0, 8.0).looking_at(Vec3::new(30.0, 20.0, 30.0), Vec3::Y),
    ));
}

/// StreamPlugin 放上畫面的區塊用 LitMaterial：換成 SkyMaterial
fn swap(
    mut commands: Commands,
    q: Query<Entity, Added<MeshMaterial3d<LitMaterial>>>,
    sky: Res<SkyParams>,
) {
    for e in &q {
        commands
            .entity(e)
            .remove::<MeshMaterial3d<LitMaterial>>()
            .insert(MeshMaterial3d(sky.mat.clone()));
    }
}

/// 每幀：照時間算天色，寫進 buffer，畫面的底色也跟著換
fn day_night(
    mut sky: ResMut<SkyParams>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut clear: ResMut<ClearColor>,
    test: Res<Test>,
    cam: Single<&Transform, With<Camera3d>>,
) {
    // 讀好之後從早上 0.3 開始，每幀走 1/600 天（測試時每次都一樣）
    let t = 0.3 + test.frame as f32 / 600.0;
    let (light, fog) = sky_at(t);
    let eye = cam.translation;
    sky.u = SkyU {
        light: Vec4::new(light, 0.0, 0.0, 0.0),
        fog: fog.extend(40.0),
        eye: eye.extend(1.0 / 60.0),
    };
    sky.upload(&mut buffers);
    clear.0 = Color::srgb(fog.x, fog.y, fog.z);
}

#[allow(clippy::too_many_arguments)]
fn count(
    mut commands: Commands,
    mut test: ResMut<Test>,
    ch: Res<Chunks>,
    need: Res<EntitiesNeedingSpecialization<SkyMaterial>>,
    mut mat_ev: MessageReader<AssetEvent<SkyMaterial>>,
    mut buf_ev: MessageReader<AssetEvent<ShaderBuffer>>,
    mut exit: MessageWriter<AppExit>,
) {
    let mats = mat_ev
        .read()
        .filter(|e| matches!(e, AssetEvent::Modified { .. }))
        .count();
    let bufs = buf_ev
        .read()
        .filter(|e| matches!(e, AssetEvent::Modified { .. }))
        .count();
    if test.calm < 10 {
        let n = ch.entities.len();
        let busy = !(ch.loads.is_empty() && ch.tasks.is_empty()) || n == 0 || n != test.last;
        test.last = n;
        test.calm = if busy { 0 } else { test.calm + 1 };
        if test.calm == 10 {
            println!("世界畫好了：畫面上有 {n} 塊區塊");
        }
        return;
    }
    if test.frame < 60 {
        test.need += need.changed.len();
        test.mat_changed += mats;
        test.buf_changed += bufs;
    }
    test.frame += 1;
    if test.frame == 60 {
        println!(
            "60 幀：材質被當成改過 {} 次、buffer {} 次",
            test.mat_changed, test.buf_changed
        );
        println!("60 幀：一共 {} 個實體要重新準備", test.need);
    }
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    // 黃昏：t = 0.3 + 幀 / 600 走到 0.74，太陽快要下山
    if test.frame == 264 {
        println!(
            "截圖時一天走到 {:.2}（黃昏）",
            0.3 + test.frame as f32 / 600.0
        );
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if test.frame == 294 {
        exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((StreamPlugin, MaterialPlugin::<SkyMaterial>::default()))
        .init_resource::<Test>()
        .add_systems(PostStartup, setup)
        .add_systems(
            Update,
            (swap, day_night).run_if(resource_exists::<SkyParams>),
        )
        .add_systems(Last, count)
        .run();
}
