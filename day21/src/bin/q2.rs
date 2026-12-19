//! Day 21 題 2：排隊的存檔
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day21::block::solid;
use day21::block::{AIR, STONE};
use day21::save::{Save, chunk_path, decode, encode, write};
use day21::terrain::generate;
use day21::world::{CH, CHUNK_LEN, Chunk};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, Once};
use std::thread;
use std::time::{Duration, Instant};

/// 一件要寫的事：寫到哪、寫什麼
type Job = (PathBuf, Arc<Vec<u8>>);

/// 等著寫的，照排進來的順序。正在寫的那個留在最前面，寫完才拿掉（這樣才讀得到）
static QUEUE: LazyLock<Mutex<VecDeque<Job>>> = LazyLock::new(Mutex::default);
/// 清單有變（多了要寫的、寫完一個）
static CHANGED: Condvar = Condvar::new();

fn queue() -> MutexGuard<'static, VecDeque<Job>> {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner())
}

/// 交給背景寫，馬上回來。第一次呼叫時才開寫檔的執行緒
fn later(path: PathBuf, bytes: Vec<u8>) {
    todo!("第一次呼叫時 spawn writer（用 Once），把工作放進 QUEUE 後面，notify_all")
}

/// 背景的執行緒：清單空了就睡，有東西就拿最前面的寫，寫完才從清單拿掉
fn writer() {
    todo!("清單空了就 wait；拿最前面的一份（clone），放開鎖再寫；寫完才 pop_front、notify_all")
}

/// 等排著的都寫完
fn flush() {
    let mut q = queue();
    while !q.is_empty() {
        q = CHANGED.wait(q).unwrap_or_else(|e| e.into_inner());
    }
}

/// 還在清單裡、沒寫完的那份（有好幾份就拿最新的）
fn waiting(path: &Path) -> Option<Arc<Vec<u8>>> {
    todo!("從清單後面往前找同一個路徑的，拿最新的一份")
}

/// 讀檔：先看清單，沒有才讀硬碟
fn read(path: &Path) -> Option<Vec<u8>> {
    match waiting(path) {
        Some(b) => Some(b.to_vec()),
        None => std::fs::read(path).ok(),
    }
}

fn bytes_of(c: &Chunk) -> Vec<u8> {
    encode(&Save {
        blocks: c.blocks.clone(),
        flow: vec![0; CHUNK_LEN],
        crops: BTreeMap::new(),
    })
}

/// 要挖的那一格：區塊 (0, 0) 裡 (5, 5) 那一欄最上面的實心方塊
fn spot(c: &Chunk) -> (i32, i32, i32) {
    let y = (0..CH).rev().find(|&y| solid(c.get(5, y, 5))).unwrap();
    (5, y, 5)
}

/// 讀回來的區塊，那一格是不是空氣（挖過了沒）
fn dug(b: Option<Vec<u8>>, at: (i32, i32, i32)) -> Option<bool> {
    let s = decode(&b?)?;
    Some(s.blocks[Chunk::idx(at.0, at.1, at.2)] == AIR)
}

fn main() {
    let dir = std::env::temp_dir().join("mini-day21-q2");
    let _ = std::fs::remove_dir_all(&dir);
    let path = chunk_path(&dir, (0, 0));
    let mut c = generate((0, 0), 1);
    let at = spot(&c);
    write(&path, &bytes_of(&c)).unwrap();
    println!(
        "存了一次，{at:?} 挖過了嗎：{:?}",
        dug(std::fs::read(&path).ok(), at)
    );

    c.set(at.0, at.1, at.2, AIR);
    let t = Instant::now();
    later(path.clone(), bytes_of(&c));
    let us = t.elapsed().as_micros();
    println!("挖掉 {at:?}，交給背景存：花了 {us} 微秒");
    println!(
        "馬上直接讀硬碟：挖過了嗎 {:?}",
        dug(std::fs::read(&path).ok(), at)
    );
    println!("馬上先看清單再讀：挖過了嗎 {:?}", dug(read(&path), at));

    // 同一塊又改了一次：清單裡有兩份，要拿最新的
    c.set(at.0, at.1, at.2, STONE);
    later(path.clone(), bytes_of(&c));
    let n = queue().len();
    println!(
        "又填回去：清單裡 {n} 份，先看清單再讀：挖過了嗎 {:?}",
        dug(read(&path), at)
    );
    let t = Instant::now();
    flush();
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    let n = queue().len();
    println!(
        "flush 等了 {ms:.0} ms，清單剩 {n} 份；硬碟上：挖過了嗎 {:?}",
        dug(std::fs::read(&path).ok(), at)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
