//! Day 15 題 3（挑戰）：走在世界裡
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 點一下畫面抓住滑鼠，WASD 走、Space 跳、滑鼠看，Esc 放開滑鼠。
//! MINI_SHOT=shot.png cargo run --bin q3：自己往前走 3 秒（撞到牆就跳），截一張圖，然後結束。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::diagnostic::FrameCount;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use day15::block::solid;
use day15::stream::{Chunks, Map, StreamPlugin, center, seen_ready};
use day15::world::{CH, World};
use std::f32::consts::PI;

/// 眼睛高度
const EYE: f32 = 1.5;
const MOUSE_SENS: f32 = 0.0025;
/// 每秒走幾格
const SPEED: f32 = 5.0;

/// 半個身體寬
const PW: f32 = 0.3;
/// 身體高
const PH: f32 = 1.6;
/// 重力：每秒往下加速幾格
const GRAV: f32 = 18.0;
/// 最快往下掉多快
const FALL_MAX: f32 = 40.0;
/// 起跳的速度
const JUMP_V: f32 = 8.0;

/// 一個盒子：(x0, x1, y0, y1, z0, z1)
type Aabb = (f32, f32, f32, f32, f32, f32);

/// 腳底中心在 pos 的身體
fn body(pos: [f32; 3]) -> Aabb {
    let [x, y, z] = pos;
    (x - PW, x + PW, y, y + PH, z - PW, z + PW)
}

/// 盒子碰到的每一格實心方塊都呼叫 f(x, y, z)。剛好貼著邊不算碰到
fn for_overlaps(w: &World, b: Aabb, mut f: impl FnMut(i32, i32, i32)) {
    let (x0, x1, y0, y1, z0, z1) = b;
    for y in y0.floor() as i32..=y1.floor() as i32 {
        for z in z0.floor() as i32..=z1.floor() as i32 {
            for x in x0.floor() as i32..=x1.floor() as i32 {
                if !solid(w.get(x, y, z)) {
                    continue;
                }
                let (xf, yf, zf) = (x as f32, y as f32, z as f32);
                // 兩個盒子重疊：三個方向都要「我的右邊 > 你的左邊，而且我的左邊 < 你的右邊」
                if x1 > xf && x0 < xf + 1.0 && y1 > yf && y0 < yf + 1.0 && z1 > zf && z0 < zf + 1.0
                {
                    f(x, y, z);
                }
            }
        }
    }
}

/// 玩家：腳底中心、水平速度、垂直速度
#[derive(Component, Clone, Debug)]
struct Player {
    pos: [f32; 3],
    vx: f32,
    vz: f32,
    g: f32,
    on_ground: bool,
    landed: bool,
}

impl Player {
    fn new(pos: [f32; 3]) -> Self {
        Player {
            pos,
            vx: 0.0,
            vz: 0.0,
            g: 0.0,
            on_ground: false,
            landed: false,
        }
    }
}

/// 這一軸（0 x、1 y、2 z）撞到東西就推出去，往哪邊推看速度 v 的方向
fn collide(w: &World, p: &mut Player, axis: usize, v: f32) {
    let mut pos = p.pos;
    let mut hit = false;
    for_overlaps(w, body(p.pos), |x, y, z| {
        hit = true;
        match axis {
            // 往上撞到天花板：頭頂退到那一格下面；往下踩到地：腳退到那一格上面
            1 if v > 0.0 => pos[1] = pos[1].min(y as f32 - PH),
            1 => pos[1] = pos[1].max(y as f32 + 1.0),
            // 往右撞：身體右邊退到牆的左邊；往左撞：身體左邊退到牆的右邊
            0 => {
                pos[0] = if v > 0.0 {
                    x as f32 - PW
                } else {
                    x as f32 + 1.0 + PW
                }
            }
            _ => {
                pos[2] = if v > 0.0 {
                    z as f32 - PW
                } else {
                    z as f32 + 1.0 + PW
                }
            }
        }
    });
    if hit && axis == 1 {
        p.g = 0.0;
        if v <= 0.0 {
            p.landed = true;
        }
    }
    p.pos = pos;
}

