//! Day 5 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Component)]
struct Hp(i32);

/// 打倒了幾隻
#[derive(Resource, Default)]
struct Kills(u32);

/// 要改怪物的系統拿這個。Query 要多一個 's（系統自己的狀態），元件的參照要寫 &'static
#[derive(SystemParam)]
struct MobsMut<'w, 's> {
    kills: ResMut<'w, Kills>,
    q: Query<'w, 's, (Entity, &'static mut Hp)>,
    commands: Commands<'w, 's>,
}

impl MobsMut<'_, '_> {
    /// 每隻扣 n 點血；扣到 0 以下就拿掉，打倒的數量加一
    fn hit_all(&mut self, n: i32) {
        for (e, mut hp) in &mut self.q {
            hp.0 -= n;
            if hp.0 <= 0 {
                self.commands.entity(e).despawn();
                self.kills.0 += 1;
            }
        }
    }
}

/// 只看怪物的系統拿這個：全部都是只讀，好幾個系統可以同時拿
#[derive(SystemParam)]
struct MobsRef<'w, 's> {
    kills: Res<'w, Kills>,
    q: Query<'w, 's, &'static Hp>,
}

impl MobsRef<'_, '_> {
    fn summary(&self) -> String {
        let left: i32 = self.q.iter().map(|hp| hp.0).sum();
        format!(
            "還有 {} 隻，剩下的血 {left}，打倒 {} 隻",
            self.q.iter().count(),
            self.kills.0
        )
    }
}

fn setup(mut commands: Commands) {
    for hp in [1, 2, 3] {
        commands.spawn(Hp(hp));
    }
}

fn damage(mut mobs: MobsMut) {
    mobs.hit_all(1);
}

fn report(mobs: MobsRef) {
    println!("{}", mobs.summary());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Kills>()
        .add_systems(Startup, setup)
        .add_systems(Update, (damage, report).chain());

    for _ in 0..3 {
        app.update();
    }
}
