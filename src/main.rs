//! 심플리더 — 눈이 편한 소설 뷰어. 글을 읽고 정리하는 부분은 `lib.rs`, 그리는 부분은 `paint.rs`, 쪽을 나누는 부분은 `view.rs`.
#![windows_subsystem = "windows"]

mod about;
mod conf;
mod paint;
mod shell;
mod update;
mod view;

use simple_reader::{lang, tf};
use lang::t;
/// 두 말의 창 제목 같은 것
#[macro_export]
macro_rules! tw { ($ko:literal, $en:literal) => { if $crate::lang::english() { windows::core::w!($en) } else { windows::core::w!($ko) } }; }

use conf::{wide, Conf, Mark, COLS, MARGINS};
use paint::*;
use simple_reader::chapter::{self, Chapter};
use simple_reader::text::{self, Book, Kind, Para};
use simple_reader::clean;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel { None, Look, Fonts, Toc, Recent, More, Find }
/// 누르면 하는 일
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Nothing, Track, Open, Panel(Panel), Clean, Save, Full, Theme(usize), Skin(u32), Pick(usize), Font(usize), Size(i32), Bold, Line(i32), Cols(i32), Margin(i32), Indent(u32), Smooth(u32), Wrap(u32), Wheel(u32), Reset, Peek, Drop(usize), Next(i32), Return, Go(usize), Book(usize), Link, Lang, About }

const KIT: update::App = update::App { text: include_str!("../release/app.txt"), key: include_str!("../release/key.pub"), version: env!("CARGO_PKG_VERSION") };
/// 새 버전을 확인했다는 신호 / 정보 창을 여는 명령(시험에서 쓴다)
const WM_NEWS: u32 = WM_APP + 2; const ABOUT: u16 = 900;

pub struct App {
    /// 알아낸 새 버전
    pub news: Option<update::Release>,
    pub w: HWND, pub conf: Conf, pub view: view::View, paint: Option<Paint>,
    book: Option<Book>, pub path: Option<String>, size: u64, pub total: usize,
    pub toc: Vec<Chapter>, pub clean: bool, pub messy: bool,
    /// 이 쪽에서 보이는 마지막 글자의 뒤
    pub seen: usize,
    pub panel: Panel, pub roll: f32, /// 목록을 열 때 지금 항목이 보이게 한다
    pub reveal: bool, pub hover: Option<Box4>, pub tip: bool, pub drag: bool, grab: f32, pub thumb: (f32, f32, f32, f32),
    pub full: bool, back: (WINDOWPLACEMENT, u32), mouse: (f32, f32), hidden: bool, wheel: i32,
    pub note: Option<(String, u32)>, pub fonts: Vec<String>, pub gone: Vec<bool>, dirty: bool, eat: bool,
    /// 휠로 옮긴 뒤 아직 미끄러져 갈 거리. 0 보다 크면 글이 아래에 남아 있다
    pub lag: f32, when: Option<std::time::Instant>,
    /// 화면 설정 판을 누르고 있는 동안 비켜 둔다 / 판을 닫기 전에 보던 곳 / 처음 설정으로 돌리기 전의 설정
    pub peek: bool, kept: f32, pub undo: Option<Box<Conf>>,
    /// 목차에서 친 회차 번호와 그 항목 / 목록에서 뺀 책(판을 닫을 때 지운다)
    pub typed: String, pub pick: Option<usize>, pub drop: Vec<String>,
    /// 찾기: 글 칸, 찾는 말, 찾은 곳(문단, 바이트), 지금 보는 것, 찾기 전에 읽던 곳
    edit: HWND, pub word: String, pub found: Vec<(usize, usize)>, pub nth: usize, from: usize,
}
static mut APP: *mut App = std::ptr::null_mut();
fn a() -> &'static mut App { unsafe { &mut *APP } }
const T_SAVE: usize = 1; const T_TIP: usize = 2; const T_NOTE: usize = 3; const T_HIDE: usize = 4; const T_CLOCK: usize = 5; pub const T_SLIDE: usize = 6;

