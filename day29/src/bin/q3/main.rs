//! Day 29 題 3（挑戰）：拆開之後才測得到
//!
//! 執行你的練習：cargo test --bin q3 -- --test-threads=1
//! 參考解答：examples/q3/（cargo test --example q3 -- --test-threads=1）
//!
//! 拆開之後才測得到：題 2 的 dig.rs 不碰視窗，可以直接拿來測（第 26 天）。
//! 這個檔用 `#[path]` 借你在題 2 的 dig.rs（src/bin/q2/dig.rs），在平地上測挖、放、跨區塊。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

#[path = "../q2/dig.rs"]
mod dig;

fn main() {
    println!("這一題是測試，請用：cargo test --bin q3 -- --test-threads=1");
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
        todo!("往前低頭看：挖掉地面那一層（y = 10），Edits 記一次；再放回去，放的就是剛剛那一格")
    }

    /// 低頭看自己腳下：要放的那一格就是自己站的地方，不能放
    #[test]
    fn cannot_place_inside_me() {
        todo!("低頭看自己腳下（pitch -1.55）：放不下去，placed 還是 0")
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
        todo!(
            "站在 x = 14.5 往 +x 看、低頭，挖到 x = 15：(0, 0) 和 (1, 0) 都要重畫，只有 (0, 0) 要存檔"
        )
    }
}
