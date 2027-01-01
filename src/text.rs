//! 파일을 글로 바꾸고, 글을 화면에 놓을 문단으로 나눈다.

use crate::lang::t;
use crate::tf;
use crate::chapter::Chapter;
use encoding_rs::{Encoding, EUC_KR, UTF_16BE, UTF_16LE, UTF_8};

/// 연 파일. 읽던 위치는 모두 `raw` 의 바이트 위치로 적는다. 글을 정리해 보든 그대로 보든 같은 곳을 가리킨다.
pub struct Book {
    pub raw: String,
    pub enc: &'static Encoding,
    /// 전자책이 스스로 가진 목차
    pub toc: Vec<Chapter>,
    pub epub: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Body, Head, Blank, /// 너무 긴 문단을 화면에 놓으려고 나눈 뒷부분
    Cont }

#[derive(Clone, Debug)]
pub struct Para {
    pub text: String,
    pub kind: Kind,
    /// 앞 문단과 띄울 정도. 0 붙임, 1 문단 사이, 2 장면이 바뀌는 곳
    pub gap: u8,
    /// (이 문단의 바이트 위치, 원래 글의 바이트 위치). 다음 항목 전까지는 나란히 간다.
    pub map: Vec<(u32, usize)>,
}
impl Para {
    pub fn start(&self) -> usize { self.map.first().map_or(0, |m| m.1) }
    /// 문단 안의 위치 → 원래 글의 위치
    pub fn raw(&self, at: usize) -> usize {
        let i = self.map.partition_point(|m| m.0 as usize <= at).max(1) - 1;
        self.map.get(i).map_or(0, |m| m.1 + (at - (m.0 as usize).min(at)))
    }
    /// 원래 글의 위치 → 문단 안의 위치
    pub fn local(&self, raw: usize) -> usize {
        let i = self.map.partition_point(|m| m.1 <= raw).max(1) - 1;
        let Some(&(p, r)) = self.map.get(i) else { return 0 };
        let end = self.map.get(i + 1).map_or(self.text.len(), |m| m.0 as usize);
        let mut at = (p as usize + raw.saturating_sub(r)).min(end).min(self.text.len());
        while !self.text.is_char_boundary(at) { at -= 1 }
        at
    }
}

/// 글자표를 가려 글로 바꾼다.
pub fn decode(b: &[u8]) -> (String, &'static Encoding) {
    let done = |e: &'static Encoding| (lines(&e.decode(b).0), e);
    if let Some((e, _)) = Encoding::for_bom(b) { return done(e) }
    // 앞머리 표시가 없는 UTF-16. 한글 글에도 빈칸과 줄바꿈이 있어 한쪽 자리에만 0 이 몰린다.
    let head = &b[..b.len().min(8192) & !1];
    let zero = |odd: usize| head.iter().skip(odd).step_by(2).filter(|&&x| x == 0).count();
    let (even, odd) = (zero(0), zero(1));
    if even + odd > head.len() / 100 && head.len() >= 4 { return done(if odd >= even { UTF_16LE } else { UTF_16BE }) }
    if let Ok(s) = std::str::from_utf8(b) { return (lines(s), UTF_8) }
    // 몇 글자가 깨진 파일도 있어, 못 읽는 글자가 적은 쪽을 고른다.
    let bad = |e: &'static Encoding| { let s = e.decode_without_bom_handling(b).0; let n = s.chars().filter(|&c| c == '\u{FFFD}').count(); (n, s) };
    let (u, k) = (bad(UTF_8), bad(EUC_KR));
    if u.0 < k.0 { (lines(&u.1), UTF_8) } else { (lines(&k.1), EUC_KR) }
}
/// 줄바꿈을 하나로 맞춘다.
fn lines(s: &str) -> String {
    let s = s.strip_prefix('\u{FEFF}').unwrap_or(s);
    if s.contains(['\r', '\0', '\u{2028}', '\u{2029}', '\u{C}']) { s.replace("\r\n", "\n").replace(['\r', '\u{2028}', '\u{2029}', '\u{C}'], "\n").replace('\0', "") } else { s.into() }
}

pub fn open(path: &std::path::Path) -> Result<Book, String> {
    let b = std::fs::read(path).map_err(|e| tf!("파일을 읽지 못했습니다.\n{e}", "Could not read the file.\n{e}"))?;
    if b.starts_with(b"PK\x03\x04") { return crate::epub::read(b) }
    if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) || b.starts_with(b"%PDF") || b.starts_with(b"HWP Document") { return Err(t("이 형식은 읽지 못합니다. txt 와 epub 을 엽니다.", "This format is not supported. Simple Reader opens txt and epub.").into()) }
    let (raw, enc) = decode(&b);
    Ok(Book { raw, enc, toc: vec![], epub: false })
}

/// 원래 모양 그대로 보일 문단들
pub fn plain(raw: &str, heads: &[Chapter]) -> Vec<Para> {
    let (mut v, mut at, mut h) = (vec![], 0, 0);
    for line in raw.split('\n') {
        while h < heads.len() && heads[h].at < at { h += 1 }
        let head = heads.get(h).is_some_and(|c| c.at <= at + line.len());
        let t = line.trim_end();
        let kind = if t.is_empty() { Kind::Blank } else if head { Kind::Head } else { Kind::Body };
        push(&mut v, Para { text: t.into(), kind, gap: 0, map: vec![(0, at)] });
        at += line.len() + 1;
    }
    v
}

const LONG: usize = 6000;
/// 문단을 넣는다. 한 문단이 아주 길면 화면에 놓기 느려 문장 끝에서 나눈다.
pub fn push(v: &mut Vec<Para>, mut p: Para) {
    while p.text.len() > LONG * 2 {
        let mut cut = LONG;
        while !p.text.is_char_boundary(cut) { cut += 1 }
        let head = &p.text[..cut];
        cut = head.rfind(". ").map(|i| i + 2).or_else(|| head.rfind(' ').map(|i| i + 1)).filter(|&i| i > LONG / 2).unwrap_or(cut);
        let mut rest = Para { text: p.text[cut..].into(), kind: Kind::Cont, gap: 0, map: vec![(0, p.raw(cut))] };
        rest.map.extend(p.map.iter().filter(|m| m.0 as usize > cut).map(|m| (m.0 - cut as u32, m.1)));
        p.text.truncate(cut);
        p.map.retain(|m| (m.0 as usize) < cut);
        v.push(p);
        p = rest;
    }
    v.push(p)
}
/// `at` 이 든 문단의 번호
pub fn find(v: &[Para], at: usize) -> usize { v.partition_point(|p| p.start() <= at).max(1) - 1 }

/// 새 파일로 저장할 글. 되도록 원래 글자표로 적고, 적지 못하는 글자가 있으면 UTF-8 로 적는다.
pub fn save(v: &[Para], enc: &'static Encoding) -> Vec<u8> {
    let mut s = String::new();
    for (i, p) in v.iter().enumerate() {
        if i > 0 && p.kind != Kind::Cont { s.push_str("\r\n") }
        if i > 0 && p.gap == 2 { s.push_str("\r\n") }
        s.push_str(&p.text);
    }
    s.push_str("\r\n");
    if enc == EUC_KR { let (b, _, bad) = enc.encode(&s); if !bad { return b.into_owned() } }
    [b"\xEF\xBB\xBF", s.as_bytes()].concat()
}
