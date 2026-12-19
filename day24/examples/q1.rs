//! Day 24 題 1 參考解答
//!
//! 執行：cargo run --example q1
//!
//! 互傳碼：把「我是誰、怎麼找到我」裝成一行字，聊天軟體貼得過去，貼壞了也認得出來。

use std::net::Ipv4Addr;
use std::time::Instant;

use str0m::{Candidate, Rtc};

const B64U: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
pub const BAD: &str = "這不是互傳碼，請整段複製再貼一次";

/// 每 3 個 byte 變 4 個字；最後不滿 3 個就少寫幾個字（不補 =）。
pub fn b64u(u: &[u8]) -> String {
    let mut s = String::new();
    for c in u.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        s.push(B64U[(n >> 18 & 63) as usize] as char);
        s.push(B64U[(n >> 12 & 63) as usize] as char);
        if c.len() > 1 {
            s.push(B64U[(n >> 6 & 63) as usize] as char);
        }
        if c.len() > 2 {
            s.push(B64U[(n & 63) as usize] as char);
        }
    }
    s
}

pub fn unb64u(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0);
    for ch in s.bytes() {
        let v = B64U.iter().position(|&b| b == ch)? as u32;
        acc = (acc << 6 | v) & 0xff_ffff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits & 255) as u8);
        }
    }
    Some(out)
}

/// 一個候選位址：對方可以試著把封包送到這裡。
#[derive(Clone, Debug, PartialEq)]
pub struct Cand {
    pub addr: Ipv4Addr,
    pub port: u16,
}

/// 一張互傳碼的內容：邀請碼（answer = false）或回覆碼（answer = true）。
#[derive(Clone, Debug, PartialEq)]
pub struct Desc {
    pub answer: bool,
    pub ufrag: String,
    pub pwd: String,
    pub fp: [u8; 32],
    pub cands: Vec<Cand>,
    pub name: String,
}

fn put_str(b: &mut Vec<u8>, s: &str) {
    let u = &s.as_bytes()[..s.len().min(255)];
    b.push(u.len() as u8);
    b.extend_from_slice(u);
}

/// 第一個 byte：高 4 位是格式版本 1，最低位是「回覆碼」。最後一個 byte 是前面全部加起來。
pub fn pack(d: &Desc) -> String {
    let mut b = vec![16 | d.answer as u8];
    put_str(&mut b, &d.ufrag);
    put_str(&mut b, &d.pwd);
    b.extend_from_slice(&d.fp);
    let cs = &d.cands[..d.cands.len().min(12)];
    b.push(cs.len() as u8);
    for c in cs {
        b.extend_from_slice(&c.addr.octets());
        b.extend_from_slice(&c.port.to_be_bytes());
    }
    let name: String = d.name.chars().take(10).collect();
    put_str(&mut b, &name);
    let sum = b.iter().fold(0u8, |s, &x| s.wrapping_add(x));
    b.push(sum);
    format!("V1{}", b64u(&b))
}

/// 照順序讀 byte，讀過頭就是壞掉的碼（不能 panic）。
struct Rd<'a> {
    u: &'a [u8],
    k: usize,
}

impl Rd<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let b = *self.u.get(self.k).ok_or(BAD)?;
        self.k += 1;
        Ok(b)
    }
    fn str(&mut self) -> Result<String, String> {
        let n = self.byte()? as usize;
        let s = self.u.get(self.k..self.k + n).ok_or(BAD)?;
        self.k += n;
        Ok(String::from_utf8_lossy(s).into_owned())
    }
}

/// 中間夾了空白或換行（聊天軟體常這樣）也要讀得回來；壞掉的碼回 Err，不 panic。
pub fn unpack(code: &str) -> Result<Desc, String> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    let u = unb64u(code.strip_prefix("V1").ok_or(BAD)?).ok_or(BAD)?;
    let (sum, body) = u.split_last().ok_or(BAD)?;
    if body.iter().fold(0u8, |s, &x| s.wrapping_add(x)) != *sum {
        return Err(BAD.into());
    }
    let mut rd = Rd { u: body, k: 0 };
    let h = rd.byte()?;
    if h >> 4 != 1 {
        return Err(BAD.into());
    }
    let ufrag = rd.str()?;
    let pwd = rd.str()?;
    let mut fp = [0u8; 32];
    for f in fp.iter_mut() {
        *f = rd.byte()?;
    }
    let mut cands = Vec::new();
    for _ in 0..rd.byte()? {
        let addr = Ipv4Addr::new(rd.byte()?, rd.byte()?, rd.byte()?, rd.byte()?);
        let port = u16::from_be_bytes([rd.byte()?, rd.byte()?]);
        cands.push(Cand { addr, port });
    }
    let name = rd.str()?;
    Ok(Desc {
        answer: h & 1 == 1,
        ufrag,
        pwd,
        fp,
        cands,
        name,
    })
}

