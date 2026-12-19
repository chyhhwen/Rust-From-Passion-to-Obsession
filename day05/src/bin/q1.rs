//! Day 5 題 1：把時間和天氣綁成一包
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些東西用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code, unused_imports)]

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Resource)]
struct Clock {
    day: u32,
    tod: f32,
}

#[derive(Resource)]
struct Weather {
    rain: bool,
}

// 題 1：在這裡定義 Env：
//
//   #[derive(SystemParam)]
//   struct Env<'w> { clock: Res<'w, Clock>, weather: Res<'w, Weather> }
//
// 再替它寫一個方法 fn describe(&self) -> String，回傳「第 1 天 06:00，晴天」這樣的字串
// （下雨的話是「下雨」）。

/// 這個系統應該只收一個參數：env: Env
fn report() {
    todo!("題 1：把參數改成 env: Env，印出 env.describe()")
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Clock { day: 1, tod: 0.25 })
        .insert_resource(Weather { rain: false })
        .add_systems(Update, report);
    app.update();

    // 換成下雨天，再跑一幀
    app.world_mut().resource_mut::<Weather>().rain = true;
    app.update();
}
