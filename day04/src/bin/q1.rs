//! Day 4 題 1：一個遊戲時鐘
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code)]

use bevy::prelude::*;

/// 現在是第幾天、一天裡的哪個時候。tod 是 0..1：0 是半夜、0.5 是中午（跟 voxel-Bevy 一樣）
#[derive(Resource)]
struct Clock {
    day: u32,
    tod: f32,
}

impl Default for Clock {
    /// 第 1 天早上 6 點
    fn default() -> Self {
        Clock { day: 1, tod: 0.25 }
    }
}

/// 每一幀過 6 個小時（0.25 天）；過了半夜就是下一天
fn tick(mut clock: ResMut<Clock>) {
    todo!("題 1：clock.tod 加 0.25；大於等於 1 的時候減 1、clock.day 加 1")
}

/// 每一幀最後：印出現在幾點
fn report(clock: Res<Clock>) {
    todo!("題 1：印出「第 1 天 12:00」這樣的一行，小時是 clock.tod * 24")
}

/// 做出這一題的 App
fn build() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    todo!(
        "題 1：用 init_resource 放進 Clock（會用 Default 做出第一份），把 tick 加進 Update、report 加進 Last，再回傳 app"
    )
}

fn main() {
    let mut app = build();
    for _ in 0..5 {
        app.update();
    }
}
