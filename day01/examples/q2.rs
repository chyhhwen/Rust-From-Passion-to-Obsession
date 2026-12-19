//! Day 1 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::prelude::*;

/// 背景的顏色：跟 voxel-Bevy 的 main.rs 一樣
fn sky() -> ClearColor {
    ClearColor(Color::srgb(0.55, 0.7, 0.9))
}

/// 每一幀都會被呼叫一次：這一幀剛按下 Esc，就送出「結束程式」
fn quit_on_esc(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    // pressed 是「按著」，按住不放每一幀都是 true；just_pressed 只有按下去的那一幀是 true
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

/// 開始時放一台相機。沒有相機，畫面上什麼都不會畫，背景色也不會出現
fn camera(mut commands: Commands) {
    commands.spawn(Camera3d::default());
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
        .insert_resource(sky())
        .add_systems(Startup, camera)
        .add_systems(Update, quit_on_esc)
        .run();
}
