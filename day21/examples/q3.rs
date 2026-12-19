//! Day 21 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

use day21::save::write;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, Once};
use std::thread;
use std::time::Duration;

type Job = (PathBuf, Arc<Vec<u8>>);

/// 題 2 的清單，多一個 failed：寫不進去的（硬碟滿了、檔案被別的程式佔住），下次有東西要存時再試
#[derive(Default)]
struct Queue {
    jobs: VecDeque<Job>,
    failed: Vec<Job>,
}

static QUEUE: LazyLock<Mutex<Queue>> = LazyLock::new(Mutex::default);
static CHANGED: Condvar = Condvar::new();

/// 別的執行緒拿著鎖的時候 panic 了，鎖會被標成「中毒」。清單本身沒壞，照樣拿來用
fn queue() -> MutexGuard<'static, Queue> {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner())
}

fn later(path: PathBuf, bytes: Vec<u8>) {
    static START: Once = Once::new();
    START.call_once(|| {
        thread::spawn(writer);
    });
    let q = &mut *queue();
    // 上次寫不進去的再試一次（同一個檔有新的就不用舊的了）
    let old = std::mem::take(&mut q.failed);
    q.jobs.extend(old.into_iter().filter(|j| j.0 != path));
    q.jobs.push_back((path, Arc::new(bytes)));
    CHANGED.notify_all();
}

fn writer() {
    loop {
        let mut q = queue();
        let (path, bytes) = loop {
            match q.jobs.front() {
                Some(j) => break j.clone(),
                None => q = CHANGED.wait(q).unwrap_or_else(|e| e.into_inner()),
            }
        };
        drop(q);
        // 偶爾會被佔住一下子：多試幾次
        let mut res = write(&path, &bytes);
        for _ in 0..3 {
            if res.is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(5));
            res = write(&path, &bytes);
        }
        let q = &mut *queue();
        q.jobs.pop_front();
        if let Err(e) = res {
            println!("  寫不進去 {}：{}", name(&path), e.kind());
            if !q.jobs.iter().any(|j| j.0 == path) {
                q.failed.push((path, bytes));
            }
        }
        CHANGED.notify_all();
    }
}

fn flush() {
    let mut q = queue();
    while !q.jobs.is_empty() {
        q = CHANGED.wait(q).unwrap_or_else(|e| e.into_inner());
    }
}

/// 只印最後兩層，暫存資料夾的位置每台電腦不一樣
fn name(p: &Path) -> String {
    let parent = p.parent().and_then(|d| d.file_name()).unwrap_or_default();
    format!(
        "{}/{}",
        parent.to_string_lossy(),
        p.file_name().unwrap().to_string_lossy()
    )
}

fn main() {
    let dir = std::env::temp_dir().join("mini-day21-q3");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // 有一個「檔案」佔住了 blocked 這個名字，blocked/ 底下就寫不進去
    let blocked = dir.join("blocked");
    std::fs::write(&blocked, b"x").unwrap();

    later(blocked.join("c_0_0.bin"), vec![1; 100]);
    later(dir.join("ok").join("c_1_0.bin"), vec![2; 100]);
    flush();
    let q = queue();
    println!(
        "flush 之後：等著寫 {} 個，寫不進去的 {} 個",
        q.jobs.len(),
        q.failed.len()
    );
    drop(q);

    // 把佔住名字的檔案拿掉，下次存東西時順便重試
    std::fs::remove_file(&blocked).unwrap();
    later(dir.join("ok").join("c_2_0.bin"), vec![3; 100]);
    flush();
    let q = queue();
    println!(
        "又存了一塊之後：等著寫 {} 個，寫不進去的 {} 個",
        q.jobs.len(),
        q.failed.len()
    );
    drop(q);
    let mut files: Vec<String> = ["blocked/c_0_0.bin", "ok/c_1_0.bin", "ok/c_2_0.bin"]
        .iter()
        .filter(|f| dir.join(f).exists())
        .map(|f| f.to_string())
        .collect();
    files.sort();
    println!("硬碟上有：{files:?}");

    // 有一條執行緒拿著鎖的時候 panic 了
    let r = thread::spawn(|| {
        let _q = QUEUE.lock().unwrap();
        panic!("拿著鎖的時候出事了");
    })
    .join();
    println!("那條執行緒 panic 了：{}", r.is_err());
    println!("鎖中毒了：{}", QUEUE.is_poisoned());
    println!(
        "直接 lock().unwrap() 會：{}",
        if QUEUE.lock().is_err() {
            "panic"
        } else {
            "成功"
        }
    );
    later(dir.join("ok").join("c_3_0.bin"), vec![4; 100]);
    flush();
    println!(
        "用 into_inner 拿回來照樣存：{}",
        dir.join("ok").join("c_3_0.bin").exists()
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
