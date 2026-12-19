//! Day 11 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、滑鼠看，Esc 放開滑鼠。
//! MINI_SHOT=shot.png cargo run --example q3：第 60 幀截一張圖存起來，然後結束。
//! MINI_FLIP=1：故意把三角形的頂點順序反過來。

use bevy::asset::RenderAssetUsages;
use bevy::diagnostic::FrameCount;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use day11::block::solid;
use day11::cam::{CamPlugin, Me};
use day11::terrain::generate;
use day11::world::{CH, CW, ChunkPos, World};

const STEP: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
const NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// 一個網格要的四樣東西：每個頂點的位置、法線、顏色，和三個一組的頂點編號（三角形）
#[derive(Default)]
struct MeshData {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

/// 單位方塊的第 d 面四個角：從外面看是逆時針（跟 voxel-Bevy 的 box_face 一樣）
fn box_face(d: usize) -> [[f32; 3]; 4] {
    match d {
        0 => [[1., 0., 0.], [1., 1., 0.], [1., 1., 1.], [1., 0., 1.]],
        1 => [[0., 0., 1.], [0., 1., 1.], [0., 1., 0.], [0., 0., 0.]],
        2 => [[0., 1., 0.], [0., 1., 1.], [1., 1., 1.], [1., 1., 0.]],
        3 => [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
        4 => [[1., 0., 1.], [1., 1., 1.], [0., 1., 1.], [0., 0., 1.]],
        _ => [[0., 0., 0.], [0., 1., 0.], [1., 1., 0.], [1., 0., 0.]],
    }
}

/// 方塊的顏色：草綠、泥土棕、石頭灰
fn color(b: u8) -> [f32; 4] {
    match b {
        day11::block::GRASS => [0.35, 0.65, 0.3, 1.0],
        day11::block::DIRT => [0.55, 0.4, 0.25, 1.0],
        _ => [0.5, 0.5, 0.52, 1.0],
    }
}

/// 把區塊 cp 變成網格。位置用區塊裡的座標（0..16），放上畫面時再移到區塊的位置
fn build(w: &World, cp: ChunkPos, flip: bool) -> MeshData {
    let mut m = MeshData::default();
    for y in 0..CH {
        for z in 0..CW {
            for x in 0..CW {
                let (wx, wz) = (cp.0 * CW + x, cp.1 * CW + z);
                let b = w.get(wx, y, wz);
                if !solid(b) {
                    continue;
                }
                for d in 0..6 {
                    let s = STEP[d];
                    if solid(w.get(wx + s[0], y + s[1], wz + s[2])) {
                        continue;
                    }
                    // 這一面的四個頂點從第幾個開始編號
                    let base = m.pos.len() as u32;
                    for c in box_face(d) {
                        m.pos
                            .push([x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]]);
                        m.nrm.push(NORMALS[d]);
                        m.col.push(color(b));
                    }
                    // 一個四邊形切成兩個三角形：0-1-2 和 0-2-3，順序跟頂點一樣是逆時針
                    if flip {
                        // 故意反過來：順時針。從外面看是背面，會被剔除
                        m.idx
                            .extend([base, base + 2, base + 1, base, base + 3, base + 2]);
                    } else {
                        m.idx
                            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                    }
                }
            }
        }
    }
    m
}

/// MeshData 換成 Bevy 的 Mesh：每一樣東西放進對應的頂點屬性
fn to_mesh(m: MeshData) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, m.pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, m.nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, m.col);
    mesh.insert_indices(Indices::U32(m.idx));
    mesh
}

/// 生出 5 × 5 塊地形，每一塊畫成一個網格，放在區塊的位置
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let flip = std::env::var_os("MINI_FLIP").is_some();
    let mut w = World::default();
    for cz in -3..=3 {
        for cx in -3..=3 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    // 顏色來自頂點，材質用白色，乘起來就是頂點的顏色
    let mat = materials.add(StandardMaterial {
        perceptual_roughness: 1.0,
        ..default()
    });
    let mut faces = 0;
    for cz in -2..=2 {
        for cx in -2..=2 {
            let m = build(&w, (cx, cz), flip);
            faces += m.idx.len() / 6;
            commands.spawn((
                Mesh3d(meshes.add(to_mesh(m))),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz((cx * CW) as f32, 0.0, (cz * CW) as f32),
            ));
        }
    }
    println!("25 塊一共 {faces} 面");
    commands.spawn((
        Me {
            yaw: -0.6,
            pitch: -0.35,
        },
        Camera3d::default(),
        Transform::from_xyz(-30.0, 45.0, 30.0).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            -0.6,
            -0.35,
            0.0,
        )),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 6000.0,
            ..default()
        },
        Transform::from_xyz(10.0, 30.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// MINI_SHOT 有設：第 60 幀截圖，第 90 幀結束（存圖要幾幀的時間）
fn shot(mut commands: Commands, frames: Res<FrameCount>, mut exit: MessageWriter<AppExit>) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    if frames.0 == 60 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if frames.0 == 90 {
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
        .add_plugins(CamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        // 環境光：背光的那幾面不會全黑
        .insert_resource(GlobalAmbientLight {
            brightness: 800.0,
            ..default()
        })
        .add_systems(Startup, setup)
        .add_systems(Update, shot)
        .run();
}
