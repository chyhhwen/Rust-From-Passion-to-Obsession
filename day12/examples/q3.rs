//! Day 12 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、滑鼠看，Esc 放開滑鼠。
//! MINI_SHOT=shot.png cargo run --example q3：第 60 幀截一張圖存起來，然後結束。

use bevy::asset::RenderAssetUsages;
use bevy::diagnostic::FrameCount;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::shader::ShaderRef;
use day12::block::{DIRT, GRASS, STONE, solid};
use day12::cam::{CamPlugin, Me};
use day12::mesh::{NORMALS, STEP, box_face};
use day12::terrain::{generate, hash};
use day12::world::{CH, CW, ChunkPos, World};

/// 用材質陣列的材質：0 號放圖、1 號放取樣方式
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct ArrayMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    tex: Handle<Image>,
}

impl Material for ArrayMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/q3.wesl".into()
    }
}

/// 每一層 16 × 16 像素
const T: u32 = 16;
/// 四層：0 草地頂、1 草地側面、2 泥土、3 石頭
const LAYERS: u32 = 4;

/// 第 layer 層 (x, y) 這個像素的顏色。y 從上往下數
fn pixel(layer: u32, x: u32, y: u32) -> [u8; 4] {
    let grass = [90, 160, 70];
    let dirt = [130, 95, 60];
    let stone = [125, 125, 130];
    let base = match layer {
        0 => grass,
        // 側面：上面 2 到 4 排是草（每一行不一樣長，看起來像草垂下來），下面是土
        1 if y < 2 + (hash(x as i32, 0, 9) * 3.0) as u32 => grass,
        1 | 2 => dirt,
        _ => stone,
    };
    // 每個像素亮暗差一點：0.85 到 1.15 倍
    let k = 0.85 + 0.3 * hash(x as i32, y as i32 + 100 * layer as i32, 7);
    let c = |v: u8| (v as f32 * k).min(255.0) as u8;
    [c(base[0]), c(base[1]), c(base[2]), 255]
}

/// 四層疊成一張「材質陣列」：資料一層接一層排，檢視方式告訴 GPU 這是陣列
fn texture_array() -> Image {
    let mut data = Vec::with_capacity((T * T * LAYERS * 4) as usize);
    for layer in 0..LAYERS {
        for y in 0..T {
            for x in 0..T {
                data.extend(pixel(layer, x, y));
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: T,
            height: T,
            depth_or_array_layers: LAYERS,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    // 沒有這行，GPU 會把它當成一張普通的圖（只看得到第 0 層）
    img.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    // 方塊要像素風：放大時取最近的像素，不要模糊
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

/// 方塊 b 的第 d 面用第幾層（d：0 +x、1 -x、2 上、3 下、4 +z、5 -z）
fn layer_of(b: u8, d: usize) -> u32 {
    match (b, d) {
        (GRASS, 2) => 0,
        (GRASS, 3) => 2,
        (GRASS, _) => 1,
        (DIRT, _) => 2,
        (STONE, _) => 3,
        _ => 3,
    }
}

/// 一面的四個角在圖上的位置：跟 box_face 的頂點順序對齊，圖的上緣（v = 0）對著方塊的上緣
const FACE_UV: [[f32; 2]; 4] = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];

/// 比第 11 天的網格多兩樣：每個頂點在圖上的位置（uv）和用第幾層（lay）
#[derive(Default)]
struct TexMesh {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    lay: Vec<[f32; 2]>,
    idx: Vec<u32>,
}

fn build(w: &World, cp: ChunkPos) -> TexMesh {
    let mut m = TexMesh::default();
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
                    let base = m.pos.len() as u32;
                    let layer = layer_of(b, d) as f32;
                    for (c, uv) in box_face(d).into_iter().zip(FACE_UV) {
                        m.pos
                            .push([x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]]);
                        m.nrm.push(NORMALS[d]);
                        m.uv.push(uv);
                        m.lay.push([layer, 0.0]);
                    }
                    m.idx
                        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
    }
    m
}

/// 多放兩個頂點屬性：UV_0 和 UV_1。著色器的 location(2)、(3) 就是它們
fn to_mesh(m: TexMesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, m.pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, m.nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, m.uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, m.lay);
    mesh.insert_indices(Indices::U32(m.idx));
    mesh
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ArrayMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut w = World::default();
    for cz in -3..=3 {
        for cx in -3..=3 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    let tex = images.add(texture_array());
    let mat = materials.add(ArrayMaterial { tex });
    let (mut faces, mut verts) = (0, 0);
    for cz in -2..=2 {
        for cx in -2..=2 {
            let m = build(&w, (cx, cz));
            faces += m.idx.len() / 6;
            verts += m.pos.len();
            commands.spawn((
                Mesh3d(meshes.add(to_mesh(m))),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz((cx * CW) as f32, 0.0, (cz * CW) as f32),
            ));
        }
    }
    println!("25 塊一共 {faces} 面，{verts} 個頂點，每個頂點多帶 uv 和層號");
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
        .add_plugins(MaterialPlugin::<ArrayMaterial>::default())
        .add_plugins(CamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, setup)
        .add_systems(Update, shot)
        .run();
}