impl App {
    pub fn scale(&self) -> f32 { unsafe { GetDpiForWindow(self.w).max(96) as f32 / 96.0 } }
    pub fn bar_shown(&self) -> bool { !self.full || self.panel != Panel::None || self.mouse.0 >= 0.0 && !self.hidden && (self.mouse.1 < BAR || (self.dips().1 - FOOT..=self.dips().1).contains(&self.mouse.1)) }
    pub fn name(&self) -> String { self.path.as_deref().map_or(String::new(), stem) }
    pub fn part(&self) -> u32 { if self.total == 0 { 0 } else if self.seen >= self.total { 1000 } else { (self.seen as u64 * 1000 / self.total as u64) as u32 } }
    /// 지금 읽는 회차
    pub fn now(&self) -> Option<usize> { let n = self.toc.partition_point(|c| c.at <= self.view.pos); if n > 0 { Some(n - 1) } else if self.toc.first().is_some_and(|c| c.at < self.seen) { Some(0) } else { None } }
    pub fn percent(&self) -> String { let p = self.part(); format!("{}.{}%", p / 10, p % 10) }
    /// 본문이 놓이는 곳
    pub fn text_box(&self, w: f32, h: f32) -> Box4 {
        let m = MARGINS[self.conf.margin].1;
        let em = self.conf.size as f32 * 96.0 / 72.0;
        // 판이 열려 있으면 가려지지 않는 쪽의 가운데로 글을 옮긴다. 폭이 모자라면 그대로 둔다.
        let aside = |wide: f32, all: f32| if self.peek || wide + 24.0 > all - PANEL { 0.0 } else { match self.panel { Panel::Look | Panel::Fonts | Panel::More => -PANEL / 2.0, Panel::Toc | Panel::Recent => PANEL / 2.0, _ => 0.0 } };
        if self.conf.skin > 0 {
            let (l, t, r, b, side, pad) = around(self.conf.skin, self.full, m);
            let all = w - l - r - 8.0;
            let room = (all - side * 2.0).max(em * 4.0);
            let wide = if self.conf.cols == 0 { room } else { room.min(em * self.conf.cols as f32) };
            let x = l + ((all - wide) / 2.0 + aside(wide, all)).max(4.0).round();
            let (y0, y1) = if self.full { (0.0, h) } else { (BAR, h - FOOT) };
            let y = (y0 + t + pad).round();
            return Box4::new(x, y, x + wide, (y1 - b - (m * 0.2 + 4.0)).max(y + 30.0));
        }
        let room = (w - m * 2.0 - 8.0).max(em * 4.0);
        let wide = if self.conf.cols == 0 { room } else { room.min(em * self.conf.cols as f32) };
        let l = ((w - 8.0 - wide) / 2.0 + aside(wide, w - 8.0)).max(4.0).round();
        let (t, b) = if self.full { (m * 0.6 + 14.0, m * 0.6 + 14.0) } else { (BAR + m * 0.4 + 8.0, FOOT + m * 0.3 + 4.0) };
        Box4::new(l, t.round(), l + wide, (h - b).max(t + 30.0))
    }
    /// 색 점까지 써서 글자를 다듬는가. 세워 둔 모니터는 색 점이 가로로 놓여 있지 않아 번진다.
    pub fn color_text(&self) -> bool {
        match self.conf.smooth { 1 => false, 2 => true, _ if self.conf.skin == 4 => false, _ => unsafe {
            let mut i = MONITORINFOEXW::default();
            i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if !GetMonitorInfoW(MonitorFromWindow(self.w, MONITOR_DEFAULTTONEAREST), &mut i as *mut _ as *mut MONITORINFO).as_bool() { return true }
            let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            let _ = EnumDisplaySettingsW(PCWSTR(i.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut d);
            d.Anonymous1.Anonymous2.dmDisplayOrientation == DMDO_DEFAULT
        } }
    }
    fn dips(&self) -> (f32, f32) { unsafe { let mut r = RECT::default(); let _ = GetClientRect(self.w, &mut r); let k = self.scale(); (r.right as f32 / k, r.bottom as f32 / k) } }
    fn redraw(&self) { unsafe { let _ = InvalidateRect(Some(self.w), None, false); } }
    fn fit(&mut self) {
        let (w, h) = self.dips();
        let b = self.text_box(w, h);
        let k = self.scale();
        if let Some(p) = &self.paint { self.view.fit(&p.dw, &self.conf, b.r - b.l, b.b - b.t, k) }
        self.redraw();
    }
    /// 창 테두리도 배색에 맞춘다.
    fn dress(&self) {
        let (bg, fg) = self.conf.frame();
        let rgb = |c: u32| (c & 255) << 16 | c & 0xFF00 | c >> 16;
        let dark = (conf::luma(bg) < conf::luma(fg)) as i32;
        unsafe {
            let set = |k: i32, v: u32| { let _ = DwmSetWindowAttribute(self.w, DWMWINDOWATTRIBUTE(k), &v as *const _ as _, 4); };
            set(20, dark as u32); set(35, rgb(conf::mix(bg, fg, 0.045))); set(36, rgb(conf::mix(bg, fg, 0.75))); set(34, rgb(conf::mix(bg, fg, 0.18)));
        }
    }
    fn touch(&mut self) { self.dirty = true; unsafe { SetTimer(Some(self.w), T_SAVE, 1500, None); } }
    pub fn say(&mut self, s: &str) { self.note = Some((s.into(), 0)); unsafe { SetTimer(Some(self.w), T_NOTE, 3000 + s.chars().count() as u32 * 60, None); } self.redraw() }

    /// 창 제목. 새 버전이 나왔으면 뒤에 알린다.
    fn title(&self) {
        let app = t("심플리더", "Simple Reader");
        let mut s = if self.path.is_some() { format!("{} - {app}", self.name()) } else { app.to_string() };
        if let Some(r) = &self.news { s += &tf!(" — 새 버전 {} 있음", " — version {} available", r.version) }
        unsafe { let _ = SetWindowTextW(self.w, &HSTRING::from(s)); }
    }
    fn about(&mut self) {
        let parts = tf!("함께 든 부품\n\n{}\n\n모두 MIT, Apache 2.0, BSD 같은 공개 라이선스입니다. 전문은 같은 폴더의 THIRD-PARTY.txt 에 있습니다.", "Included components\n\n{}\n\nAll under open licenses such as MIT, Apache 2.0 and BSD. The full texts are in THIRD-PARTY.txt in the same folder.", "windows, windows-sys — Microsoft\nencoding_rs — Mozilla Foundation\nzip, flate2, miniz_oxide, zopfli, crc32fast, simd-adler32, adler2\nmemchr, simdutf8, hashbrown, indexmap, bumpalo, log, cfg-if");
        let r = about::show(self.w.0, about::About {
            app: KIT,
            what: t("눈이 편한 소설 뷰어. txt 와 epub 을 엽니다.\r\n원본 파일은 고치지 않습니다.", "An easy-on-the-eyes reader for txt and epub novels.\r\nIt never changes your original files."),
            license: include_str!("../LICENSE"), parts: &parts, saved: self.conf.update.clone(), found: self.news.clone(),
        });
        (self.conf.update, self.news) = (r.saved, r.found);
        self.title();
        self.save();
        if r.replaced {
            match update::restart(&[]) {
                Ok(()) => unsafe { let _ = PostMessageW(Some(self.w), WM_CLOSE, WPARAM(0), LPARAM(0)); },
                Err(_) => self.say(t("새 버전으로 바꿨습니다. 프로그램을 닫았다가 다시 열어 주세요.", "Updated to the new version. Please close the program and open it again.")),
            }
        }
    }

    /// 지금 읽는 곳을 설정에 옮긴다.
    fn mark(&mut self) {
        let Some(path) = self.path.clone() else { return };
        // 창을 그리기 전이면 끝이 어디인지 모른다.
        let (_, next) = self.view.page(self.view.top);
        self.seen = next.map_or(self.total, |n| self.view.raw(n));
        let m = Mark { path, size: self.size, pos: self.view.pos, part: self.part(), clean: self.clean, head: self.now().map_or(String::new(), |i| self.toc[i].title.clone()) };
        self.conf.put(m);
    }
    fn save(&mut self) {
        self.mark();
        unsafe {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if self.full { p = self.back.0 } else { let _ = GetWindowPlacement(self.w, &mut p); }
            let r = p.rcNormalPosition;
            self.conf.win = [r.left, r.top, r.right - r.left, r.bottom - r.top];
            self.conf.max = p.showCmd == SW_SHOWMAXIMIZED.0 as u32 || p.showCmd == SW_SHOWMINIMIZED.0 as u32 && p.flags.contains(WPF_RESTORETOMAXIMIZED);
        }
        self.dirty = self.conf.save().is_err();
    }
    pub fn open(&mut self, path: &str) {
        let full = std::path::absolute(path).map_or(path.to_string(), |p| p.to_string_lossy().into_owned());
        unsafe { SetCursor(LoadCursorW(None, IDC_WAIT).ok()); }
        let b = match text::open(std::path::Path::new(&full)) { Ok(b) => b, Err(e) => { self.say(&format!("{}\n{e}", stem(&full))); return } };
        if b.raw.trim().is_empty() { self.say(&tf!("{}\n글이 없는 파일입니다.", "{}\nThis file has no text.", stem(&full))); return }
        // 그림이나 압축 파일을 글로 읽으면 못 읽는 글자가 가득하다.
        if b.raw.matches('\u{FFFD}').count() * 20 > b.raw.chars().count() { self.say(&tf!("{}\n글 파일이 아니거나 많이 깨진 파일입니다.", "{}\nThis is not a text file, or it is badly damaged.", stem(&full))); return }
        self.sweep();
        if self.path.is_some() { self.mark() }
        self.size = std::fs::metadata(&full).map_or(0, |m| m.len());
        let old = self.conf.take(&full, self.size);
        self.messy = !b.epub && clean::messy(&b.raw);
        self.clean = old.as_ref().is_some_and(|m| m.clean);
        let fresh = old.is_none();
        // 파일이 짧아졌으면 끝에서 멈춘다.
        let mut pos = old.map_or(0, |m| m.pos).min(b.raw.len().saturating_sub(1));
        while !b.raw.is_char_boundary(pos) { pos -= 1 }
        self.total = b.raw.trim_end().len().max(1);
        self.book = Some(b);
        self.path = Some(full);
        self.panel = Panel::None;
        self.note = None;
        self.build(pos);
        self.title();
        self.mark();
        self.touch();
        if fresh && self.messy { self.say(t("줄이 흐트러진 글로 보입니다.\n빗자루 단추나 R 을 누르면 정리해서 보여 드립니다. 원본 파일은 고치지 않습니다.", "The line breaks in this text look broken.\nPress the broom button or R to read a tidied version. The original file is not changed.")) }
    }
    /// 문단과 목차를 만든다. `pos` 는 맨 위에 둘 곳이다.
    fn build(&mut self, pos: usize) {
        self.lag = 0.0;
        if self.panel == Panel::Find { self.shut() }
        let Some(b) = &self.book else { return };
        let v: Vec<Para>;
        if self.clean {
            let mut c = clean::clean(&b.raw);
            self.toc = if b.toc.is_empty() { chapter::detect(c.iter().map(|p| (p.start(), p.text.as_str()))) } else { b.toc.clone() };
            for p in &mut c {
                let at = p.start();
                let head = self.toc.binary_search_by_key(&at, |c| c.at).is_ok() && p.text.chars().count() <= 60;
                if head { p.kind = Kind::Head } else if p.kind == Kind::Head { p.kind = Kind::Body }
            }
            v = c;
        } else {
            self.toc = if b.toc.is_empty() { chapter::detect(chapter::rows(&b.raw)) } else { b.toc.clone() };
            v = text::plain(&b.raw, &self.toc);
        }
        self.view.set(v, pos);
        self.fit();
    }
    fn moved(&mut self, yes: bool) { self.lag = 0.0; if yes { self.touch(); self.redraw() } }
    fn chapter(&mut self, by: i32) {
        let now = self.toc.partition_point(|c| c.at <= self.view.pos) as i32 - 1;
        // 회차 가운데에서 앞으로 가면 이 회차의 처음으로 간다.
        let inside = now >= 0 && self.view.pos > self.toc[now as usize].at + 1 && { let t = self.toc[now as usize].at; let old = self.view.top; let i = text::find(&self.view.paras, t); i != old.0 };
        let to = if by < 0 && inside { now } else { now + by };
        if to < 0 { let y = self.view.jump(0); self.moved(y) } else if let Some(c) = self.toc.get(to as usize) { let y = self.view.jump(c.at); self.moved(y) }
    }
    /// 줄 단위로 옮기고, 눈이 따라가도록 잠깐 미끄러지게 한다.
    fn glide(&mut self, n: i32) {
        let (old, lag) = (self.view.top, self.lag);
        let yes = self.view.step(n);
        self.moved(yes);
        if self.conf.jerk == 1 { return }
        let top = self.view.top;
        let d = if top > old { self.view.span(old, top) } else { -self.view.span(top, old) };
        let most = self.view.height * 0.6;
        if lag == 0.0 { self.when = None }
        self.lag = (lag + d).clamp(-most, most);
    }
    /// 미끄러질 거리를 지난 시간만큼 줄인다.
    pub fn ease(&mut self) -> f32 {
        if self.lag == 0.0 { return 0.0 }
        let now = std::time::Instant::now();
        let dt = self.when.replace(now).map_or(0.0, |t| (now - t).as_secs_f32());
        self.lag *= (-dt / 0.04).exp();
        if self.lag.abs() < 0.6 { self.lag = 0.0 } else { unsafe { SetTimer(Some(self.w), T_SLIDE, 10, None); } }
        self.lag
    }
    /// 목록에서 뺀 책을 정말로 지운다. 판이 열려 있는 동안은 되돌릴 수 있다.
    fn sweep(&mut self) { for p in std::mem::take(&mut self.drop) { self.conf.books.retain(|b| b.path != p); self.dirty = true } }
    /// 찾기를 닫는다.
    fn shut(&mut self) {
        self.panel = Panel::None; self.found.clear(); self.word.clear();
        let e = std::mem::take(&mut self.edit);
        unsafe { if !e.is_invalid() { let _ = SetFocus(Some(self.w)); let _ = DestroyWindow(e); } }
        self.redraw()
    }
    fn find(&mut self) {
        if self.book.is_none() { return }
        if self.panel != Panel::Find {
            self.close(); self.panel = Panel::Find; self.from = self.view.pos;
            unsafe {
                let inst = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);
                let Ok(e) = CreateWindowExW(Default::default(), w!("EDIT"), w!(""), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32), 0, 0, 10, 10, Some(self.w), None, Some(inst), None) else { self.panel = Panel::None; return };
                self.edit = e;
                SendMessageW(e, 0xC5, Some(WPARAM(200)), None);
            }
            self.place();
        }
        unsafe { let _ = SetFocus(Some(self.edit)); SendMessageW(self.edit, 0xB1, Some(WPARAM(0)), Some(LPARAM(-1))); }
        self.redraw()
    }
    /// 글 칸을 찾기 띠 안에 놓는다.
    fn place(&mut self) {
        if self.edit.is_invalid() { return }
        let (w, h) = self.dips();
        let (b, k) = (find_box(w, h), self.scale());
        unsafe {
            let f = CreateFontW((-15.0 * k) as i32, 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, tw!("맑은 고딕", "Segoe UI"));
            let old = SendMessageW(self.edit, WM_GETFONT, None, None);
            SendMessageW(self.edit, WM_SETFONT, Some(WPARAM(f.0 as usize)), Some(LPARAM(1)));
            if old.0 != 0 { let _ = DeleteObject(HGDIOBJ(old.0 as _)); }
            let _ = SetWindowPos(self.edit, None, ((b.l + 10.0) * k) as i32, ((b.t + 5.0) * k) as i32, ((b.r - b.l - 18.0) * k) as i32, ((b.b - b.t - 9.0) * k) as i32, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
    /// 글 칸이 바뀌었다. 찾기를 연 곳의 뒤에서 가장 가까운 것을 보인다.
    fn search(&mut self) {
        let mut b = [0u16; 256];
        let n = unsafe { GetWindowTextW(self.edit, &mut b) } as usize;
        let s = String::from_utf16_lossy(&b[..n]);
        if s == self.word { return }
        self.found.clear();
        self.word = s;
        let low = self.word.to_ascii_lowercase();
        let any = low.bytes().any(|c| c.is_ascii_lowercase());
        if !low.trim().is_empty() {
            for (i, p) in self.view.paras.iter().enumerate() {
                let t = if any { std::borrow::Cow::Owned(p.text.to_ascii_lowercase()) } else { std::borrow::Cow::Borrowed(p.text.as_str()) };
                self.found.extend(t.match_indices(low.as_str()).map(|(at, _)| (i, at)));
            }
        }
        let from = self.from;
        self.nth = self.found.iter().position(|&(i, at)| self.view.paras[i].raw(at) >= from).unwrap_or(0);
        self.hit()
    }
    /// 찾은 곳으로 간다. 앞뒤를 알 수 있게 세 줄 위부터 보인다.
    fn hit(&mut self) {
        let to = self.found.get(self.nth).map(|&(i, at)| self.view.paras[i].raw(at));
        self.view.jump(to.unwrap_or(self.from));
        if to.is_some() { self.view.step(-3); }
        self.moved(true)
    }
    /// 목차에서 친 번호의 회차. 제목의 숫자를 먼저 보고, 없으면 차례로 센다.
    fn choose(&mut self) {
        let Ok(n) = self.typed.parse::<usize>() else { self.pick = None; return self.redraw() };
        let first = |s: &str| s.trim_start_matches(|c: char| !c.is_ascii_digit()).split(|c: char| !c.is_ascii_digit()).next().and_then(|d| d.parse::<usize>().ok());
        self.pick = self.toc.iter().position(|c| first(&c.title) == Some(n)).or_else(|| (1..=self.toc.len()).contains(&n).then(|| n - 1));
        self.reveal = true; self.redraw()
    }
    /// 판을 닫는다.
    fn close(&mut self) {
        if self.panel == Panel::Look { self.kept = self.roll }
        if self.panel == Panel::Find { self.shut() }
        self.panel = Panel::None; self.tip = false; self.undo = None; self.peek = false;
        self.typed.clear(); self.pick = None;
        self.sweep();
        self.redraw()
    }
    fn show(&mut self, p: Panel) {
        if p == Panel::Find && self.panel != p { return self.find() }
        let same = self.panel == p;
        self.close();
        if same { return }
        self.panel = p;
        self.roll = if p == Panel::Look { self.kept } else { 0.0 }; self.reveal = true; self.tip = false;
        if self.panel == Panel::Fonts && self.fonts.is_empty() { if let Some(p) = &self.paint { self.fonts = p.faces() } }
        if self.panel == Panel::Recent { self.mark(); self.gone = self.conf.books.iter().map(|b| !std::path::Path::new(&b.path).exists()).collect() }
        self.redraw();
    }
    fn full(&mut self) {
        unsafe {
            if self.full {
                SetWindowLongW(self.w, GWL_STYLE, self.back.1 as i32);
                self.full = false;
                let _ = SetWindowPlacement(self.w, &self.back.0);
                let _ = SetWindowPos(self.w, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
            } else {
                let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                let _ = GetWindowPlacement(self.w, &mut p);
                self.back = (p, GetWindowLongW(self.w, GWL_STYLE) as u32);
                let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                let _ = GetMonitorInfoW(MonitorFromWindow(self.w, MONITOR_DEFAULTTONEAREST), &mut m);
                self.full = true;
                SetWindowLongW(self.w, GWL_STYLE, (self.back.1 & !(WS_CAPTION | WS_THICKFRAME | WS_MAXIMIZE).0) as i32);
                let r = m.rcMonitor;
                let _ = SetWindowPos(self.w, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_FRAMECHANGED);
                SetTimer(Some(self.w), T_HIDE, 1800, None);
            }
        }
        self.tip = false; self.hover = None;
        self.fit();
    }
    fn act(&mut self, x: Act) {
        let c = &mut self.conf;
        match x {
            Act::Nothing | Act::Track => return,
            Act::Open => { if let Some(p) = shell::pick(self.w) { self.open(&p) } return }
            Act::Panel(Panel::None) => return self.close(),
            Act::Panel(p) => return self.show(p),
            Act::Clean => {
                if self.book.is_none() { return }
                self.clean = !self.clean;
                let pos = self.view.pos;
                self.build(pos); self.touch();
                return self.say(if self.clean { t("글을 정리해서 보여 드립니다. 원본 파일은 그대로입니다.", "Showing the tidied text. The original file is unchanged.") } else { t("원래 모양대로 보여 드립니다.", "Showing the text as it is in the file.") });
            }
            Act::Save => return self.export(),
            Act::Full => return self.full(),
            Act::Theme(i) => { self.note = None; c.theme = i; self.dress(); self.touch(); return self.redraw() }
            Act::Skin(n) => {
                let (was, dark) = (c.skin, c.dark());
                self.note = None;
                c.wear(n); self.dress();
                if n > 0 && n != was && dark { self.say(t("어두운 배색을 그대로 두었습니다.\n종이처럼 보시려면 「전자잉크」나 「흰색」 배색을 고르세요.", "Your dark colors were kept.\nFor a paper look, choose the E-ink or White colors.")) }
            }
            Act::Peek => { self.peek = true; unsafe { SetCapture(self.w); } return self.redraw() }
            Act::Next(d) => { let n = self.found.len() as i32; if n > 0 { self.nth = (self.nth as i32 + d).rem_euclid(n) as usize; self.hit() } return }
            Act::Return => { let y = self.view.jump(self.from); self.moved(y); return self.shut() }
            Act::Drop(i) => { if let Some(p) = c.books.get(i).map(|b| b.path.clone()) { if let Some(k) = self.drop.iter().position(|d| *d == p) { self.drop.remove(k); } else { self.drop.push(p) } self.touch(); self.redraw() } return }
            Act::Pick(i) => { if let Some(n) = shell::color(self.w, c.own[i]) { self.conf.own[i] = n; self.conf.theme = conf::OWN; self.dress(); self.touch(); self.redraw() } return }
            Act::Go(i) => { if let Some(at) = self.toc.get(i).map(|c| c.at) { let y = self.view.jump(at); self.moved(y) } return }
            Act::Book(i) => { if let Some(p) = c.books.get(i).map(|b| b.path.clone()) { if std::path::Path::new(&p).exists() { self.open(&p) } else { self.say(&tf!("{}\n파일이 없습니다. 옮기셨다면 새 위치에서 여세요. 읽던 곳은 그대로 찾아갑니다.", "{}\nThe file is missing. If you moved it, open it from its new place. Your position will be found again.", stem(&p))) } } return }
            Act::Link => { let s = match shell::link() { Ok(()) => t("넣었습니다.\n탐색기에서 txt 나 epub 을 오른쪽 클릭 → 연결 프로그램 → 다른 앱 선택 → 심플리더 → 「항상」을 누르시면 그다음부터 바로 열립니다.", "Added.\nIn File Explorer, right-click a txt or epub file → Open with → Choose another app → Simple Reader → Always.").to_string(), Err(e) => tf!("넣지 못했습니다.\n{e}", "Could not add it.\n{e}") }; return self.say(&s) }
            Act::Lang => { let to = lang::other().1; c.lang = to.into(); lang::set(to); self.fonts.clear(); self.title(); self.place() }
            Act::About => return self.about(),
            Act::Font(i) => if let Some(f) = self.fonts.get(i) { c.face = f.clone() },
            Act::Size(d) => c.size = (c.size as i32 + d).clamp(8, 60) as u32,
            Act::Bold => c.bold = !c.bold,
            Act::Line(d) => c.line = (c.line as i32 + d).clamp(12, 30) as u32,
            Act::Cols(d) => { let i = COLS.iter().position(|x| *x == c.cols).unwrap_or(4) as i32; c.cols = COLS[(i + d).clamp(0, COLS.len() as i32 - 1) as usize] }
            Act::Margin(d) => c.margin = (c.margin as i32 + d).clamp(0, 4) as usize,
            Act::Indent(n) => c.indent = n,
            Act::Smooth(n) => c.smooth = n,
            Act::Wrap(n) => c.wrap = n,
            Act::Wheel(n) => c.jerk = n,
            Act::Reset => {
                let old = c.clone();
                let kept = self.undo.take();
                let back = kept.is_some();
                let d = kept.map_or_else(Conf::default, |u| *u);
                (c.face, c.size, c.bold, c.indent, c.line, c.margin, c.cols, c.smooth, c.wrap, c.jerk) = (d.face, d.size, d.bold, d.indent, d.line, d.margin, d.cols, d.smooth, d.wrap, d.jerk);
                if !back && *c != old { self.undo = Some(Box::new(old)) }
            }
        }
        if x != Act::Reset { self.undo = None }
        self.touch();
        self.fit();
    }
    /// 정리한 글을 새 파일로 저장한다.
    fn export(&mut self) {
        let (Some(b), Some(p)) = (&self.book, self.path.clone()) else { return };
        if !self.clean { return self.say(t("먼저 글 정리를 켜세요. 정리한 글을 새 파일로 저장합니다.", "Turn on tidy-up first. The tidied text is then saved as a new file.")) }
        let data = text::save(&self.view.paras, b.enc);
        let Some(to) = shell::save_as(self.w, &p, &tf!("{}_정리.txt", "{}_tidy.txt", stem(&p))) else { return };
        let real = |p: &str| std::fs::canonicalize(p).ok();
        if to.to_lowercase() == p.to_lowercase() || real(&to).is_some_and(|t| Some(t) == real(&p)) { return self.say(t("원본에는 덮어쓰지 않습니다. 다른 이름으로 저장하세요.", "The original is never overwritten. Save under another name.")) }
        match std::fs::write(&to, data) { Ok(()) => self.say(&tf!("저장했습니다.\n{to}", "Saved.\n{to}")), Err(e) => self.say(&tf!("저장하지 못했습니다.\n{e}", "Could not save.\n{e}")) }
    }
    fn key(&mut self, k: u16) -> bool {
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) < 0 };
        let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
        match (VIRTUAL_KEY(k), ctrl) {
            (VK_SPACE, _) => { let y = if shift { self.view.prev() } else { self.view.next() }; self.moved(y) }
            (VK_NEXT, _) | (VK_RIGHT, false) => { let y = self.view.next(); self.moved(y) }
            (VK_PRIOR, _) | (VK_LEFT, false) => { let y = self.view.prev(); self.moved(y) }
            (VK_RIGHT, true) => self.chapter(1), (VK_LEFT, true) => self.chapter(-1),
            (VK_DOWN, _) => self.glide(1), (VK_UP, _) => self.glide(-1),
            (VK_HOME, _) => { let y = self.view.jump(0); self.moved(y) } (VK_END, _) => { let y = self.view.end(); self.moved(y) }
            (VK_F11, _) => self.full(),
            (VIRTUAL_KEY(0x30..=0x39 | 0x60..=0x69), false) if self.panel == Panel::Toc => { if self.typed.len() < 5 { self.typed.push((b'0' + (if k >= VK_NUMPAD0.0 { k - VK_NUMPAD0.0 } else { k - VK_0.0 }) as u8) as char) } self.choose() }
            (VK_BACK, _) if self.panel == Panel::Toc => { self.typed.pop(); self.choose() }
            (VK_RETURN, _) if self.panel == Panel::Toc => if let Some(i) = self.pick { self.act(Act::Go(i)); self.close() },
            (VK_F, true) | (VK_F3, _) => self.find(),
            (VK_ESCAPE, _) => if self.panel == Panel::Fonts { self.show(Panel::Look) } else if self.panel != Panel::None { self.act(Act::Panel(Panel::None)) } else if self.full { self.full() },
            (VK_O, true) => self.act(Act::Open), (VK_S, true) => self.export(),
            (VK_OEM_PLUS | VK_ADD, true) => self.act(Act::Size(1)), (VK_OEM_MINUS | VK_SUBTRACT, true) => self.act(Act::Size(-1)),
            (VK_T, false) if self.book.is_some() => self.show(Panel::Toc), (VK_V, false) => self.show(Panel::Look), (VK_R, false) => self.act(Act::Clean),
            _ => return false,
        }
        true
    }
    fn under(&self, x: f32, y: f32) -> Option<(Box4, Act)> { self.paint.as_ref()?.hits.iter().rev().find(|h| h.at.has(x, y)).map(|h| (h.at, h.act)) }
    fn pull(&mut self, y: f32) {
        let (_, big, top, room) = self.thumb;
        let f = ((y - self.grab - top) / (room - big).max(1.0)).clamp(0.0, 1.0);
        let Some(b) = &self.book else { return };
        let moved = if f >= 1.0 { self.view.end() } else { let mut p = (self.total as f64 * f as f64) as usize; while !b.raw.is_char_boundary(p) { p -= 1 } self.view.jump(p) };
        self.moved(moved);
    }
    fn press(&mut self, x: f32, y: f32) {
        match self.under(x, y) {
            Some((_, Act::Track)) => {
                let (t, big, ..) = self.thumb;
                self.grab = if (t..t + big).contains(&y) { y - t } else { big / 2.0 };
                self.drag = true;
                unsafe { SetCapture(self.w); }
                self.pull(y);
            }
            Some((_, x)) => self.act(x),
            // 판이 떠 있을 때 글을 누르면 판만 닫는다.
            None if self.panel != Panel::None => self.act(Act::Panel(Panel::None)),
            // 앞쪽은 본문의 왼쪽 30%와 그 바깥이다. 창이 넓어도 글에서 같은 곳이다.
            None => { let (w, h) = self.dips(); let t = self.text_box(w, h); if y > BAR && y < h - if self.full { 0.0 } else { FOOT } { let y = if x < t.l + (t.r - t.l) * 0.3 { self.view.prev() } else { self.view.next() }; self.moved(y) } }
        }
    }
    fn hover(&mut self, x: f32, y: f32) {
        let was = self.bar_shown();
        // 창을 다시 그리면 마우스가 그대로여도 신호가 온다.
        if (x, y) != self.mouse { self.hidden = false; if self.full { unsafe { SetTimer(Some(self.w), T_HIDE, 1800, None); } } }
        self.mouse = (x, y);
        let h = self.under(x, y).filter(|h| h.1 != Act::Nothing).map(|h| h.0);
        if h != self.hover || was != self.bar_shown() {
            self.hover = h; self.tip = false;
            unsafe { SetTimer(Some(self.w), T_TIP, 450, None); }
            self.redraw();
        }
    }
    fn wheel(&mut self, d: i32, x: f32, y: f32) {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) < 0 };
        self.wheel += d;
        let n = self.wheel / 120;
        if ctrl { if n != 0 { self.wheel -= n * 120; self.act(Act::Size(n)) } return }
        let over = self.under(x, y).is_some_and(|h| h.1 != Act::Track) && y >= BAR;
        if over && self.panel != Panel::None { self.wheel = 0; self.roll -= d as f32 * 0.8; self.hover = None; self.tip = false; return self.redraw() }
        let mut lines = 3u32;
        unsafe { let _ = SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, Some(&mut lines as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
        if lines == 0 { return }
        if lines > 50 { if n != 0 { self.wheel -= n * 120; let y = if n > 0 { self.view.prev() } else { self.view.next() }; self.moved(y) } return }
        let k = self.wheel * lines as i32 / 120;
        if k != 0 { self.wheel -= k * 120 / lines as i32; self.glide(-k) }
    }
    /// 시험할 때만 쓴다. 지금 모습을 글로 적는다.
    fn report(&mut self) {
        if std::env::var_os("SIMPLE_READER_DIR").is_none() { return }
        let k = self.scale();
        let (v, next) = self.view.page(self.view.top);
        let mut s = format!("skin={}\ntheme={}\ntip={}\nown={:06x},{:06x},{}\npath={}\npos={}\ntop={:?}\nnext={next:?}\npart={}\ntoc={}\nclean={}\nmessy={}\nparas={}\nfull={}\npanel={:?}\nnote={:?}\nraw={}\nroll={}\nlag={}\nword={}\nfound={}/{}\npick={:?}\nundo={}\npeek={}\nbar={}\n", self.conf.skin, self.conf.theme, self.tip, self.conf.own[0], self.conf.own[1], self.conf.theme, self.path.as_deref().unwrap_or(""), self.view.pos, self.view.top, self.part(), self.toc.len(), self.clean, self.messy, self.view.paras.len(), self.full, self.panel, self.note.as_ref().map(|n| &n.0), self.book.as_ref().map_or(0, |b| b.raw.len()), self.roll, self.lag, self.word, self.nth, self.found.len(), self.pick, self.undo.is_some(), self.peek, self.bar_shown());
        for p in v { s += &format!("line={}:{}+{}\n", p.para, p.line, p.count) }
        for h in &self.paint.as_ref().unwrap().hits { s += &format!("hit={:?}|{},{},{},{}|{}\n", h.act, (h.at.l * k) as i32, (h.at.t * k) as i32, (h.at.r * k) as i32, (h.at.b * k) as i32, h.tip) }
        let _ = std::fs::write(conf::dir().join("state.txt"), s);
    }
}

fn point(l: LPARAM) -> (f32, f32) { let k = a().scale(); ((l.0 & 0xFFFF) as i16 as f32 / k, (l.0 >> 16 & 0xFFFF) as i16 as f32 / k) }
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() || a().w.is_invalid() { return DefWindowProcW(h, m, wp, lp) }
    let app = a();
    match m {
        WM_PAINT | WM_PRINTCLIENT => {
            let mut p = PAINTSTRUCT::default();
            let dc = if m == WM_PAINT { BeginPaint(h, &mut p) } else { HDC(wp.0 as _) };
            if let Some(mut x) = app.paint.take() { x.draw(app, dc); app.paint = Some(x) }
            if m == WM_PAINT { let _ = EndPaint(h, &p); }
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_SIZE => if wp.0 != SIZE_MINIMIZED as usize { app.fit(); app.place(); app.touch() },
        WM_MOVE => app.touch(),
        WM_DPICHANGED => { let r = &*(lp.0 as *const RECT); if !app.full { let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); } app.fit() }
        WM_DISPLAYCHANGE => app.redraw(),
        WM_GETMINMAXINFO => { let i = &mut *(lp.0 as *mut MINMAXINFO); let k = app.scale(); i.ptMinTrackSize = POINT { x: (420.0 * k) as i32, y: (320.0 * k) as i32 } }
        // 다른 창에서 돌아오려고 누른 것으로 쪽이 넘어가지 않게 한다.
        WM_MOUSEACTIVATE => { app.eat = (lp.0 & 0xFFFF) as u32 == HTCLIENT; return LRESULT(MA_ACTIVATE as isize) }
        WM_ACTIVATE => if wp.0 & 0xFFFF == 0 { app.eat = false },
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let (x, y) = point(lp);
            let eat = std::mem::take(&mut app.eat);
            if eat && app.under(x, y).is_none() { return LRESULT(0) }
            app.tip = false; let _ = KillTimer(Some(h), T_TIP);
            app.press(x, y)
        }
        WM_LBUTTONUP => if app.drag { app.drag = false; let _ = ReleaseCapture(); app.redraw() } else if app.peek { app.peek = false; let _ = ReleaseCapture(); app.redraw() },
        WM_CAPTURECHANGED => { app.drag = false; if app.peek { app.peek = false; app.redraw() } }
        WM_COMMAND if wp.0 as u32 == ABOUT as u32 && lp.0 == 0 => app.about(),
        WM_NEWS => if let Some(r) = about::daily_found() { app.conf.update.learn(&r); app.news = r; app.save(); app.title(); app.redraw() },
        WM_COMMAND => if (wp.0 >> 16) as u32 == EN_CHANGE && lp.0 == app.edit.0 as isize { app.search() },
        WM_CTLCOLOREDIT => {
            let (bg, fg) = app.conf.colors();
            let rgb = |c: u32| COLORREF((c & 255) << 16 | c & 0xFF00 | c >> 16);
            let dc = HDC(wp.0 as _);
            SetTextColor(dc, rgb(fg)); SetBkColor(dc, rgb(conf::mix(bg, fg, 0.14))); SetDCBrushColor(dc, rgb(conf::mix(bg, fg, 0.14)));
            return LRESULT(GetStockObject(DC_BRUSH).0 as isize)
        }
        WM_MBUTTONDOWN => { let y = app.view.next(); app.moved(y) }
        WM_XBUTTONDOWN => { let y = if wp.0 >> 16 & 1 == 1 { app.view.prev() } else { app.view.next() }; app.moved(y); return LRESULT(1) }
        WM_MOUSEMOVE => {
            let (x, y) = point(lp);
            if app.drag { app.pull(y) } else { app.hover(x, y) }
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            // 시험은 진짜 마우스를 움직이지 않아, 켜 두면 곧바로 「벗어났다」는 신호가 온다.
            if std::env::var_os("SIMPLE_READER_DIR").is_none() { let _ = TrackMouseEvent(&mut t); }
        }
        // WM_MOUSELEAVE
        0x2A3 => { app.mouse = (-1.0, 9999.0); if app.hover.take().is_some() || app.full { app.tip = false; app.redraw() } }
        WM_MOUSEWHEEL => {
            // 휠 신호의 위치는 화면 기준이다.
            let mut p = POINT { x: (lp.0 & 0xFFFF) as i16 as i32, y: (lp.0 >> 16 & 0xFFFF) as i16 as i32 };
            let _ = ScreenToClient(h, &mut p);
            let k = app.scale();
            app.wheel((wp.0 >> 16) as u16 as i16 as i32, p.x as f32 / k, p.y as f32 / k)
        }
        WM_KEYDOWN => if !app.key(wp.0 as u16) { return DefWindowProcW(h, m, wp, lp) },
        WM_SETCURSOR if (lp.0 & 0xFFFF) as u32 == HTCLIENT => { if app.hidden { SetCursor(None); } else { let hand = app.hover.is_some() && app.under(app.mouse.0, app.mouse.1).is_some_and(|h| h.1 != Act::Track); SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok()); } return LRESULT(1) }
        WM_TIMER => { let _ = KillTimer(Some(h), wp.0); match wp.0 {
            T_SAVE => if app.dirty { app.save(); if app.dirty { app.say(t("설정을 저장하지 못했습니다. 읽던 곳이 기억되지 않을 수 있습니다.", "Could not save the settings. Your position may not be remembered.")) } },
            T_TIP => if app.hover.is_some() { app.tip = true; app.redraw() },
            T_SLIDE => app.redraw(),
            T_CLOCK => if app.conf.skin == 4 || app.full { app.redraw() },
            T_NOTE => { app.note = None; app.redraw() }
            T_HIDE => if app.full && app.panel == Panel::None && !app.bar_shown() { app.hidden = true; SetCursor(None); },
            _ => {}
        } }
        WM_DROPFILES => {
            let d = HDROP(wp.0 as _);
            let n = DragQueryFileW(d, 0, None) as usize;
            let mut b = vec![0u16; n + 1];
            DragQueryFileW(d, 0, Some(&mut b));
            DragFinish(d);
            app.open(&String::from_utf16_lossy(&b[..n]));
        }
        WM_COPYDATA => {
            let c = &*(lp.0 as *const COPYDATASTRUCT);
            if c.dwData == 0x5352 && !c.lpData.is_null() {
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(c.lpData as *const u16, c.cbData as usize / 2));
                if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
                let _ = SetForegroundWindow(h);
                if !s.is_empty() { app.open(&s) }
            }
            return LRESULT(1);
        }
        x if x == WM_APP + 1 => app.report(),
        WM_QUERYENDSESSION => { app.save(); return LRESULT(1) }
        WM_CLOSE => { app.sweep(); app.save(); let _ = DestroyWindow(h); }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}