#[allow(dead_code)]
fn main() {
    // 一個真的 str0m：帳密和指紋是它亂數做的，每次都不一樣
    let mut rtc = Rtc::new(Instant::now());
    let me = "127.0.0.1:50000".parse().unwrap();
    rtc.add_local_candidate(Candidate::host(me, "udp").unwrap());
    let creds = rtc.direct_api().local_ice_credentials();
    let fp: [u8; 32] = rtc
        .direct_api()
        .local_dtls_fingerprint()
        .bytes
        .clone()
        .try_into()
        .unwrap();
    let d = Desc {
        answer: false,
        ufrag: creds.ufrag.clone(),
        pwd: creds.pass.clone(),
        fp,
        cands: vec![Cand {
            addr: Ipv4Addr::LOCALHOST,
            port: 50000,
        }],
        name: "小明".into(),
    };
    let code = pack(&d);
    println!(
        "帳號 {} 字、密碼 {} 字、指紋 {} bytes",
        d.ufrag.len(),
        d.pwd.len(),
        d.fp.len()
    );
    println!("邀請碼 {} 字，開頭是 {}", code.len(), &code[..2]);

    // 瀏覽器用的 SDP：同樣的東西寫成一大段文字
    let mut api = rtc.sdp_api();
    api.add_channel("r".into());
    let (offer, _) = api.apply().unwrap();
    let sdp = offer.to_sdp_string();
    println!(
        "同一份資料寫成 SDP：{} 字、{} 行",
        sdp.len(),
        sdp.lines().count()
    );

    // 聊天軟體每 20 字插一個換行
    let wrapped: String = code
        .chars()
        .enumerate()
        .flat_map(|(i, c)| if i % 20 == 19 { vec![c, '\n'] } else { vec![c] })
        .collect();
    println!(
        "中間夾了 {} 個換行還讀得回來：{}",
        wrapped.matches('\n').count(),
        unpack(&wrapped) == Ok(d.clone())
    );

    // 改掉一個字：用一張固定的碼，每次跑結果才一樣
    let fixed = Desc {
        ufrag: "abcdefghijklmnop".into(),
        pwd: "0123456789abcdefghijkl".into(),
        fp: std::array::from_fn(|i| i as u8 * 7),
        ..d.clone()
    };
    let code = pack(&fixed);
    let mut broken = code.clone();
    broken.replace_range(30..31, if &code[30..31] == "A" { "B" } else { "A" });
    println!("改掉第 30 個字：{:?}", unpack(&broken));
    let (mut tried, mut missed, mut same) = (0, 0, 0);
    for k in 2..code.len() {
        for &ch in B64U {
            if code.as_bytes()[k] == ch {
                continue;
            }
            let mut b = code.clone().into_bytes();
            b[k] = ch;
            tried += 1;
            match unpack(std::str::from_utf8(&b).unwrap()) {
                Ok(x) if x == fixed => same += 1,
                Ok(_) => missed += 1,
                Err(_) => {}
            }
        }
    }
    println!(
        "每個字都換成另外 63 種：{tried} 種改法，{missed} 種讀出錯的內容，{same} 種讀出來跟原本一樣"
    );
    println!("少了最後 10 個字：{:?}", unpack(&code[..code.len() - 10]));
    println!("貼成網址：{:?}", unpack("https://example.com"));

    let long = Desc {
        name: "一二三四五六七八九十十一".into(),
        answer: true,
        ..d
    };
    let back = unpack(&pack(&long)).unwrap();
    println!("回覆碼：answer = {}，名字留下 {:?}", back.answer, back.name);
}
