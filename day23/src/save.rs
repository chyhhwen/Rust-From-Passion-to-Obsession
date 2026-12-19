//! 存檔（第 20 天）：一個改過的區塊一個檔，方塊和水各一段 RLE，再接作物；
//! 開頭寫版本（MIN1–MIN3），舊的照樣讀得進來；先寫暫存檔再改名。

use crate::terrain::generate;
use crate::world::{CHUNK_LEN, Chunk, ChunkPos};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 一個區塊要存的東西：方塊、水離源頭幾步（第 19 天）、作物長到哪裡（0..1）
#[derive(Debug, PartialEq)]
pub struct Save {
    pub blocks: Vec<u8>,
    pub flow: Vec<u8>,
    pub crops: BTreeMap<u16, f32>,
}

/// 每一版的開頭（題 2）。新的一版只能在後面加東西，舊的照樣讀得進來
const MAGIC1: &[u8; 4] = b"MIN1";
const MAGIC2: &[u8; 4] = b"MIN2";
const MAGIC3: &[u8; 4] = b"MIN3";

/// 「值、連續幾格」兩個位元組一組。一組最多 255 格
pub fn rle(out: &mut Vec<u8>, v: &[u8]) {
    let mut i = 0;
    while i < v.len() {
        let id = v[i];
        let mut run = 1;
        while run < 255 && i + run < v.len() && v[i + run] == id {
            run += 1;
        }
        out.push(id);
        out.push(run as u8);
        i += run;
    }
}

/// 解一段 RLE，剛好 CHUNK_LEN 格就停；回傳內容和用掉幾個位元組。壞掉的回傳 None
pub fn unrle(body: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut v = Vec::with_capacity(CHUNK_LEN);
    let mut used = 0;
    while v.len() < CHUNK_LEN {
        let pair = body.get(used..used + 2)?;
        let (id, run) = (pair[0], pair[1] as usize);
        if run == 0 || v.len() + run > CHUNK_LEN {
            return None;
        }
        v.extend(std::iter::repeat_n(id, run));
        used += 2;
    }
    Some((v, used))
}

/// 第三版（現在的）：方塊、水，再接作物：筆數 u16，每筆是格子編號 u16 + 長到哪裡 f32，小端序
pub fn encode(s: &Save) -> Vec<u8> {
    let mut out = MAGIC3.to_vec();
    rle(&mut out, &s.blocks);
    rle(&mut out, &s.flow);
    out.extend_from_slice(&(s.crops.len() as u16).to_le_bytes());
    for (&k, &v) in &s.crops {
        out.extend_from_slice(&k.to_le_bytes());
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// 讀檔：看開頭是第幾版，沒有的部分用預設值；有一點不對就整個不要（回傳 None）
pub fn decode(bytes: &[u8]) -> Option<Save> {
    let (body, ver) = if let Some(b) = bytes.strip_prefix(MAGIC3) {
        (b, 3)
    } else if let Some(b) = bytes.strip_prefix(MAGIC2) {
        (b, 2)
    } else {
        (bytes.strip_prefix(MAGIC1)?, 1)
    };
    let (blocks, n) = unrle(body)?;
    let mut rest = &body[n..];
    let mut flow = vec![0; CHUNK_LEN];
    if ver >= 2 {
        let (f, m) = unrle(rest)?;
        flow = f;
        rest = &rest[m..];
    }
    let mut crops = BTreeMap::new();
    if ver >= 3 {
        let (count, r) = rest.split_first_chunk::<2>()?;
        rest = r;
        for _ in 0..u16::from_le_bytes(*count) {
            let (k, r) = rest.split_first_chunk::<2>()?;
            let (v, r) = r.split_first_chunk::<4>()?;
            rest = r;
            let (k, v) = (u16::from_le_bytes(*k), f32::from_le_bytes(*v));
            // 被改壞的檔：格子超出範圍、不是數字的，跳過這一筆
            if (k as usize) < CHUNK_LEN && v.is_finite() {
                crops.insert(k, v.clamp(0.0, 1.0));
            }
        }
    }
    // 讀完要剛好用完：多出來的表示格式不對
    rest.is_empty().then_some(Save {
        blocks,
        flow,
        crops,
    })
}

/// 一個區塊一個檔
pub fn chunk_path(dir: &Path, cp: ChunkPos) -> PathBuf {
    dir.join(format!("c_{}_{}.bin", cp.0, cp.1))
}

/// 先寫暫存檔再改名：改名是一瞬間的事，存到一半當掉也不會留下壞掉的檔
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, path)
}

pub fn save_chunk(dir: &Path, cp: ChunkPos, c: &Chunk) -> io::Result<()> {
    let s = Save {
        blocks: c.blocks.clone(),
        flow: vec![0; CHUNK_LEN],
        crops: BTreeMap::new(),
    };
    write(&chunk_path(dir, cp), &encode(&s))
}

/// 讀得到、解得開就用檔案裡的，不然重新生成
pub fn load_chunk(dir: &Path, cp: ChunkPos) -> Chunk {
    match fs::read(chunk_path(dir, cp)).ok().and_then(|b| decode(&b)) {
        Some(s) => Chunk { blocks: s.blocks },
        None => generate(cp, 1),
    }
}
