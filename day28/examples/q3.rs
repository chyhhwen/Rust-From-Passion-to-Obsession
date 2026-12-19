//! Day 28 題 3（挑戰）參考解答
//!
//! 執行：MINI_SHOT=shot.png cargo run --example q3
//!
//! 改之前、改之後：同一個天色會變的世界，天空的參數放在三種地方，每幀都改，各跑 120 幀：
//! 1. 放在材質的 uniform，大家共用一份材質；
//! 2. 放在材質的 uniform，每個實體一份材質（像 voxel-Bevy 的每隻角色）；
//! 3. 放在題 2 的 storage buffer。
//!
//! 量平均每幀幾毫秒、主世界花幾毫秒、要重新準備的實體。畫面上只有幾十塊區塊，
//! 另外藏 1000 份在地底下（看不到、不用畫），模擬 voxel-Bevy 的三百多塊區塊加上怪物、動物。

use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::pbr::EntitiesNeedingSpecialization;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::shader::ShaderRef;
use day28::stream::{Chunks, StreamPlugin};
use day28::tex::LitMaterial;

/// 天空的參數：三個 vec4。放進 uniform 要能 ShaderType
#[derive(ShaderType, Clone, Copy, Default)]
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

/// 改之前：參數在材質裡
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct InMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    tex: Handle<Image>,
    #[uniform(2)]
    sky: SkyU,
}

impl Material for InMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky_u.wesl".into()
    }
}

/// 改之後：參數在共用的 buffer，材質裡只有 handle
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct BufMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    tex: Handle<Image>,
    #[storage(2, read_only)]
    sky: Handle<ShaderBuffer>,
}

impl Material for BufMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }
}

#[derive(Resource)]
struct Sky {
    u: SkyU,
    buf: Handle<ShaderBuffer>,
    in_mat: Handle<InMaterial>,
    buf_mat: Handle<BufMaterial>,
}

/// 一天的第 t 個時刻：天空多亮、霧是什麼顏色（跟題 2 一樣）
fn sky_at(t: f32) -> (f32, Vec3) {
    let sun = (t * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2).sin();
    let day = (sun * 0.5 + 0.5).clamp(0.0, 1.0);
    let night = Vec3::new(0.05, 0.07, 0.15);
    let noon = Vec3::new(0.55, 0.7, 0.9);
    let dusk = Vec3::new(0.95, 0.55, 0.35);
    let glow = (1.0 - sun.abs() * 3.0).clamp(0.0, 1.0);
    (
        0.2 + 0.8 * day,
        night.lerp(noon, day).lerp(dusk, glow * 0.6),
    )
}

/// 現在跑到哪一段：0 等世界讀好；1、3、5 量；2、4 換材質；6 截圖、結束
#[derive(Resource, Default)]
struct Test {
    phase: u32,
    calm: u32,
    last: usize,
    frame: u32,
    ms: Vec<f32>,
    cpu: Vec<f32>,
    need: usize,
}

fn setup(
    mut commands: Commands,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut ins: ResMut<Assets<InMaterial>>,
    mut bufs: ResMut<Assets<BufMaterial>>,
    ch: Res<Chunks>,
    lit: Res<Assets<LitMaterial>>,
) {
    let u = SkyU::default();
    let buf = buffers.add(ShaderBuffer::new(
        u.words().to_vec(),
        RenderAssetUsages::default(),
    ));
    let tex = lit.get(&ch.mat).unwrap().tex.clone();
    let in_mat = ins.add(InMaterial {
        tex: tex.clone(),
        sky: u,
    });
    let buf_mat = bufs.add(BufMaterial {
        tex,
        sky: buf.clone(),
    });
    commands.insert_resource(Sky {
        u,
        buf,
        in_mat,
        buf_mat,
    });
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(8.0, 60.0, 8.0).looking_at(Vec3::new(30.0, 20.0, 30.0), Vec3::Y),
    ));
}

/// 剛放上畫面的區塊：先用共用的那一份 InMaterial
fn swap(
    mut commands: Commands,
    q: Query<Entity, Added<MeshMaterial3d<LitMaterial>>>,
    sky: Res<Sky>,
) {
    for e in &q {
        commands
            .entity(e)
            .remove::<MeshMaterial3d<LitMaterial>>()
            .insert(MeshMaterial3d(sky.in_mat.clone()));
    }
}

/// 每幀算天色；第 1、3 段寫進每一份 InMaterial（get_mut），第 5 段寫進 buffer
fn day_night(
    mut sky: ResMut<Sky>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut ins: ResMut<Assets<InMaterial>>,
    mut clear: ResMut<ClearColor>,
    test: Res<Test>,
    cam: Single<&Transform, With<Camera3d>>,
) {
    let t = 0.3 + test.frame as f32 / 600.0;
    let (light, fog) = sky_at(t);
    sky.u = SkyU {
        light: Vec4::new(light, 0.0, 0.0, 0.0),
        fog: fog.extend(40.0),
        eye: cam.translation.extend(1.0 / 60.0),
    };
    clear.0 = Color::srgb(fog.x, fog.y, fog.z);
    match test.phase {
        1 | 3 => {
            for (_, m) in ins.iter_mut() {
                m.sky = sky.u;
            }
        }
        5 => {
            if let Some(mut b) = buffers.get_mut(&sky.buf) {
                b.clear();
                b.extend_from_slice(&sky.u.words());
            }
        }
        _ => {}
    }
}

