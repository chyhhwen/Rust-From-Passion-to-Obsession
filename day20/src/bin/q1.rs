//! Day 20 題 1：連續的壓成一組
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]
#![allow(clippy::ptr_arg)]

use day20::terrain::generate;
use day20::world::CHUNK_LEN;

/// 「值、連續幾格」兩個位元組一組。一組最多 255 格
fn rle(out: &mut Vec<u8>, v: &[u8]) {
    todo!("一樣的值連續幾格就寫成（值、幾格）兩個 byte，一組最多 255 格")
}

/// 解一段 RLE，剛好 CHUNK_LEN 格就停；回傳內容和用掉幾個位元組。壞掉的回傳 None
fn unrle(body: &[u8]) -> Option<(Vec<u8>, usize)> {
    todo!("兩個 byte 一組解回來，剛好 CHUNK_LEN 格就停；不夠、0 格、超過的回傳 None")
}

fn main() {
    for cp in [(0, 0), (3, -2), (-5, 7)] {
        let c = generate(cp, 1);
        let mut out = Vec::new();
        rle(&mut out, &c.blocks);
        let back = unrle(&out).map(|(v, _)| v);
        println!(
            "區塊 {cp:?}：原本 {} bytes，壓完 {} bytes（{:.1}%），解回來一樣：{}",
            c.blocks.len(),
            out.len(),
            out.len() as f32 * 100.0 / c.blocks.len() as f32,
            back.as_ref() == Some(&c.blocks)
        );
    }
    // 最糟的情況：每一格都跟旁邊不一樣
    let worst: Vec<u8> = (0..CHUNK_LEN).map(|i| (i % 2) as u8).collect();
    let mut out = Vec::new();
    rle(&mut out, &worst);
    println!("每格都不一樣：壓完 {} bytes，變成兩倍", out.len());
    // 壞掉的資料
    let c = generate((0, 0), 1);
    let mut out = Vec::new();
    rle(&mut out, &c.blocks);
    println!(
        "少了最後兩個 bytes：{:?}",
        unrle(&out[..out.len() - 2]).map(|r| r.1)
    );
    let mut bad = out.clone();
    bad[1] = 0;
    println!("有一組寫著「0 格」：{:?}", unrle(&bad).map(|r| r.1));
    let mut long = out.clone();
    long.extend([7, 9]);
    println!(
        "後面多了東西：{:?}（多的不會被讀到）",
        unrle(&long).map(|r| r.1)
    );
}