fn main() {
    unsafe {
        let mut args: Vec<_> = std::env::args_os().skip(1).collect();
        update::after(&mut args);
        let conf = Conf::load();
        lang::set(&conf.lang);
        let arg = args.first().map(|p| std::path::absolute(p).map_or_else(|_| p.to_string_lossy().into_owned(), |p| p.to_string_lossy().into_owned()));
        // 시험하는 창이 쓰고 계신 창을 건드리지 않게 이름을 달리한다.
        let class = HSTRING::from(match std::env::var("SIMPLE_READER_DIR") { Ok(d) => format!("SimpleReader-{d}"), _ => "SimpleReader".into() }.chars().take(250).collect::<String>());
        if let Ok(w) = FindWindowW(&class, None) {
            let mut pid = 0;
            GetWindowThreadProcessId(w, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            let s = wide(&arg.unwrap_or_default());
            let c = COPYDATASTRUCT { dwData: 0x5352, cbData: (s.len() as u32 - 1) * 2, lpData: s.as_ptr() as _ };
            SendMessageW(w, WM_COPYDATA, None, Some(LPARAM(&c as *const _ as isize)));
            return;
        }
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        let paint = match Paint::new() { Ok(p) => p, Err(e) => { MessageBoxW(None, &HSTRING::from(tf!("글자를 그릴 준비를 하지 못했습니다.\n{e}", "Could not prepare text drawing.\n{e}")), tw!("심플리더", "Simple Reader"), MB_OK); return } };
        let inst = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);
        let c = WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: inst, hIcon: LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default(), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: PCWSTR(class.as_ptr()), ..Default::default() };
        RegisterClassW(&c);
        let app = Box::new(App {
            news: None,
            w: HWND::default(), conf, view: view::View::new(), paint: Some(paint), book: None, path: None, size: 0, total: 0, toc: vec![], clean: false, messy: false, seen: 0,
            panel: Panel::None, roll: 0.0, reveal: false, hover: None, tip: false, drag: false, grab: 0.0, thumb: (0.0, 0.0, 0.0, 1.0), full: false, back: (WINDOWPLACEMENT::default(), 0), mouse: (-1.0, 9999.0), hidden: false, wheel: 0,
            note: None, fonts: vec![], gone: vec![], dirty: false, eat: false, lag: 0.0, when: None, peek: false, kept: 0.0, undo: None, typed: String::new(), pick: None, drop: vec![], edit: HWND::default(), word: String::new(), found: vec![], nth: 0, from: 0,
        });
        APP = Box::into_raw(app);
        let app = a();
        let win = app.conf.win;
        let Ok(w) = CreateWindowExW(WS_EX_ACCEPTFILES, &class, tw!("심플리더", "Simple Reader"), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 900, 1000, None, None, Some(inst), None) else { return };
        app.w = w;
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let _ = GetWindowPlacement(w, &mut p);
        let r = RECT { left: win[0], top: win[1], right: win[0] + win[2], bottom: win[1] + win[3] };
        // 떼어 낸 모니터에 있던 창은 주 모니터에 새로 놓는다.
        if win[2] > 200 && win[3] > 150 && !MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_invalid() { p.rcNormalPosition = r } else {
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(w, MONITOR_DEFAULTTOPRIMARY), &mut m);
            let (k, k2) = (m.rcWork, app.scale());
            let mut o = RECT { left: 0, top: 0, right: (conf::FIRST.0 * k2) as i32, bottom: (conf::FIRST.1 * k2) as i32 };
            let _ = AdjustWindowRectExForDpi(&mut o, WS_OVERLAPPEDWINDOW, false, WS_EX_ACCEPTFILES, GetDpiForWindow(w));
            let (ww, hh) = ((o.right - o.left).min(k.right - k.left), (o.bottom - o.top).min(k.bottom - k.top));
            let (x, y) = ((k.right - k.left - ww) / 2, (k.bottom - k.top - hh) / 2);
            p.rcNormalPosition = RECT { left: x, top: y, right: x + ww, bottom: y + hh };
        }
        p.showCmd = if app.conf.max { SW_SHOWMAXIMIZED.0 } else { SW_SHOWNORMAL.0 } as u32;
        app.dress();
        let last = app.conf.books.first().map(|b| b.path.clone());
        if let Some(f) = arg { app.open(&f) } else if let Some(f) = last.filter(|f| std::path::Path::new(f).exists()) { app.open(&f) }
        let _ = SetWindowPlacement(w, &p);
        app.fit();
        KIT.clean();
        if app.conf.update.due(std::env::var_os("SIMPLE_READER_DIR").is_some()) { about::daily(KIT, w.0, WM_NEWS) }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            // 찾는 글 칸에서도 쪽을 넘기고 다음 것으로 가는 글쇠는 그대로 듣는다.
            let app = a();
            if m.message == WM_KEYDOWN && !app.edit.is_invalid() && m.hwnd == app.edit {
                let down = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0;
                match VIRTUAL_KEY(m.wParam.0 as u16) {
                    VK_RETURN | VK_F3 => { app.act(Act::Next(if down(VK_SHIFT) { -1 } else { 1 })); continue }
                    VK_ESCAPE => { app.close(); continue }
                    VK_F if down(VK_CONTROL) => { app.find(); continue }
                    VK_NEXT | VK_PRIOR | VK_F11 => { app.key(m.wParam.0 as u16); continue }
                    _ => {}
                }
            }
            let _ = TranslateMessage(&m); DispatchMessageW(&m); }
    }
}
