//! 설정과 읽던 곳. `%APPDATA%\SimpleReader\설정.txt` 에 글로 적는다. 시험할 때는 `SIMPLE_READER_DIR` 이 그 폴더를 대신한다.

use crate::lang::{english, t};
use crate::update::Saved;
use std::path::{Path, PathBuf};

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// 이름, 바탕, 글자
pub const THEMES: [(&str, u32, u32); 9] = [
    ("짙은 회색", 0x1F2023, 0xC6C6C2), ("저녁 호박", 0x241C15, 0xD8B88A), ("밤하늘", 0x1A2130, 0xB8C3D6),
    ("깊은 숲", 0x1B2520, 0xB6C6B5), ("먹색", 0x131313, 0xA9A9A6), ("전자잉크", 0xDEDED8, 0x2F2F2E),
    ("세피아", 0xEFE3CB, 0x4A3B2B), ("아이보리", 0xF7F2E5, 0x3B3833), ("보호 녹색", 0xCEE2CE, 0x27392B),
];
/// 표에 한국어로 적은 이름을 화면의 말로 바꾼다.
pub fn named(ko: &'static str) -> &'static str {
    const EN: [(&str, &str); 20] = [("짙은 회색", "Dark gray"), ("저녁 호박", "Amber"), ("밤하늘", "Night sky"), ("깊은 숲", "Forest"), ("먹색", "Ink"), ("전자잉크", "E-ink"), ("세피아", "Sepia"), ("아이보리", "Ivory"), ("보호 녹색", "Soft green"),
        ("물빛", "Water"), ("연두", "Light green"), ("흰색", "White"), ("회색", "Gray"), ("칠판", "Blackboard"), ("검정", "Black"), ("좁게", "Narrow"), ("보통", "Normal"), ("조금 넓게", "Medium"), ("넓게", "Wide"), ("아주 넓게", "Very wide")];
    if english() { EN.iter().find(|e| e.0 == ko).map_or(ko, |e| e.1) } else { ko }
}
/// 설정에 적는 「내 색」의 번호. 0~8 은 `THEMES`, 10 부터는 `MORE` 다.
pub const OWN: usize = 9;
/// 웹소설 사이트에서 흔히 쓰는 밝은 배색과 어두운 배색
pub const MORE: [(&str, u32, u32); 6] = [
    ("물빛", 0xE4EEED, 0x000000), ("연두", 0xDBEACB, 0x000000), ("흰색", 0xFFFFFF, 0x000000),
    ("회색", 0x999999, 0x000000), ("칠판", 0x4B6558, 0xFFFFFF), ("검정", 0x000000, 0xFFFFFF),
];
/// 전자책 스킨의 기기 테두리(바탕, 글자)
pub const FRAME: (u32, u32) = (0x2A2B2D, 0xC4C4C0);
/// 스킨을 고르면 함께 바뀌는 배색. 그 뒤에 다른 배색을 골라도 된다.
pub fn skin_theme(skin: u32) -> usize { if skin == 3 { 12 } else { 5 } }
/// 고를 수 있는 배색 모두: 번호와 (이름, 바탕, 글자)
pub fn themes() -> impl Iterator<Item = (usize, &'static (&'static str, u32, u32))> { THEMES.iter().enumerate().chain(MORE.iter().enumerate().map(|(i, t)| (OWN + 1 + i, t))) }
pub const MARGINS: [(&str, f32); 5] = [("좁게", 16.0), ("보통", 36.0), ("조금 넓게", 60.0), ("넓게", 92.0), ("아주 넓게", 140.0)];
pub const COLS: [u32; 10] = [20, 25, 30, 35, 40, 45, 50, 60, 70, 0];

#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub path: String, pub size: u64, pub pos: usize, pub part: u32, pub clean: bool, /// 읽던 회차의 제목
    pub head: String }

