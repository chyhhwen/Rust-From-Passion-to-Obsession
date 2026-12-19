//! Day 13 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、滑鼠看，Esc 放開滑鼠。
//! MINI_SHOT=shot.png cargo run --example q3：第 60 幀截一張圖存起來，然後結束。
//! MINI_DAY=1：白天。

use bevy::asset::RenderAssetUsages;
use bevy::diagnostic::FrameCount;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::shader::ShaderRef;
use day13::block::{AIR, TORCH, solid};
use day13::cam::{CamPlugin, Me};
use day13::mesh::{FACE_UV, NORMALS, STEP, box_face};
use day13::terrain::generate;
use day13::tex::{layer_of, texture_array};
use day13::world::{CH, CW, ChunkPos, World};
use std::collections::VecDeque;

/// 跟 ArrayMaterial 一樣，只是著色器會乘上頂點帶的光
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct LitMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    tex: Handle<Image>,
}

impl Material for LitMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/q3.wesl".into()
    }
}

/// 要算光的範圍：x、z 從 -64 到 63，包住載入的 7 × 7 塊（-48..64）
const R: i32 = 4 * CW;
const SIDE: i32 = 2 * R;

/// 範圍裡每一格的方塊、天光、火把光
struct Area {
    b: Vec<u8>,
    sky: Vec<u8>,
    torch: Vec<u8>,
}

fn aidx(x: i32, y: i32, z: i32) -> usize {
    ((y * SIDE + (z + R)) * SIDE + (x + R)) as usize
}

fn inside(x: i32, y: i32, z: i32) -> bool {
    (-R..R).contains(&x) && (0..CH).contains(&y) && (-R..R).contains(&z)
}

impl Area {
    /// 從世界抄出來，再算兩種光（題 1、題 2）
    fn new(w: &World) -> Area {
        let mut b = vec![AIR; (SIDE * SIDE * CH) as usize];
        for y in 0..CH {
            for z in -R..R {
                for x in -R..R {
                    b[aidx(x, y, z)] = w.get(x, y, z);
                }
            }
        }
        let mut a = Area {
            sky: vec![0; b.len()],
            torch: vec![0; b.len()],
            b,
        };
        a.light();
        a
    }

    fn light(&mut self) {
        // 天光：每一欄從上往下，碰到實心方塊就沒了
        for z in -R..R {
            for x in -R..R {
                let mut s = 255u8;
                for y in (0..CH).rev() {
                    let i = aidx(x, y, z);
                    if solid(self.b[i]) {
                        s = 0;
                    }
                    self.sky[i] = s;
                }
            }
        }
        // 火把光：所有火把一起擴散，一格少一級
        let mut q = VecDeque::new();
        for (i, &b) in self.b.iter().enumerate() {
            if b == TORCH {
                self.torch[i] = 14;
                q.push_back(i);
            }
        }
        while let Some(i) = q.pop_front() {
            let lv = self.torch[i].saturating_sub(1);
            if lv == 0 {
                continue;
            }
            let i32_ = i as i32;
            let (x, y, z) = (
                i32_ % SIDE - R,
                i32_ / (SIDE * SIDE),
                (i32_ % (SIDE * SIDE)) / SIDE - R,
            );
            for s in STEP {
                let (nx, ny, nz) = (x + s[0], y + s[1], z + s[2]);
                if !inside(nx, ny, nz) {
                    continue;
                }
                let ni = aidx(nx, ny, nz);
                if solid(self.b[ni]) || self.torch[ni] >= lv {
                    continue;
                }
                self.torch[ni] = lv;
                q.push_back(ni);
            }
        }
    }

    /// (x, y, z) 這一格的光：天光乘上白天的亮度，跟火把光取亮的那個。0..1
    fn light_at(&self, x: i32, y: i32, z: i32, day: f32) -> f32 {
        if y >= CH {
            return day;
        }
        if !inside(x, y, z) {
            return 0.0;
        }
        let i = aidx(x, y, z);
        let sky = self.sky[i] as f32 / 255.0 * day;
        // 火把光平方一下：離火把遠一點就暗得快，看起來才像一圈一圈的光
        let torch = (self.torch[i] as f32 / 14.0).powi(2);
        sky.max(torch)
    }
}

