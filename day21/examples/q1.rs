//! Day 21 題 1 參考解答
//!
//! 執行：cargo run --example q1

use day21::save::{chunk_path, save_chunk, write};
use day21::terrain::generate;
use day21::world::{Chunk, ChunkPos};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// 慢一點的硬碟：寫一個檔多花 1 毫秒（Windows 上防毒、OneDrive 會看一眼）
fn slow_save(dir: &Path, cp: ChunkPos, c: &Chunk) {
    thread::sleep(Duration::from_millis(1));
    save_chunk(dir, cp, c).unwrap();
}

/// 自動存檔一次要存的 16 塊
fn sixteen() -> Vec<(ChunkPos, Chunk)> {
    (0..16)
        .map(|i| ((i % 4, i / 4), generate((i % 4, i / 4), 1)))
        .collect()
}

/// 在背景開一條寫檔的執行緒，回傳送工作過去的那一頭
fn start_writer(dir: PathBuf) -> (mpsc::Sender<(ChunkPos, Chunk)>, thread::JoinHandle<usize>) {
    let (tx, rx) = mpsc::channel::<(ChunkPos, Chunk)>();
    let h = thread::spawn(move || {
        let mut n = 0;
        // 送的那一頭都丟掉了，recv 才會回傳 Err，迴圈結束
        while let Ok((cp, c)) = rx.recv() {
            slow_save(&dir, cp, &c);
            n += 1;
        }
        n
    });
    (tx, h)
}

fn main() {
    let dir = std::env::temp_dir().join("mini-day21-q1");
    let _ = std::fs::remove_dir_all(&dir);
    // 這台電腦寫一個小檔要多久
    let t = Instant::now();
    for i in 0..50 {
        write(&chunk_path(&dir, (i, 0)), &[0u8; 1200]).unwrap();
    }
    println!(
        "這台電腦寫一個小檔：平均 {:.0} 微秒",
        t.elapsed().as_secs_f64() * 1e6 / 50.0
    );

    let list = sixteen();
    let t = Instant::now();
    for (cp, c) in list {
        slow_save(&dir, cp, &c);
    }
    println!(
        "在主執行緒存 16 塊：這一幀花了 {:.1} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );

    let (tx, h) = start_writer(dir.clone());
    let list = sixteen();
    let t = Instant::now();
    for job in list {
        tx.send(job).unwrap();
    }
    println!(
        "交給背景：這一幀花了 {:.2} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    drop(tx);
    let n = h.join().unwrap();
    println!(
        "背景寫完 {n} 個檔，一共 {:.1} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
