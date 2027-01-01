//! 글을 줄로 놓고 쪽을 넘긴다. 보이는 문단만 놓아서 큰 글도 바로 열린다.

use crate::conf::Conf;
use simple_reader::text::{find, Kind, Para};
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Graphics::DirectWrite::*;

pub struct Lay { pub it: IDWriteTextLayout, /// 한 줄의 높이
    pub h: f32, /// 줄마다 시작하는 곳(UTF-16)
    starts: Vec<u32>, /// 들여쓰기로 더한 글자 수
    pre: u32, /// 들여쓰기 대신 뺀 앞 빈칸(바이트)
    lead: usize, /// 낱말이 잘리지 않게 이음표(U+2060)를 끼운 곳. 끼우기 전의 자리로 적는다
    joins: Vec<u32> }
impl Lay {
    pub fn lines(&self) -> usize { self.starts.len() }
    /// 문단 글의 바이트 자리가 놓인 글에서는 몇 번째인가(UTF-16)
    fn spot(&self, text: &str, at: usize) -> u32 { let n = self.pre + text[self.lead..at.max(self.lead)].encode_utf16().count() as u32; n + self.joins.partition_point(|&j| j <= n) as u32 }
}
/// 한글 낱말 안의 줄이 바뀔 수 있는 곳. `most` 글자보다 긴 낱말은 한 줄에 못 들어갈 수 있어 그대로 둔다.
fn joins(t: &[u16], most: usize) -> Vec<u32> {
    let hangul = |c: u16| (0xAC00..0xD7A4).contains(&c) || (0x3131..0x318F).contains(&c);
    let word = |c: u16| hangul(c) || c < 128 && (c as u8).is_ascii_alphanumeric();
    let (mut v, mut i) = (vec![], 0);
    while i < t.len() {
        let n = t[i..].iter().take_while(|&&c| word(c)).count();
        if (2..=most).contains(&n) { v.extend((i + 1..i + n).filter(|&j| hangul(t[j]) || hangul(t[j - 1])).map(|j| j as u32)) }
        i += n.max(1);
    }
    v
}

pub type At = (usize, usize);
/// 화면에 놓을 문단 하나: 번호, 첫 줄, 줄 수, 위쪽
pub struct Piece { pub para: usize, pub line: usize, pub count: usize, pub y: f32 }