#[derive(Default)]
struct LitMesh {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    lay: Vec<[f32; 2]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl LitMesh {
    /// 放一面：四個頂點，光都一樣
    fn face(
        &mut self,
        at: [f32; 3],
        corners: [[f32; 3]; 4],
        d: usize,
        layer: u32,
        light: [f32; 4],
    ) {
        let base = self.pos.len() as u32;
        for (c, uv) in corners.into_iter().zip(FACE_UV) {
            self.pos.push([at[0] + c[0], at[1] + c[1], at[2] + c[2]]);
            self.nrm.push(NORMALS[d]);
            self.uv.push(uv);
            self.lay.push([layer as f32, 0.0]);
            self.col.push(light);
        }
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 一面的光：看這一面「前面」那一格（光是從那裡照過來的），太暗的留一點點
fn face_light(a: &Area, wx: i32, y: i32, wz: i32, d: usize, day: f32) -> [f32; 4] {
    let s = STEP[d];
    let l = a.light_at(wx + s[0], y + s[1], wz + s[2], day).max(0.04);
    [l, l, l, 1.0]
}

fn build(w: &World, a: &Area, cp: ChunkPos, day: f32) -> LitMesh {
    let mut m = LitMesh::default();
    for y in 0..CH {
        for z in 0..CW {
            for x in 0..CW {
                let (wx, wz) = (cp.0 * CW + x, cp.1 * CW + z);
                let b = w.get(wx, y, wz);
                let at = [x as f32, y as f32, z as f32];
                if b == TORCH {
                    // 火把：一根細細的棒子，顏色超過 1，看起來在發光
                    for d in 0..6 {
                        let c = box_face(d)
                            .map(|p| [0.42 + p[0] * 0.16, p[1] * 0.6, 0.42 + p[2] * 0.16]);
                        m.face(at, c, d, 2, [2.0, 1.4, 0.6, 1.0]);
                    }
                    continue;
                }
                if !solid(b) {
                    continue;
                }
                for (d, s) in STEP.iter().enumerate() {
                    if solid(w.get(wx + s[0], y + s[1], wz + s[2])) {
                        continue;
                    }
                    let light = face_light(a, wx, y, wz, d, day);
                    m.face(at, box_face(d), d, layer_of(b, d), light);
                }
            }
        }
    }
    m
}

fn to_mesh(m: LitMesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, m.pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, m.nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, m.uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, m.lay);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, m.col);
    mesh.insert_indices(Indices::U32(m.idx));
    mesh
}

/// 在地面上每隔 15 格插一支火把
fn place_torches(w: &mut World) -> usize {
    let mut n = 0;
    for z in (-30..=30).step_by(15) {
        for x in (-30..=30).step_by(15) {
            let top = (0..CH).rev().find(|&y| solid(w.get(x, y, z)));
            if let Some(y) = top
                && w.set(x, y + 1, z, TORCH)
            {
                n += 1;
            }
        }
    }
    n
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LitMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut clear: ResMut<ClearColor>,
) {
    let day = if std::env::var_os("MINI_DAY").is_some() {
        1.0
    } else {
        clear.0 = Color::srgb(0.02, 0.03, 0.08);
        0.12
    };
    let mut w = World::default();
    for cz in -3..=3 {
        for cx in -3..=3 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    let torches = place_torches(&mut w);
    let a = Area::new(&w);
    let lit = a.torch.iter().filter(|&&t| t > 0).count();
    println!("火把 {torches} 支，火把照到 {lit} 格");
    let mat = materials.add(LitMaterial {
        tex: images.add(texture_array()),
    });
    let mut faces = 0;
    for cz in -2..=2 {
        for cx in -2..=2 {
            let m = build(&w, &a, (cx, cz), day);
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
}

/// MINI_SHOT 有設：第 60 幀截圖，第 90 幀結束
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
        .add_plugins(MaterialPlugin::<LitMaterial>::default())
        .add_plugins(CamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, setup)
        .add_systems(Update, shot)
        .run();
}
