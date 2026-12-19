//! 走在世界裡（第 15 天題 3）：滑鼠看、WASD 走、Space 跳，相機放在眼睛。
//!
//! 用法：app.add_plugins((StreamPlugin, WalkPlugin))，再 spawn_player(...)。

use crate::block::solid;
use crate::physics::{Player, jump, step};
use crate::stream::Map;
use crate::world::{CH, World, split};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use std::f32::consts::PI;

/// 眼睛高度
pub const EYE: f32 = 1.5;
const MOUSE_SENS: f32 = 0.0025;
/// 每秒走幾格
pub const SPEED: f32 = 5.0;

/// 面向：左右轉 yaw、上下看 pitch
#[derive(Component, Default)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
}

/// 物理走了幾步
#[derive(Resource, Default)]
pub struct Steps(pub u32);

/// 有這個資源就自己往前走這麼多步，被牆擋住就跳（截圖、測試用）
#[derive(Resource)]
pub struct Auto(pub u32);

/// 生一個玩家：腳底在 pos，相機跟著他的眼睛
pub fn spawn_player(commands: &mut Commands, pos: [f32; 3], yaw: f32, pitch: f32) {
    commands.spawn((
        Player::new(pos),
        Look { yaw, pitch },
        Camera3d::default(),
        Transform::from_xyz(pos[0], pos[1] + EYE, pos[2]),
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
pub fn around_loaded(w: &World, pos: [f32; 3]) -> bool {
    let c = split(pos[0].floor() as i32, pos[2].floor() as i32).0;
    (-1..=1).all(|dz| (-1..=1).all(|dx| w.chunks.contains_key(&(c.0 + dx, c.1 + dz))))
}

/// 固定每秒 64 次（FixedUpdate）：讀鍵盤、走一個物理小步。別的系統要排在它後面時用 .after(physics)
pub fn physics(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    map: Res<Map>,
    mut steps: ResMut<Steps>,
    auto: Option<Res<Auto>>,
    me: Single<(&mut Player, &Look)>,
    mut ready: Local<bool>,
) {
    let (mut p, look) = me.into_inner();
    let w = &map.0;
    if !around_loaded(w, p.pos) {
        return;
    }
    if !*ready {
        // 第一次：站到出生點的地面上
        let (x, z) = (p.pos[0].floor() as i32, p.pos[2].floor() as i32);
        let y = (0..CH).rev().find(|&y| solid(w.get(x, y, z))).unwrap_or(0);
        p.pos[1] = y as f32 + 1.0;
        *ready = true;
    }
    let (mut mu, mut mv) = (0.0, 0.0);
    if let Some(auto) = auto {
        if steps.0 >= auto.0 {
            return;
        }
        mv = 1.0;
        // 被牆擋住（速度被歸零）就跳
        if p.on_ground && steps.0 > 10 && p.vx == 0.0 && p.vz == 0.0 {
            jump(&mut p);
        }
    } else {
        for (k, u, v) in [
            (KeyCode::KeyW, 0.0, 1.0),
            (KeyCode::KeyS, 0.0, -1.0),
            (KeyCode::KeyA, 1.0, 0.0),
            (KeyCode::KeyD, -1.0, 0.0),
        ] {
            if keys.pressed(k) {
                mu += u;
                mv += v;
            }
        }
        if keys.pressed(KeyCode::Space) {
            jump(&mut p);
        }
    }
    // 相機的 yaw = 0 是看 -z；物理的角度 0 是走 +z，所以差半圈
    step(w, &mut p, time.delta_secs(), look.yaw + PI, mu, mv, SPEED);
    steps.0 += 1;
}

/// 相機放在眼睛的位置
fn follow(me: Single<(&Player, &Look, &mut Transform)>) {
    let (p, look, mut tf) = me.into_inner();
    tf.translation = Vec3::new(p.pos[0], p.pos[1] + EYE, p.pos[2]);
    tf.rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
}

/// 走路：滑鼠看、WASD 走、Space 跳，物理在 FixedUpdate（每秒 64 次）
pub struct WalkPlugin;

impl Plugin for WalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Steps>()
            .add_systems(FixedUpdate, physics)
            .add_systems(Update, (look, follow).chain());
    }
}