pub struct View {
    pub paras: Vec<Para>,
    /// 맨 윗줄의 첫 글자(원래 글의 바이트 위치)
    pub pos: usize,
    pub top: At,
    pub width: f32, pub height: f32, pub scale: f32,
    cache: HashMap<usize, Rc<Lay>>,
    form: Option<(IDWriteTextFormat, IDWriteTextFormat, f32, f32)>,
    indent: u32, /// 낱말을 자르지 않고 줄을 바꿀 때, 한 줄에 드는 글자 수. 0 이면 글자대로 바꾼다
    words: usize,
    fac: Option<IDWriteFactory>,
}
impl View {
    pub fn new() -> View { View { paras: vec![], pos: 0, top: (0, 0), width: 100.0, height: 100.0, scale: 1.0, cache: HashMap::new(), form: None, indent: 0, words: 0, fac: None } }
    /// 글꼴이나 폭이 바뀌었다. 읽던 곳은 그대로 둔다.
    pub fn fit(&mut self, f: &IDWriteFactory, c: &Conf, width: f32, height: f32, scale: f32) {
        let size = c.size as f32 * 96.0 / 72.0;
        let h = (size * c.line as f32 / 10.0 * scale).round() / scale;
        unsafe {
            let make = |size: f32, h: f32, bold: bool| -> Result<IDWriteTextFormat> {
                let t = f.CreateTextFormat(&HSTRING::from(c.face.as_str()), None, if bold { DWRITE_FONT_WEIGHT_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL }, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("ko-kr"))?;
                t.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, h, ((h * 0.5 + size * 0.36) * scale).round() / scale)?;
                t.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                Ok(t)
            };
            let big = size * 1.15;
            let bh = (h * 1.15 * scale).round() / scale;
            if let (Ok(a), Ok(b)) = (make(size, h, c.bold), make(big, bh, true)) { self.form = Some((a, b, h, bh)) }
        }
        (self.width, self.height, self.scale) = (width.max(size * 2.0), height, scale);
        self.cache.clear();
        self.words = if c.wrap == 0 { ((self.width / size / 1.2) as usize).saturating_sub(1) } else { 0 };
        (self.indent, self.fac) = (c.indent, Some(f.clone()));
        self.settle();
    }
    pub fn set(&mut self, paras: Vec<Para>, pos: usize) { self.paras = paras; self.pos = pos; self.cache.clear(); self.settle() }

    pub fn lay(&mut self, i: usize) -> Option<Rc<Lay>> {
        if let Some(l) = self.cache.get(&i) { return Some(l.clone()) }
        let (p, form) = (self.paras.get(i)?, self.form.as_ref()?);
        let (f, h) = if p.kind == Kind::Head { (&form.1, form.3) } else { (&form.0, form.2) };
        // 들여쓰기를 고르면 글에 있던 앞 빈칸 대신 고른 만큼 띄운다.
        let (pre, lead) = if self.indent > 0 && p.kind == Kind::Body { (self.indent, p.text.len() - p.text.trim_start().len()) } else { (0, 0) };
        let t: Vec<u16> = std::iter::repeat_n(0x3000u16, pre as usize).chain(p.text[lead..].encode_utf16()).collect();
        let joins = joins(&t, self.words);
        let t = if joins.is_empty() { t } else {
            let (mut o, mut k) = (Vec::with_capacity(t.len() + joins.len()), 0);
            for (i, c) in t.into_iter().enumerate() { if joins.get(k) == Some(&(i as u32)) { o.push(0x2060); k += 1 } o.push(c) }
            o
        };
        let l = unsafe {
            let it = self.fac.as_ref()?.CreateTextLayout(&t, f, self.width, 1e7).ok()?;
            let mut n = 0;
            let _ = it.GetLineMetrics(None, &mut n);
            let mut m = vec![DWRITE_LINE_METRICS::default(); n as usize];
            let _ = it.GetLineMetrics(Some(&mut m), &mut n);
            let mut at = 0;
            let mut starts: Vec<u32> = m.iter().map(|m| { let a = at; at += m.length; a }).collect();
            if starts.is_empty() { starts.push(0) }
            // 끼운 것을 빼고 센다.
            let mut k = 0;
            for s in &mut starts { while k < joins.len() && joins[k] + (k as u32) < *s { k += 1 } *s -= k as u32 }
            Rc::new(Lay { it, h, starts, pre, lead, joins })
        };
        if self.cache.len() > 400 { self.cache.clear() }
        self.cache.insert(i, l.clone());
        Some(l)
    }
    fn count(&mut self, i: usize) -> usize { self.lay(i).map_or(1, |l| l.lines()) }
    fn high(&mut self, i: usize) -> f32 { self.lay(i).map_or(20.0, |l| l.h) }
    /// 앞 문단과의 사이. 쪽의 첫 문단에는 두지 않는다.
    fn space(&self, i: usize) -> f32 {
        let h = self.form.as_ref().map_or(20.0, |f| f.2);
        let (p, before) = (&self.paras[i], i.checked_sub(1).map(|j| self.paras[j].kind));
        let k = match p.gap { 0 => 0.0, 1 => if p.kind == Kind::Head { 1.8 } else if before == Some(Kind::Head) { 1.0 } else { 0.55 }, _ => if p.kind == Kind::Head { 2.2 } else { 1.7 } };
        (h * k * self.scale).round() / self.scale
    }
    /// 줄의 첫 글자가 원래 글의 어디인가
    pub fn raw(&mut self, (i, line): At) -> usize {
        let Some(l) = self.lay(i) else { return 0 };
        let p = &self.paras[i];
        let mut n = l.starts[line.min(l.starts.len() - 1)].saturating_sub(l.pre);
        let mut at = l.lead;
        for c in p.text[l.lead..].chars() { if n == 0 { break } n = n.saturating_sub(c.len_utf16() as u32); at += c.len_utf8() }
        if at == l.lead && line == 0 { p.start() } else { p.raw(at) }
    }
    /// `pos` 가 든 줄을 맨 위로 한다.
    pub fn settle(&mut self) {
        self.top = (0, 0);
        if self.paras.is_empty() { return }
        let i = find(&self.paras, self.pos);
        let Some(l) = self.lay(i) else { return };
        let p = &self.paras[i];
        let at = p.local(self.pos).max(l.lead);
        let n = l.pre + p.text[l.lead..at].encode_utf16().count() as u32;
        self.top = (i, if at == l.lead { 0 } else { l.starts.partition_point(|&s| s <= n).max(1) - 1 });
    }
    /// 한 쪽에 놓을 것들과, 그다음 쪽의 첫 줄. 글이 끝나면 없다.
    pub fn page(&mut self, from: At) -> (Vec<Piece>, Option<At>) { self.fill(from, self.height) }
    pub fn fill(&mut self, from: At, height: f32) -> (Vec<Piece>, Option<At>) {
        let (mut v, mut y) = (vec![], 0.0);
        let (mut i, mut line) = from;
        while i < self.paras.len() {
            if i != from.0 { y += self.space(i) }
            let (h, n) = (self.high(i), self.count(i));
            let fits = (((height - y) / h + 0.01).floor().max(0.0) as usize).min(n - line.min(n));
            // 창이 아주 낮아도 한 줄은 놓는다.
            let fits = if v.is_empty() { fits.max(1) } else { fits };
            if fits > 0 { v.push(Piece { para: i, line, count: fits, y }); y += h * fits as f32 }
            if line + fits < n { return (v, Some((i, line + fits))) }
            i += 1; line = 0;
        }
        (v, None)
    }
    fn go(&mut self, to: At) -> bool { let moved = to != self.top; self.top = to; self.pos = self.raw(to); moved }
    pub fn next(&mut self) -> bool {
        let (_, Some(mut to)) = self.page(self.top) else { return false };
        // 빈 줄로 쪽을 시작하지 않는다.
        while to.1 == 0 && self.paras[to.0].kind == Kind::Blank && to.0 + 1 < self.paras.len() { to.0 += 1 }
        self.go(to)
    }
    /// `from` 바로 앞에서 끝나는 쪽의 첫 줄
    fn before(&mut self, from: At, room: f32) -> At {
        let (mut at, mut used) = (from, 0.0);
        loop {
            let (to, cost) = if at.1 > 0 { ((at.0, at.1 - 1), self.high(at.0)) } else if at.0 > 0 {
                let i = at.0 - 1;
                // 글의 끝에서 거슬러 갈 때는 다음 문단이 없다.
                let gap = if at.0 < self.paras.len() && used > 0.0 { self.space(at.0) } else { 0.0 };
                ((i, self.count(i) - 1), gap + self.high(i))
            } else { return at };
            if used + cost > room + 0.01 { return at }
            used += cost; at = to;
        }
    }
    pub fn prev(&mut self) -> bool {
        let (t, h) = (self.top, self.height);
        let to = self.before(t, h);
        let to = if to == t { self.back(t) } else { to };
        self.go(to)
    }
    fn back(&mut self, at: At) -> At { if at.1 > 0 { (at.0, at.1 - 1) } else if at.0 > 0 { let i = at.0 - 1; (i, self.count(i) - 1) } else { at } }
    /// 맨 윗줄에서 `room` 만큼 거슬러 올라간 줄과, 거기까지의 높이
    pub fn above(&mut self, room: f32) -> (At, f32) {
        let (mut at, mut used) = (self.top, 0.0);
        while used < room {
            let to = self.back(at);
            if to == at { break }
            used += self.high(to.0) + if at.1 == 0 { self.space(at.0) } else { 0.0 };
            at = to;
        }
        (at, used)
    }
    /// 두 줄 사이의 높이. `a` 가 위다.
    pub fn span(&mut self, a: At, b: At) -> f32 { let t = std::mem::replace(&mut self.top, b); let (mut at, mut y) = (b, 0.0); while at > a { self.top = at; let (to, h) = self.above(0.01); if to == at { break } y += h; at = to } self.top = t; y }
    /// 문단의 `at` 바이트부터 `len` 바이트가 놓인 네모들(문단 첫 줄의 왼쪽 위에서 잰 값)
    pub fn boxes(&mut self, i: usize, at: usize, len: usize) -> Vec<(f32, f32, f32, f32)> {
        let Some(l) = self.lay(i) else { return vec![] };
        let (a, b) = (l.spot(&self.paras[i].text, at), l.spot(&self.paras[i].text, at + len));
        let (mut m, mut n) = ([DWRITE_HIT_TEST_METRICS::default(); 16], 0);
        unsafe { if l.it.HitTestTextRange(a, b.saturating_sub(a), 0.0, 0.0, Some(&mut m), &mut n).is_err() { return vec![] } }
        m[..(n as usize).min(16)].iter().map(|m| (m.left, m.top, m.width, m.height)).collect()
    }
    /// 줄 단위로 옮긴다. 마지막 줄이 보이면 더 내려가지 않는다.
    pub fn step(&mut self, n: i32) -> bool {
        let mut to = self.top;
        for _ in 0..n.unsigned_abs() {
            if n < 0 { to = self.back(to) } else {
                if self.page(to).1.is_none() { break }
                to = if to.1 + 1 < self.count(to.0) { (to.0, to.1 + 1) } else { (to.0 + 1, 0) };
            }
        }
        self.go(to)
    }
    pub fn end(&mut self) -> bool { let (n, h) = (self.paras.len(), self.height); if n == 0 { return false } let to = self.before((n, 0), h); self.go(to) }
    pub fn jump(&mut self, pos: usize) -> bool { let old = self.top; self.pos = pos; self.settle(); let t = self.top; self.go(t); old != t }
}
