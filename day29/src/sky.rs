//! 天色會變的方塊（第 28 天題 2）：天空的亮度、霧的顏色、眼睛的位置放在共用的 storage buffer，
//! 每幀只改 buffer，材質不碰。
//!
//! 用法：app.add_plugins((StreamPlugin, SkyPlugin))。一天走多快、現在幾點在 `Res<Clock>`。

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;

use crate::stream::Chunks;
use crate::tex::LitMaterial;

/// 有天色和霧的方塊材質：天空的參數不在材質裡，只放 buffer 的 handle
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct SkyMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    pub tex: Handle<Image>,
    #[storage(2, read_only)]
    pub sky: Handle<ShaderBuffer>,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }
}

/// 天空的參數，跟著色器的 struct Sky 一樣的順序
#[derive(Clone, Copy, Default)]
pub struct SkyU {
    pub light: Vec4,
    pub fog: Vec4,
    pub eye: Vec4,
}

impl SkyU {
    pub fn words(&self) -> [Vec4; 3] {
        [self.light, self.fog, self.eye]
    }
}

#[derive(Resource)]
pub struct SkyParams {
    pub u: SkyU,
    pub buf: Handle<ShaderBuffer>,
    pub mat: Handle<SkyMaterial>,
}

impl SkyParams {
    /// 寫進 buffer：大小不變，Bevy 沿用同一個 GPU buffer
    pub fn upload(&self, buffers: &mut Assets<ShaderBuffer>) {
        if let Some(mut b) = buffers.get_mut(&self.buf) {
            b.clear();
            b.extend_from_slice(&self.u.words());
        }
    }
}

/// 現在幾點（0 半夜、0.5 中午）、一秒走幾天
#[derive(Resource)]
pub struct Clock {
    pub t: f32,
    pub speed: f32,
}

impl Default for Clock {
    /// 早上 8 點出發，一天 4 分鐘
    fn default() -> Self {
        Clock {
            t: 0.33,
            speed: 1.0 / 240.0,
        }
    }
}

/// 一天的第 t 個時刻：天空多亮、霧是什麼顏色
pub fn sky_at(t: f32) -> (f32, Vec3) {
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
    let tex = lit.get(&ch.mat).unwrap().tex.clone();
    let mat = materials.add(SkyMaterial {
        tex,
        sky: buf.clone(),
    });
    commands.insert_resource(SkyParams { u, buf, mat });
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

/// 每幀：時間往前走，算天色，寫進 buffer，畫面的底色也跟著換
fn day_night(
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut sky: ResMut<SkyParams>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut clear: ResMut<ClearColor>,
    cam: Single<&GlobalTransform, With<Camera3d>>,
) {
    clock.t = (clock.t + clock.speed * time.delta_secs()).fract();
    let (light, fog) = sky_at(clock.t);
    let eye = cam.translation();
    sky.u = SkyU {
        light: Vec4::new(light, 0.0, 0.0, 0.0),
        fog: fog.extend(40.0),
        eye: eye.extend(1.0 / 60.0),
    };
    sky.upload(&mut buffers);
    clear.0 = Color::srgb(fog.x, fog.y, fog.z);
}

/// 天色：材質換成 SkyMaterial，每幀照 `Clock` 寫天空的參數
pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default())
            .init_resource::<Clock>()
            .add_systems(PostStartup, setup)
            .add_systems(
                Update,
                (swap, day_night).run_if(resource_exists::<SkyParams>),
            );
    }
}