/// 這一幀主世界從 First 開始的時間：遊戲邏輯和準備要送去畫的東西（不含畫圖本身）
#[derive(Resource)]
struct Start(Instant);

fn start(mut s: ResMut<Start>) {
    s.0 = Instant::now();
}

const NAMES: [&str; 3] = [
    "共用一份材質，每幀改它",
    "每個一份材質，每幀全部改",
    "參數在共用的 buffer",
];

#[allow(clippy::too_many_arguments)]
fn measure(
    mut commands: Commands,
    mut test: ResMut<Test>,
    ch: Res<Chunks>,
    sky: Res<Sky>,
    (time, st): (Res<Time<Real>>, Res<Start>),
    (need_in, need_buf): (
        Res<EntitiesNeedingSpecialization<InMaterial>>,
        Res<EntitiesNeedingSpecialization<BufMaterial>>,
    ),
    users: Query<(Entity, &Mesh3d), With<MeshMaterial3d<InMaterial>>>,
    (mut ins, bufs): (ResMut<Assets<InMaterial>>, Res<Assets<BufMaterial>>),
    mut exit: MessageWriter<AppExit>,
) {
    match test.phase {
        0 => {
            let n = ch.entities.len();
            let busy = !(ch.loads.is_empty() && ch.tasks.is_empty()) || n == 0 || n != test.last;
            test.last = n;
            test.calm = if busy { 0 } else { test.calm + 1 };
            if test.calm == 10 {
                // 藏 1000 份在地底下，跟畫面上的區塊用同一份材質
                let meshes: Vec<Mesh3d> = users.iter().map(|(_, m)| m.clone()).collect();
                for i in 0..1000 {
                    let m = meshes[i % meshes.len()].clone();
                    commands.spawn((
                        m,
                        MeshMaterial3d(sky.in_mat.clone()),
                        Transform::from_xyz(i as f32 * 16.0, -1000.0, 0.0),
                    ));
                }
                println!("世界畫好了：畫面上有 {n} 塊區塊，地底下另外藏 1000 份");
                test.phase = 1;
                test.frame = 0;
            }
        }
        1 | 3 | 5 => {
            // 前 10 幀不算：剛換過東西，Bevy 還在準備
            if test.frame >= 10 {
                test.ms.push(time.delta_secs() * 1000.0);
                test.cpu.push(st.0.elapsed().as_secs_f32() * 1000.0);
                test.need += need_in.changed.len() + need_buf.changed.len();
            }
            test.frame += 1;
            if test.frame == 130 {
                let avg = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
                let (ms, cpu) = (std::mem::take(&mut test.ms), std::mem::take(&mut test.cpu));
                println!(
                    "{}：材質 {} 份，平均每幀 {:.1} ms（主世界 {:.1} ms），每幀 {} 個實體要重新準備",
                    NAMES[(test.phase / 2) as usize],
                    if test.phase == 5 {
                        bufs.len()
                    } else {
                        ins.len()
                    },
                    avg(&ms),
                    avg(&cpu),
                    test.need / 120
                );
                test.need = 0;
                test.phase += 1;
                test.frame = 0;
            }
        }
        2 => {
            // 每個實體換成自己的一份（內容一樣）
            let one = ins.get(&sky.in_mat).unwrap().clone();
            for (e, _) in &users {
                commands
                    .entity(e)
                    .insert(MeshMaterial3d(ins.add(one.clone())));
            }
            test.phase = 3;
        }
        4 => {
            // 全部換成參數在 buffer 的材質，舊的材質丟掉
            for (e, _) in &users {
                commands
                    .entity(e)
                    .remove::<MeshMaterial3d<InMaterial>>()
                    .insert(MeshMaterial3d(sky.buf_mat.clone()));
            }
            test.phase = 5;
        }
        _ => {
            test.frame += 1;
            let Ok(path) = std::env::var("MINI_SHOT") else {
                return;
            };
            if test.frame == 2 {
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path));
            }
            if test.frame == 30 {
                exit.write(AppExit::Success);
            }
        }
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
        .add_plugins((
            StreamPlugin,
            MaterialPlugin::<InMaterial>::default(),
            MaterialPlugin::<BufMaterial>::default(),
        ))
        .init_resource::<Test>()
        .insert_resource(Start(Instant::now()))
        .add_systems(First, start)
        .add_systems(PostStartup, setup)
        .add_systems(Update, (swap, day_night).run_if(resource_exists::<Sky>))
        .add_systems(Last, measure.run_if(resource_exists::<Sky>))
        .run();
}
