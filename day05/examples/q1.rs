//! Day 5 題 1 參考解答
//!
//! 執行：cargo run --example q1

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

/// 時間和天氣綁成一包。系統收 Env，Bevy 就會把 Clock 和 Weather 都準備好
///
/// 'w 是「從世界（World）借來的資料能用多久」，Res、ResMut、Query 都要帶著它
#[derive(SystemParam)]
struct Env<'w> {
    clock: Res<'w, Clock>,
    weather: Res<'w, Weather>,
}

impl Env<'_> {
    fn describe(&self) -> String {
        let hour = (self.clock.tod * 24.0) as u32;
        let sky = if self.weather.rain {
            "下雨"
        } else {
            "晴天"
        };
        format!("第 {} 天 {hour:02}:00，{sky}", self.clock.day)
    }
}

fn report(env: Env) {
    println!("{}", env.describe());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Clock { day: 1, tod: 0.25 })
        .insert_resource(Weather { rain: false })
        .add_systems(Update, report);
    app.update();

    // 換成下雨天，再跑一幀。world_mut() 讓 main 直接碰到 Bevy 的世界，測試時很好用
    app.world_mut().resource_mut::<Weather>().rain = true;
    app.update();
}
