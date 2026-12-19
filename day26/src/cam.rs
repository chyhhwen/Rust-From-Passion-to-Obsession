//! 第一週做的飛行相機（第 7 天題 3）：點畫面抓住滑鼠，WASD 走、滑鼠看、Space／Shift 上下，Esc 放開。
//!
//! 用法：app.add_plugins(CamPlugin)，再生一個 (Me::default(), Camera3d::default(), Transform::...)。

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

const MOUSE_SENS: f32 = 0.0025;
const PITCH_MAX: f32 = 1.55;
/// 每秒走幾格
const SPEED: f32 = 5.0;

/// 自己（相機）左右轉了多少（yaw）、上下看了多少（pitch）
#[derive(Component, Default)]
pub struct Me {
    pub yaw: f32,
    pub pitch: f32,
}

/// 抓滑鼠、轉視角、走路，照這個順序每一幀跑
pub struct CamPlugin;

impl Plugin for CamPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (grab_cursor, look, walk).chain());
    }
}

fn grabbed(c: &CursorOptions) -> bool {
    c.grab_mode != CursorGrabMode::None
}

/// 點畫面抓住滑鼠，Esc 放開
fn grab_cursor(
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    } else if mouse.just_pressed(MouseButton::Left) && !grabbed(&cursor) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

/// 滑鼠被抓住時才轉視角：不然在視窗外移滑鼠也會轉
fn look(
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    motion: Res<AccumulatedMouseMotion>,
    me: Single<(&mut Me, &mut Transform)>,
) {
    if !grabbed(&cursor) {
        return;
    }
    let (mut me, mut tf) = me.into_inner();
    me.yaw -= motion.delta.x * MOUSE_SENS;
    me.pitch = (me.pitch - motion.delta.y * MOUSE_SENS).clamp(-PITCH_MAX, PITCH_MAX);
    tf.rotation = Quat::from_euler(EulerRot::YXZ, me.yaw, me.pitch, 0.0);
}

/// WASD 照面向的方向走，Space 往上、Shift 往下。這次乘上經過的時間：每秒 SPEED 格
fn walk(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, me: Single<(&Me, &mut Transform)>) {
    let (me, mut tf) = me.into_inner();
    let mut mv: f32 = 0.0;
    let mut mu: f32 = 0.0;
    let mut up: f32 = 0.0;
    if keys.pressed(KeyCode::KeyW) {
        mv += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        mv -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        mu += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        mu -= 1.0;
    }
    if keys.pressed(KeyCode::Space) {
        up += 1.0;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        up -= 1.0;
    }
    let len = (mu * mu + mv * mv).sqrt();
    if len > 1.0 {
        mu /= len;
        mv /= len;
    }
    let step = SPEED * time.delta_secs();
    let (s, c) = me.yaw.sin_cos();
    tf.translation.x += (-s * mv + c * mu) * step;
    tf.translation.z += (-c * mv - s * mu) * step;
    tf.translation.y += up * step;
}
