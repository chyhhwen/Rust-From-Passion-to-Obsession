//! Day 1 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::prelude::*;

fn main() {
    App::new()
        // DefaultPlugins 是 Bevy 幫你準備好的一整包外掛：視窗、鍵盤滑鼠、繪圖、聲音、時間……
        // 用 .set(...) 換掉其中一個外掛的設定，其他照預設。
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                resolution: (960, 540).into(),
                ..default()
            }),
            ..default()
        }))
        .run();
}
