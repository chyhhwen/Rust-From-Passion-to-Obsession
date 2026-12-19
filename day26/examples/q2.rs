//! Day 26 題 2 參考解答
//!
//! 執行：cargo test --example q2 -- --test-threads=1
//!
//! 把真的系統（`rules`、`sync`）放進一個空的 Bevy World 跑：不開視窗、不用 App，
//! 自己放資源、自己生一個玩家、自己把時間往前撥。

fn main() {
    println!("這一題是測試，請用：cargo test --example q2 -- --test-threads=1");
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;
    use day26::block::STONE;
    use day26::mobs::{Mob, Mobs, rules, sync};
    use day26::physics::Player;
    use day26::stream::Map;
    use day26::world::{CW, Chunk, World as Blocks};
    use std::time::Duration;

    /// 平地：原點旁邊 3 × 3 塊區塊，y = 0 到 10 是石頭
    fn flat() -> Blocks {
        let mut w = Blocks::default();
        for cz in -1..=1 {
            for cx in -1..=1 {
                let mut c = Chunk::empty();
                for y in 0..=10 {
                    for z in 0..CW {
                        for x in 0..CW {
                            c.set(x, y, z, STONE);
                        }
                    }
                }
                w.chunks.insert((cx, cz), c);
            }
        }
        w
    }

    /// 一個空的 World：地圖、怪物帳本、時間，和一個站在 (0.5, 11, 0.5) 的玩家
    fn world() -> World {
        let mut w = World::new();
        w.insert_resource(Map(flat()));
        w.insert_resource(Mobs::default());
        w.insert_resource(Time::<()>::default());
        w.spawn(Player::new([0.5, 11.0, 0.5]));
        w
    }

    /// 跑一步：時間往前 1/64 秒，跑規則，再跑 sync
    fn step(w: &mut World) {
        w.resource_mut::<Time>()
            .advance_by(Duration::from_secs_f64(1.0 / 64.0));
        w.run_system_once(rules).unwrap();
        w.run_system_once(sync).unwrap();
    }

    fn count(w: &mut World) -> usize {
        w.query::<&Mob>().iter(w).count()
    }

    /// 帳本裡新生的，sync 之後變成實體；打倒的，sync 之後拿掉
    #[test]
    fn sync_spawns_and_despawns() {
        let mut w = world();
        {
            let mut st = w.resource_mut::<Mobs>();
            let mut h = day26::mobs::Herd::alone(&mut st);
            h.add([3.0, 11.0, 0.0]);
            h.add([5.0, 11.0, 0.0]);
        }
        assert_eq!(count(&mut w), 0, "sync 之前還不是實體");
        w.run_system_once(sync).unwrap();
        assert_eq!(count(&mut w), 2);
        assert!(w.resource::<Mobs>().born.is_empty());
        w.resource_mut::<Mobs>().gone.push(0);
        w.run_system_once(sync).unwrap();
        let ids: Vec<u32> = w.query::<&Mob>().iter(&w).map(|m| m.id).collect();
        assert_eq!(ids, [1]);
    }

    /// 第 1 步生一隻，之後每 24 步再生一隻：第 25 步是第二隻
    #[test]
    fn rules_spawn_every_24_steps() {
        let mut w = world();
        step(&mut w);
        assert_eq!(count(&mut w), 1);
        for _ in 0..23 {
            step(&mut w);
        }
        assert_eq!(count(&mut w), 1, "第 24 步還沒有第二隻");
        step(&mut w);
        assert_eq!(count(&mut w), 2);
    }

    /// 怪物往你走：跑一秒（64 步），離你近了
    #[test]
    fn mobs_walk_toward_you() {
        let mut w = world();
        step(&mut w);
        let d = |w: &mut World| {
            let m = w.query::<&Mob>().iter(w).find(|m| m.id == 0).unwrap();
            m.body.pos[0].hypot(m.body.pos[2])
        };
        let before = d(&mut w);
        for _ in 0..64 {
            step(&mut w);
        }
        let after = d(&mut w);
        assert!(after < before - 2.0, "一秒只從 {before:.2} 走到 {after:.2}");
    }

    /// 走到你身邊被打：40 點血，一步一點；6 秒內一定有倒下的
    #[test]
    fn mobs_get_beaten() {
        let mut w = world();
        for _ in 0..64 * 6 {
            step(&mut w);
        }
        let st = w.resource::<Mobs>();
        assert!(st.beaten > 0, "6 秒一隻都沒倒");
        assert_eq!(
            st.made - st.beaten,
            count(&mut w) as u32,
            "生的減倒的 = 場上的"
        );
    }
}
