//! Day 29 題 3（挑戰）參考解答
//!
//! 執行：cargo test --example q3 -- --test-threads=1
//!
//! 拆開之後才測得到：題 2 的 dig.rs 不碰視窗，可以直接拿來測（第 26 天）。
//! 這個檔用 `#[path]` 借題 2 的 dig.rs，在平地上測挖、放、跨區塊。

#[allow(dead_code)]
#[path = "../q2/dig.rs"]
mod dig;

fn main() {
    println!("這一題是測試，請用：cargo test --example q3 -- --test-threads=1");
}

#[cfg(test)]
mod tests {
    use super::dig::{Edits, act};
    use day29::block::{AIR, STONE};
    use day29::physics::Player;
    use day29::stream::{Chunks, Map};
    use day29::walk::Look;
    use day29::world::{CW, Chunk, World};

    /// 平地：原點旁邊 3 × 3 塊區塊，y = 0 到 10 是石頭（第 26 天題 2）
    fn flat() -> Map {
        let mut w = World::default();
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
        Map(w)
    }

    /// 站在 (x, 11, z)，往 yaw 的方向、低頭 pitch
    fn me(x: f32, z: f32, yaw: f32, pitch: f32) -> (Player, Look) {
        (Player::new([x, 11.0, z]), Look { yaw, pitch })
    }

    /// 往前低頭看（yaw 0 是看 -z）：挖掉前面地上那一格，再放回石頭
    #[test]
    fn dig_then_place() {
        let (mut map, mut ch, mut ed) = (flat(), Chunks::default(), Edits::default());
        let (p, look) = me(4.5, 4.5, 0.0, -0.8);
        let (at, old) = act(&mut map, &mut ch, &mut ed, &p, &look, true).unwrap();
        assert_eq!(old, STONE);
        assert_eq!(at[1], 10, "挖的是地面那一層");
        assert_eq!(map.0.get(at[0], at[1], at[2]), AIR);
        assert_eq!((ed.dug, ed.placed), (1, 0));
        let (back, _) = act(&mut map, &mut ch, &mut ed, &p, &look, false).unwrap();
        assert_eq!(back, at, "看著挖出來的洞，放的石頭剛好補回去");
        assert_eq!(map.0.get(at[0], at[1], at[2]), STONE);
    }

    /// 低頭看自己腳下：要放的那一格就是自己站的地方，不能放
    #[test]
    fn cannot_place_inside_me() {
        let (mut map, mut ch, mut ed) = (flat(), Chunks::default(), Edits::default());
        let (p, look) = me(4.5, 4.5, 0.0, -1.55);
        assert!(act(&mut map, &mut ch, &mut ed, &p, &look, false).is_none());
        assert_eq!(ed.placed, 0);
    }

    /// 看天空：什麼都碰不到
    #[test]
    fn nothing_in_the_sky() {
        let (mut map, mut ch, mut ed) = (flat(), Chunks::default(), Edits::default());
        let (p, look) = me(4.5, 4.5, 0.0, 1.0);
        assert!(act(&mut map, &mut ch, &mut ed, &p, &look, true).is_none());
    }

    /// 挖在區塊的邊上（x = 15）：自己那塊和隔壁那塊都要重畫，只有自己那塊要存檔
    #[test]
    fn edge_redraws_neighbor() {
        let (mut map, mut ch, mut ed) = (flat(), Chunks::default(), Edits::default());
        // 站在 x = 14.5 往 +x 看（yaw -π/2）、低頭：挖到 x = 15 那一格
        let (p, look) = me(14.5, 4.5, -std::f32::consts::FRAC_PI_2, -0.9);
        let (at, _) = act(&mut map, &mut ch, &mut ed, &p, &look, true).unwrap();
        assert_eq!(at[0], 15);
        assert!(ch.pending.contains(&(0, 0)) && ch.pending.contains(&(1, 0)));
        assert_eq!(ed.dirty.iter().copied().collect::<Vec<_>>(), [(0, 0)]);
    }
}