#[derive(Clone, Debug, PartialEq)]
pub struct Conf {
    pub theme: usize, pub own: [u32; 2], pub face: String, pub size: u32, pub bold: bool, pub indent: u32,
    /// 글자 크기의 몇 배인가(열 배로 적음)
    pub line: u32, pub margin: usize, /// 본문의 폭(글자 수). 0 이면 창에 맞춘다
    pub cols: u32, /// 글자 다듬기 0 자동, 1 회색, 2 색
    pub smooth: u32, /// 줄바꿈 0 낱말대로, 1 글자대로
    pub wrap: u32, /// 휠 0 부드럽게, 1 바로
    pub jerk: u32, /// 0 없음, 3 문서, 4 전자책(1·2 는 0.2.0 에 있던 표와 코드)
    pub skin: u32, /// 스킨을 고르기 전의 배색
    pub was: usize, pub win: [i32; 4], pub max: bool,
    /// 새 버전 확인과, 고른 언어(`ko`·`en`, 고른 적이 없으면 비어 있음)
    pub update: Saved, pub lang: String,
    /// 최근에 읽은 것부터
    pub books: Vec<Mark>,
}
/// 처음 창의 안쪽 크기. 본문 폭 720 에 위아래 막대를 더했다.
pub const FIRST: (f32, f32) = (720.0, 876.0);
/// 처음 글자는 17픽셀·줄 높이 30.6픽셀의 웹 글꼴과 같아 보이는 크기다. 맑은 고딕은 같은 크기에서 글자가 더 커서 16픽셀(12포인트)이 맞는다.
impl Default for Conf {
    fn default() -> Self { Conf { theme: 0, own: [0x202020, 0xC8C8C8], face: t("맑은 고딕", "Georgia").into(), size: 12, bold: false, indent: 0, line: 19, margin: 1, cols: 40, smooth: 0, wrap: 0, jerk: 0, skin: 0, was: 0, win: [0; 4], max: false, update: Saved::default(), lang: String::new(), books: vec![] } }
}
pub fn dir() -> PathBuf { std::env::var_os("SIMPLE_READER_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("SimpleReader")) }

impl Conf {
    pub fn colors(&self) -> (u32, u32) { themes().find(|t| t.0 == self.theme).map_or((self.own[0], self.own[1]), |(_, t)| (t.1, t.2)) }
    /// 창 테두리와 위 막대의 색. 전자책 스킨에서는 기기의 색이다.
    pub fn frame(&self) -> (u32, u32) { if self.skin == 4 { FRAME } else { self.colors() } }
    pub fn dark(&self) -> bool { let (b, f) = self.colors(); luma(b) < luma(f) }
    /// 스킨을 바꾼다. 배색을 따로 고르지 않았으면 스킨에 어울리는 배색으로, 스킨을 끄면 앞서 쓰던 배색으로 간다.
    /// 어두운 배색을 쓰고 있으면 그대로 둔다. 밤에 화면이 갑자기 하얘지지 않게 한다.
    pub fn wear(&mut self, n: u32) {
        let own = self.skin > 0 && self.theme != skin_theme(self.skin);
        if self.skin == 0 { self.was = self.theme }
        if !own { self.theme = if n == 0 { self.was } else if self.dark() { self.theme } else { skin_theme(n) } }
        self.skin = n;
    }
    pub fn read(s: &str) -> Conf {
        let mut c = Conf::default();
        for l in s.lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let n = v.trim().parse::<u32>().ok();
            let two = |v: &str| -> Vec<i64> { v.split(',').filter_map(|x| x.trim().parse().ok()).collect() };
            match (k.trim(), n) {
                ("theme", Some(n)) if n as usize <= OWN + MORE.len() => c.theme = n as usize,
                ("own", _) => if let [a, b] = two(v)[..] { c.own = [a as u32 & 0xFFFFFF, b as u32 & 0xFFFFFF] },
                ("face", _) if !v.trim().is_empty() => c.face = v.trim().into(),
                ("size", Some(n)) => c.size = n.clamp(8, 60), ("bold", Some(n)) => c.bold = n == 1, ("indent", Some(n)) => c.indent = n.min(2),
                ("line", Some(n)) => c.line = n.clamp(12, 30), ("margin", Some(n)) => c.margin = (n as usize).min(4),
                ("cols", Some(n)) if COLS.contains(&n) => c.cols = n, ("smooth", Some(n)) => c.smooth = n.min(2), ("wrap", Some(n)) => c.wrap = n.min(1), ("wheel", Some(n)) => c.jerk = n.min(1), ("max", Some(n)) => c.max = n == 1, ("skin", Some(n)) if n <= 4 => c.skin = n, ("was", Some(n)) if n as usize <= OWN + MORE.len() => c.was = n as usize,
                ("win", _) => if let [a, b, w, h] = two(v)[..] { c.win = [a as i32, b as i32, w as i32, h as i32] },
                ("book", _) => { let f: Vec<&str> = v.split('\t').collect(); if let [p, size, pos, part, clean, ref more @ ..] = f[..] { if let (Ok(size), Ok(pos), Ok(part)) = (size.parse(), pos.parse(), part.parse()) { c.books.push(Mark { path: p.trim().into(), size, pos, part, clean: clean.trim() == "1", head: more.first().map_or("", |s| s.trim()).into() }) } } }
                ("lang", _) => c.lang = v.trim().into(), ("새 버전 확인", _) => c.update.daily = v.trim() != "끔", ("확인한 날", _) => c.update.checked = v.trim().into(), ("새 버전", _) => c.update.noticed = v.trim().into(),
                _ => {}
            }
        }
        // 없앤 표·코드 스킨을 쓰고 있었으면 스킨을 끄고 앞서 쓰던 배색으로 돌린다.
        if matches!(c.skin, 1 | 2) { if c.theme == [12, 0][c.skin as usize - 1] { c.theme = c.was } c.skin = 0 }
        // 0.1.0 의 처음 크기를 그대로 쓰고 있으면 새 처음 크기로 한 번 옮긴다. 직접 고른 크기는 두고, 창만 새로 놓는다.
        if !s.lines().any(|l| l.starts_with("ver=")) && s.contains("theme=") {
            if (c.size, c.line) == (14, 18) { (c.size, c.line) = (Conf::default().size, Conf::default().line) }
            (c.win, c.max) = ([0; 4], false);
        }
        c
    }
    pub fn text(&self) -> String {
        let w = self.win;
        let mut s = format!("ver=2\ntheme={}\nown={},{}\nface={}\nsize={}\nbold={}\nindent={}\nline={}\nmargin={}\ncols={}\nsmooth={}\nwrap={}\nwheel={}\nskin={}\nwas={}\nmax={}\nwin={},{},{},{}\n", self.theme, self.own[0], self.own[1], self.face, self.size, self.bold as u8, self.indent, self.line, self.margin, self.cols, self.smooth, self.wrap, self.jerk, self.skin, self.was, self.max as u8, w[0], w[1], w[2], w[3]);
        s += &format!("lang={}\n새 버전 확인={}\n확인한 날={}\n새 버전={}\n", self.lang, if self.update.daily { "켬" } else { "끔" }, self.update.checked, self.update.noticed);
        for b in &self.books { s += &format!("book={}\t{}\t{}\t{}\t{}\t{}\n", b.path, b.size, b.pos, b.part, b.clean as u8, b.head.replace(['\t', '\n', '\r'], " ").trim()) }
        s
    }
    pub fn load() -> Conf {
        let d = dir();
        // 저장하다 꺼졌으면 앞선 사본을 읽는다.
        let get = |n: &str| std::fs::read_to_string(d.join(n)).ok().filter(|s| s.contains("theme="));
        get("설정.txt").or_else(|| get("설정.txt.new")).map_or_else(Conf::default, |s| Conf::read(&s))
    }
    pub fn save(&self) -> std::io::Result<()> {
        let d = dir();
        std::fs::create_dir_all(&d)?;
        let new = d.join("설정.txt.new");
        std::fs::write(&new, self.text())?;
        std::fs::rename(new, d.join("설정.txt"))
    }
    /// 이 파일을 읽던 곳. 옮기거나 이름이 같은 파일은 크기로 알아본다.
    pub fn take(&mut self, path: &str, size: u64) -> Option<Mark> {
        let name = |p: &str| Path::new(p).file_name().map(|n| n.to_string_lossy().to_lowercase());
        let i = self.books.iter().position(|b| b.path.eq_ignore_ascii_case(path) || b.path.to_lowercase() == path.to_lowercase())
            .or_else(|| self.books.iter().position(|b| b.size == size && name(&b.path) == name(path) && !Path::new(&b.path).exists()))?;
        Some(self.books.remove(i))
    }
    pub fn put(&mut self, m: Mark) { let _ = self.take(&m.path, u64::MAX); self.books.insert(0, m); self.books.truncate(300) }
}
/// `t` 만큼 b 쪽으로 섞은 색
pub fn mix(a: u32, b: u32, t: f32) -> u32 { [16, 8, 0].iter().fold(0, |o, &k| { let (x, y) = ((a >> k & 255) as f32, (b >> k & 255) as f32); o | (((x + (y - x) * t).round() as u32) << k) }) }
/// 두 색의 대비(배)
pub fn contrast(a: u32, b: u32) -> f32 { let (x, y) = (luma(a).max(luma(b)), luma(a).min(luma(b))); (x + 0.05) / (y + 0.05) }
/// 회차 제목의 색. 본문 색에 호박색을 섞되, 바탕과의 대비가 5배에 못 미치면 덜 섞는다.
pub fn head_color(bg: u32, fg: u32) -> u32 { [0.45, 0.35, 0.25, 0.15].iter().map(|&t| mix(fg, 0xD9A441, t)).find(|&c| contrast(bg, c) >= 5.0).unwrap_or(fg) }
/// 밝기(0~1)
pub fn luma(c: u32) -> f32 { let f = |k: u32| { let v = (c >> k & 255) as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip() {
        let mut c = Conf { lang: "en".into(), update: Saved { daily: false, checked: "2026-01-02".into(), noticed: "9.0.0".into() }, theme: 9, face: "바탕".into(), cols: 0, skin: 4, was: 12, win: [-5, 3, 800, 900], ..Conf::default() };
        c.put(Mark { path: r"C:\책\가=나.txt".into(), size: 9, pos: 77, part: 31, clean: true, head: "제3화 항구".into() });
        c.put(Mark { path: r"C:\책\다.txt".into(), size: 5, pos: 7, part: 3, clean: false, head: String::new() });
        assert_eq!(Conf::read(&c.text()), c);
        assert_eq!(c.take(r"c:\책\가=나.txt", 0).unwrap().pos, 77);
        assert_eq!(c.take(r"D:\옮긴 곳\다.txt", 5).unwrap().pos, 7); // 옮긴 파일
        assert_eq!(Conf::read("엉뚱한 글\ntheme=99\nsize=9999\nbook=a\tb").size, 60);
    }
    /// 0.1.0 의 설정은 처음 크기만 옮기고, 고른 것과 읽던 곳은 둔다.
    #[test] fn old_size() {
        let old = "theme=2\nface=바탕\nsize=14\nline=18\ncols=40\nmax=1\nwin=5,6,1383,1797\nbook=a.txt\t9\t7\t1\t0\n";
        let c = Conf::read(old);
        assert_eq!((c.theme, c.face.as_str(), c.size, c.line, c.win, c.max, c.books[0].pos), (2, "바탕", 12, 19, [0; 4], false, 7));
        assert_eq!(Conf::read(&old.replace("size=14", "size=17")).size, 17);
        // 새 설정에서 고른 14 와 창은 그대로다.
        let c = Conf { size: 14, line: 18, win: [5, 6, 700, 800], ..Conf::default() };
        assert_eq!(Conf::read(&c.text()), c);
    }
    /// 본문은 어느 배색에서나 뚜렷하고, 새까맣거나 새하얗지 않다.
    #[test] fn clear_themes() {
        for (n, b, f) in THEMES { let (x, y) = (luma(b).max(luma(f)), luma(b).min(luma(f))); let r = (x + 0.05) / (y + 0.05); println!("{n} {r:.1}"); assert!((7.0..14.0).contains(&r), "{n} {r}"); assert!(b != 0 && b != 0xFFFFFF) }
        for (n, b, f) in MORE { let (x, y) = (luma(b).max(luma(f)), luma(b).min(luma(f))); assert!((x + 0.05) / (y + 0.05) > 6.0, "{n}") }
    }
    #[test] fn skins() {
        // 어두운 배색은 스킨을 켜고 꺼도 그대로다.
        let mut c = Conf { theme: 2, ..Conf::default() };
        for n in [3, 4, 0] { c.wear(n); assert_eq!((c.skin, c.theme), (n, 2)) }
        let mut c = Conf { theme: 7, ..Conf::default() };
        c.wear(3); assert_eq!((c.skin, c.theme), (3, 12)); c.wear(4); assert_eq!((c.skin, c.theme), (4, 5)); c.wear(4); c.wear(0); assert_eq!((c.skin, c.theme), (0, 7));
        // 스킨을 켠 채 고른 배색은 스킨을 바꾸거나 꺼도 남는다.
        c.wear(3); c.theme = 1; c.wear(4); assert_eq!(c.theme, 1); c.wear(0); assert_eq!(c.theme, 1);
        let c = |s: &str| { let c = Conf::read(s); (c.skin, c.theme) };
        assert_eq!((c("ver=2\ntheme=12\nskin=1\nwas=2"), c("ver=2\ntheme=0\nskin=2\nwas=5"), c("ver=2\ntheme=7\nskin=1\nwas=2")), ((0, 2), (0, 5), (0, 7)));
    }
    /// 배색과 여백의 이름은 모두 영어가 있다.
    #[test] fn english_names() { crate::lang::set("en"); let v: Vec<_> = themes().map(|t| t.1.0).chain(MARGINS.iter().map(|m| m.0)).filter(|n| named(n) == *n).collect(); crate::lang::set("ko"); assert!(v.is_empty(), "{v:?}") }
    #[test] fn heads() { for (_, &(n, b, f)) in themes() { let r = contrast(b, head_color(b, f)); println!("{n} {r:.1}"); assert!(r >= 5.0, "{n} {r}") } }
    #[test] fn theme_numbers() {
        let c = |n: usize| Conf::read(&format!("ver=2\ntheme={n}\nown=1,2")).colors();
        assert_eq!((c(8), c(9), c(10), c(15), c(16)), ((0xCEE2CE, 0x27392B), (1, 2), (0xE4EEED, 0), (0, 0xFFFFFF), (THEMES[0].1, THEMES[0].2)));
    }
}
