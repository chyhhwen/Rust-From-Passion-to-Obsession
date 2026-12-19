//! Day 8 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// 區塊寬（x、z 方向各幾格），跟 voxel-Bevy 一樣
const CW: i32 = 16;

/// 區塊的座標：第幾塊（x 方向、z 方向）
type ChunkPos = (i32, i32);

/// 世界座標 → (哪一個區塊, 區塊裡的 x, 區塊裡的 z)
///
/// 不能用 / 和 %：Rust 的 / 往 0 捨去，-1 / 16 是 0、-1 % 16 是 -1。
/// div_euclid 往負無限大捨去，rem_euclid 一定在 0..16 之間。
fn split(wx: i32, wz: i32) -> (ChunkPos, i32, i32) {
    (
        (wx.div_euclid(CW), wz.div_euclid(CW)),
        wx.rem_euclid(CW),
        wz.rem_euclid(CW),
    )
}

fn main() {
    for (x, z) in [
        (0, 0),
        (15, 0),
        (16, 0),
        (-1, 0),
        (-16, 0),
        (-17, 0),
        (100, -100),
    ] {
        let (cp, lx, lz) = split(x, z);
        println!("({x:>4}, {z:>4}) → 區塊 {cp:?}，區塊裡 ({lx:>2}, {lz:>2})");
    }
}