/// 一個物理小步（h 秒）。yaw：面向角度；mu、mv：左右、前後的輸入（-1..1）
fn step(w: &World, p: &mut Player, h: f32, yaw: f32, mu: f32, mv: f32, speed: f32) {
    let (cx, sx) = (yaw.cos(), yaw.sin());
    p.g = (p.g - GRAV * h).max(-FALL_MAX);
    // 速度往想要的速度靠：地上很快，空中很慢（跳起來保留助跑）
    let (tx, tz) = ((mu * cx + mv * sx) * speed, (-mu * sx + mv * cx) * speed);
    let k = (h * if p.on_ground { 14.0 } else { 3.0 }).min(1.0);
    p.vx += (tx - p.vx) * k;
    p.vz += (tz - p.vz) * k;
    // 一軸一軸走：先 x，撞到就推出去；再 z；最後上下
    let (vx, vz, x0, z0) = (p.vx * h, p.vz * h, p.pos[0], p.pos[2]);
    p.pos[0] += vx;
    collide(w, p, 0, vx);
    // 實際走的跟該走的不一樣，就是撞到牆了
    if (p.pos[0] - x0 - vx).abs() > 1e-6 {
        p.vx = 0.0;
    }
    p.pos[2] += vz;
    collide(w, p, 2, vz);
    if (p.pos[2] - z0 - vz).abs() > 1e-6 {
        p.vz = 0.0;
    }
    p.landed = false;
    p.pos[1] += p.g * h;
    collide(w, p, 1, p.g);
    p.on_ground = p.landed;
}

fn jump(p: &mut Player) {
    if p.on_ground {
        p.g = JUMP_V;
    }
}

/// 面向：左右轉 yaw、上下看 pitch
#[derive(Component, Default)]
struct Look {
    yaw: f32,
    pitch: f32,
}

/// 物理走了幾步（MINI_SHOT 用）
#[derive(Resource, Default)]
struct Steps(u32);

fn setup(mut commands: Commands) {
    commands.spawn((
        Player::new([8.5, CH as f32, 8.5]),
        Look {
            yaw: 2.5,
            pitch: -0.2,
        },
        Camera3d::default(),
        Transform::from_xyz(8.5, CH as f32, 8.5),
    ));
}

/// 點畫面抓住滑鼠，Esc 放開；抓住時滑鼠轉視角
fn look(
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mut me: Single<&mut Look>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    } else if mouse.just_pressed(MouseButton::Left) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
    if cursor.grab_mode == CursorGrabMode::None {
        return;
    }
    me.yaw -= motion.delta.x * MOUSE_SENS;
    me.pitch = (me.pitch - motion.delta.y * MOUSE_SENS).clamp(-1.55, 1.55);
}

/// 身邊九塊都讀好了嗎：沒讀好的地方會被當成石頭，先別動
fn around_loaded(w: &World, pos: [f32; 3]) -> bool {
    let c = day15::world::split(pos[0].floor() as i32, pos[2].floor() as i32).0;
    (-1..=1).all(|dz| (-1..=1).all(|dx| w.chunks.contains_key(&(c.0 + dx, c.1 + dz))))
}

/// 固定每秒 64 次（FixedUpdate）：讀鍵盤、走一個物理小步
fn physics(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    map: Res<Map>,
    mut steps: ResMut<Steps>,
    me: Single<(&mut Player, &Look)>,
    mut ready: Local<bool>,
) {
    todo!("身邊讀好了才動；第一次站到地面上；讀 WASD 和 Space，走一個物理小步")
}

/// 相機放在眼睛的位置
fn follow(me: Single<(&Player, &Look, &mut Transform)>) {
    todo!("相機放在腳底往上 EYE 的地方，轉向照 Look")
}

/// MINI_SHOT 有設：走完 192 步（3 秒）、看得到的都畫好了就截圖，30 幀後結束
fn shot(
    mut commands: Commands,
    steps: Res<Steps>,
    ch: Res<Chunks>,
    me: Single<(&Player, &Transform)>,
    frames: Res<FrameCount>,
    mut at: Local<Option<u32>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    let (p, tf) = me.into_inner();
    if at.is_none() && steps.0 >= 192 && seen_ready(&ch, center(tf)) {
        println!(
            "走了 {} 步：腳在 ({:.2}, {:.2}, {:.2})，在地上 {}",
            steps.0, p.pos[0], p.pos[1], p.pos[2], p.on_ground
        );
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        *at = Some(frames.0);
    }
    if at.is_some_and(|f| frames.0 >= f + 30) {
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
        .add_plugins(StreamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .init_resource::<Steps>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, physics)
        .add_systems(Update, (look, follow, shot).chain())
        .run();
}
