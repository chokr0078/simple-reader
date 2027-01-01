//! 창 안을 모두 직접 그린다. 그리면서 누를 수 있는 곳을 `hits` 에 적어, 보이는 것과 눌리는 것이 어긋나지 않게 한다.

use crate::conf::*;
use crate::*;
use windows::Win32::Graphics::Direct2D::{Common::*, *};
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_numerics::Vector2;

#[path = "skin.rs"] mod skin;
pub use skin::around;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Box4 { pub l: f32, pub t: f32, pub r: f32, pub b: f32 }
impl Box4 {
    pub const fn new(l: f32, t: f32, r: f32, b: f32) -> Box4 { Box4 { l, t, r, b } }
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.l && x < self.r && y >= self.t && y < self.b }
    pub fn pad(&self, d: f32) -> Box4 { Box4::new(self.l + d, self.t + d, self.r - d, self.b - d) }
    fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.l, top: self.t, right: self.r, bottom: self.b } }
}
pub struct Hit { pub at: Box4, pub act: Act, pub tip: String }
#[derive(Clone, Copy, PartialEq)] enum Side { Left, Mid, Right }

pub struct Paint {
    _d2: ID2D1Factory, pub dw: IDWriteFactory, rt: ID2D1DCRenderTarget,
    dc: HDC, bmp: HBITMAP, old: HGDIOBJ, size: (i32, i32),
    forms: Vec<((u32, u8, String), IDWriteTextFormat)>,
    pub hits: Vec<Hit>,
    /// (바탕, 글자)
    c: (u32, u32),
}
fn color(c: u32, a: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { r: (c >> 16 & 255) as f32 / 255.0, g: (c >> 8 & 255) as f32 / 255.0, b: (c & 255) as f32 / 255.0, a } }

pub const BAR: f32 = 44.0;
pub const FOOT: f32 = 26.0;
pub const PANEL: f32 = 336.0;
/// 찾기 띠의 글 칸
pub fn find_box(w: f32, h: f32) -> Box4 { Box4::new(14.0, h - FOOT - 39.0, (w - 220.0).clamp(150.0, 420.0), h - FOOT - 7.0) }
const ICON: &str = "Segoe MDL2 Assets";

impl Paint {
    pub fn new() -> Result<Paint> {
        unsafe {
            let d2: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let p = D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE }, ..Default::default() };
            let rt = d2.CreateDCRenderTarget(&p)?;
            Ok(Paint { _d2: d2, dw, rt, dc: CreateCompatibleDC(None), bmp: HBITMAP::default(), old: HGDIOBJ::default(), size: (0, 0), forms: vec![], hits: vec![], c: (0, 0) })
        }
    }
    fn fill(&self, b: Box4, c: u32) { unsafe { if let Ok(x) = self.rt.CreateSolidColorBrush(&color(c, 1.0), None) { self.rt.FillRectangle(&b.d2d(), &x) } } }
    fn round(&self, b: Box4, r: f32, c: u32) { unsafe { if let Ok(x) = self.rt.CreateSolidColorBrush(&color(c, 1.0), None) { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: r, radiusY: r }, &x) } } }
    fn edge(&self, b: Box4, r: f32, c: u32, w: f32) { unsafe { if let Ok(x) = self.rt.CreateSolidColorBrush(&color(c, 1.0), None) { self.rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: b.pad(w / 2.0).d2d(), radiusX: r, radiusY: r }, &x, w, None) } } }
    fn form(&mut self, face: &str, size: f32, bold: bool, side: Side, wrap: bool) -> Option<IDWriteTextFormat> {
        let key = ((size * 10.0) as u32, bold as u8 | (side as u8) << 1 | (wrap as u8) << 3, face.to_string());
        if let Some(f) = self.forms.iter().find(|f| f.0 == key) { return Some(f.1.clone()) }
        let f = unsafe {
            let f = self.dw.CreateTextFormat(&HSTRING::from(face), None, if bold { DWRITE_FONT_WEIGHT_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL }, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("ko-kr")).ok()?;
            let _ = f.SetTextAlignment(match side { Side::Left => DWRITE_TEXT_ALIGNMENT_LEADING, Side::Mid => DWRITE_TEXT_ALIGNMENT_CENTER, Side::Right => DWRITE_TEXT_ALIGNMENT_TRAILING });
            if !wrap {
                let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                if let Ok(s) = self.dw.CreateEllipsisTrimmingSign(&f) { let _ = f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &s); }
            }
            f
        };
        if self.forms.len() > 200 { self.forms.clear() }
        self.forms.push((key, f.clone()));
        Some(f)
    }
    #[allow(clippy::too_many_arguments)]
    fn say(&mut self, s: &str, b: Box4, c: u32, face: &str, size: f32, bold: bool, side: Side, wrap: bool) {
        let Some(f) = self.form(face, size, bold, side, wrap) else { return };
        let t: Vec<u16> = s.encode_utf16().collect();
        unsafe { if let Ok(x) = self.rt.CreateSolidColorBrush(&color(c, 1.0), None) { self.rt.DrawText(&t, &f, &b.d2d(), &x, D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, DWRITE_MEASURING_MODE_NATURAL) } }
    }
    fn label(&mut self, s: &str, b: Box4, c: u32, size: f32, side: Side) { self.say(s, b, c, t("맑은 고딕", "Segoe UI"), size, false, side, false) }
    fn hot(&self, a: &App, b: Box4) -> bool { a.hover.is_some_and(|h| h == b) }
    fn hit(&mut self, at: Box4, act: Act, tip: &str) { self.hits.push(Hit { at, act, tip: tip.into() }) }
    fn tone(&self, t: f32) -> u32 { mix(self.c.0, self.c.1, t) }
    /// 덜 눈에 띄게 적는 글의 색. 어느 배색에서나 읽히도록 대비 4.5배는 지킨다.
    fn quiet(&self, t: f32) -> u32 { (0..).map(|i| t + i as f32 * 0.04).take_while(|t| *t < 1.0).map(|t| self.tone(t)).find(|c| contrast(self.tone(0.07), *c) >= 4.5).unwrap_or(self.c.1) }

    /// 그림 단추
    #[allow(clippy::too_many_arguments)]
    fn icon(&mut self, a: &App, b: Box4, glyph: &str, act: Act, on: bool, dot: bool, tip: &str) {
        if self.hot(a, b) { self.round(b, 6.0, self.tone(0.14)) } else if on { self.round(b, 6.0, self.tone(0.09)) }
        let c = if on { self.c.1 } else { self.quiet(0.72) };
        self.say(glyph, b, c, ICON, if glyph == "\u{E8BB}" { 11.0 } else { 16.0 }, false, Side::Mid, false);
        if dot { let (x, y) = (b.r - 10.0, b.t + 8.0); self.round(Box4::new(x - 3.0, y - 3.0, x + 3.0, y + 3.0), 3.0, 0xD9A441) }
        self.hit(b, act, tip);
    }
    /// 글자 단추
    fn button(&mut self, a: &App, b: Box4, s: &str, act: Act, on: bool, tip: &str) {
        let c = if self.hot(a, b) { 0.20 } else if on { 0.24 } else { 0.10 };
        self.round(b, 6.0, self.tone(c));
        self.label(s, b, if on { self.c.1 } else { self.tone(0.82) }, 13.0, Side::Mid);
        self.hit(b, act, tip);
    }
    fn stepper(&mut self, a: &App, b: Box4, value: &str, less: Act, more: Act, name: &str) {
        self.button(a, Box4::new(b.l, b.t, b.l + 34.0, b.b), "−", less, false, &tf!("{name} 줄이기", "Decrease {name}"));
        self.label(value, Box4::new(b.l + 34.0, b.t, b.r - 34.0, b.b), self.c.1, 13.0, Side::Mid);
        self.button(a, Box4::new(b.r - 34.0, b.t, b.r, b.b), "+", more, false, &tf!("{name} 늘리기", "Increase {name}"));
    }

    /// 창에 그린다. `to` 는 화면이나, 사진을 찍는 도구가 준 곳이다.
    pub fn draw(&mut self, a: &mut App, to: HDC) {
        unsafe {
            let mut r = RECT::default();
            let _ = GetClientRect(a.w, &mut r);
            let (w, h) = (r.right.max(1), r.bottom.max(1));
            if self.size != (w, h) {
                if !self.bmp.is_invalid() { SelectObject(self.dc, self.old); let _ = DeleteObject(self.bmp.into()); }
                let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
                let mut bits = std::ptr::null_mut();
                let Ok(b) = CreateDIBSection(None, &i, DIB_RGB_COLORS, &mut bits, None, 0) else { return };
                self.bmp = b; self.old = SelectObject(self.dc, b.into()); self.size = (w, h);
            }
            if self.rt.BindDC(self.dc, &r).is_err() { return }
            let k = a.scale();
            self.rt.SetDpi(96.0 * k, 96.0 * k);
            self.rt.BeginDraw();
            self.scene(a, w as f32 / k, h as f32 / k);
            let _ = self.rt.EndDraw(None, None);
            let _ = GdiFlush();
            let _ = BitBlt(to, 0, 0, w, h, Some(self.dc), 0, 0, SRCCOPY);
        }
    }
    fn scene(&mut self, a: &mut App, w: f32, h: f32) {
        self.hits.clear();
        self.c = a.conf.colors();
        let (bg, fg) = self.c;
        let dark = luma(bg) < luma(fg);
        unsafe {
            // 어두운 바탕의 밝은 글자는 번져 보이기 쉬워 대비를 낮추고, 밝은 바탕에서는 조금 높인다.
            let (gamma, sharp) = if dark { (1.8, 0.15) } else { (1.8, 0.6) };
            let color = a.color_text();
            if let Ok(p) = self.dw.CreateCustomRenderingParams(gamma, sharp, if color { 1.0 } else { 0.0 }, DWRITE_PIXEL_GEOMETRY_RGB, DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC) { self.rt.SetTextRenderingParams(&p) }
            self.rt.SetTextAntialiasMode(if color { D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE } else { D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE });
        }
        self.fill(Box4::new(0.0, 0.0, w, h), bg);
        let text = a.text_box(w, h);
        self.skin_back(a, text, w, h);
        if a.view.paras.is_empty() { self.hello(w, h) } else { self.book(a, text, w, h) }
        self.c = a.conf.frame();
        if !a.full { if !self.skin_foot(a, w, h) { self.foot(a, w, h) } } else if a.conf.skin != 4 && !a.view.paras.is_empty() {
            // 전체 화면에서는 회차와 시각을 흐리게 두고, 마우스를 위나 아래 끝으로 옮기면 또렷해진다.
            if a.bar_shown() { self.fill(Box4::new(0.0, h - FOOT, w, h), self.tone(0.045)) }
            self.foot(a, w, h)
        }
        if a.bar_shown() { self.bar(a, w) }
        self.c = (bg, fg);
        match if a.peek { Panel::None } else { a.panel } { Panel::None => {} Panel::Find => self.find(a, w, h), Panel::Look => self.look(a, w, h), Panel::Fonts => self.fonts(a, w, h), Panel::Toc => self.toc(a, w, h), Panel::Recent => self.recent(a, h), Panel::More => self.more(a, w, h) }
        if let Some((s, _)) = &a.note {
            let s = s.clone();
            let long = |l: &str| l.chars().map(|c| if lang::english() { 6.3 } else if c.is_ascii() { 7.5 } else { 13.5 }).sum::<f32>();
            let wide = (s.lines().map(long).fold(0.0, f32::max) + 40.0).min(w - 24.0);
            let high = 22.0 + 18.0 * s.lines().map(|l| (long(l) / (wide - 32.0)).ceil().max(1.0)).sum::<f32>();
            let y = h - FOOT - if a.panel == Panel::Find { 62.0 } else { 18.0 };
            let b = Box4::new((w - wide) / 2.0, y - high, (w + wide) / 2.0, y);
            self.round(b, 8.0, self.tone(0.18)); self.edge(b, 8.0, self.tone(0.32), 1.0);
            self.say(&s, Box4::new(b.l + 16.0, b.t + 10.0, b.r - 12.0, b.b), fg, t("맑은 고딕", "Segoe UI"), 13.0, false, Side::Left, true);
        }
        if let (true, Some(t)) = (a.tip, a.hover.and_then(|b| self.hits.iter().rev().find(|x| x.at == b)).map(|x| (x.at, x.tip.clone())).filter(|x| !x.1.is_empty())) {
            let wide = t.1.chars().map(|c| if lang::english() { 6.1 } else if c.is_ascii() { 7.0 } else { 12.5 }).sum::<f32>() + 20.0;
            let l = ((t.0.l + t.0.r - wide) / 2.0).clamp(6.0, (w - wide - 6.0).max(6.0));
            let y = if t.0.b + 34.0 < h { t.0.b + 6.0 } else { t.0.t - 32.0 };
            let b = Box4::new(l, y, l + wide, y + 26.0);
            self.round(b, 5.0, self.tone(0.22)); self.edge(b, 5.0, self.tone(0.38), 1.0);
            self.label(&t.1, b, fg, 12.0, Side::Mid);
        }
    }
    fn hello(&mut self, w: f32, h: f32) {
        self.say(t("소설 파일을 여기로 끌어다 놓거나 왼쪽 위의 열기를 누르세요.\n\ntxt 와 epub 을 엽니다.", "Drop a book here, or press Open at the top left.\n\nOpens txt and epub."), Box4::new(20.0, h * 0.42, w - 20.0, h * 0.42 + 90.0), self.tone(0.66), t("맑은 고딕", "Segoe UI"), 15.0, false, Side::Mid, true);
    }
    fn book(&mut self, a: &mut App, t: Box4, w: f32, h: f32) {
        let (_, next) = a.view.page(a.view.top);
        // 미끄러지는 동안에는 지나온 줄까지 함께 놓고 조금씩 옮긴다.
        let (lag, k) = (a.ease(), a.scale());
        let (v, off) = if lag > 0.0 { let (at, up) = a.view.above(lag); (a.view.fill(at, t.b - t.t + up).0, lag - up) } else if lag < 0.0 { (a.view.fill(a.view.top, t.b - t.t - lag).0, lag) } else { (a.view.page(a.view.top).0, 0.0) };
        let off = (off * k).round() / k;
        let now = if a.panel == Panel::Find { a.found.get(a.nth).copied() } else { None };
        unsafe {
            self.rt.PushAxisAlignedClip(&Box4::new(0.0, t.t, w, if lag == 0.0 { h } else { t.b }).d2d(), D2D1_ANTIALIAS_MODE_ALIASED);
            let (Ok(ink), Ok(head)) = (self.rt.CreateSolidColorBrush(&color(self.c.1, 1.0), None), self.rt.CreateSolidColorBrush(&color(if a.conf.skin == 4 { self.c.1 } else { head_color(self.c.0, self.c.1) }, 1.0), None)) else { return };
            for p in &v {
                let Some(l) = a.view.lay(p.para) else { continue };
                let y = t.t + p.y + off;
                self.rt.PushAxisAlignedClip(&Box4::new(t.l - 12.0, y, t.r + 24.0, y + l.h * p.count as f32).d2d(), D2D1_ANTIALIAS_MODE_ALIASED);
                if let Some((_, at)) = now.filter(|n| n.0 == p.para) {
                    let c = mix(self.c.0, 0xD9A441, 0.42);
                    for (x, top, wide, high) in a.view.boxes(p.para, at, a.word.len()) { let y = y - l.h * p.line as f32 + top; self.round(Box4::new(t.l + x - 1.0, y + high * 0.12, t.l + x + wide + 1.0, y + high * 0.88), 3.0, c) }
                }
                self.rt.DrawTextLayout(Vector2 { X: t.l, Y: y - l.h * p.line as f32 }, &l.it, if a.view.paras[p.para].kind == Kind::Head { &head } else { &ink }, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
                self.rt.PopAxisAlignedClip();
            }
            self.rt.PopAxisAlignedClip();
        }
        a.seen = next.map_or(a.total, |n| a.view.raw(n));
        self.skin_text(a, t, w, h);
        let ink = self.c;
        if !a.full { self.c = a.conf.frame() }
        // 스크롤 막대도 배색에 맞춘다.
        let (top, bottom) = (if a.full { 0.0 } else { BAR }, h - if a.full { 0.0 } else { FOOT });
        let track = Box4::new(w - 16.0, top, w, bottom);
        let room = bottom - top;
        let big = (room * (a.seen - a.view.pos.min(a.seen)) as f32 / a.total.max(1) as f32).clamp(36.0, room.max(36.0));
        let y = top + (room - big) * a.view.pos as f32 / (a.total - (a.seen - a.view.pos.min(a.seen))).max(1) as f32;
        let thumb = Box4::new(w - 11.0, y.min(bottom - big), w - 5.0, (y + big).min(bottom)).pad(0.0);
        let on = a.drag || self.hot(a, track);
        if !a.full || on { self.round(thumb, 3.0, self.tone(if on { 0.42 } else { 0.20 })) }
        a.thumb = (thumb.t, big, top, room);
        self.hit(track, Act::Track, "");
        self.c = ink;
    }
    fn foot(&mut self, a: &App, w: f32, h: f32) {
        let b = Box4::new(16.0, h - FOOT, w - 22.0, h);
        let dim = if a.full && !a.bar_shown() { self.tone(0.36) } else { self.quiet(0.52) };
        if a.total == 0 || a.view.paras.is_empty() { return }
        let n = a.toc.partition_point(|c| c.at < a.seen.max(1));
        let now = a.toc.partition_point(|c| c.at <= a.view.pos).max(if n > 0 && a.toc[0].at < a.seen { 1 } else { 0 });
        if now > 0 { let s = format!("{}   {}/{}", a.toc[now - 1].title, now, a.toc.len()); self.label(&s, Box4 { r: b.r - if a.full { 160.0 } else { 80.0 }, ..b }, dim, 12.0, Side::Left) }
        let s = if a.full { format!("{}     {}", clock(a.w), a.percent()) } else { a.percent() };
        self.label(&s, b, dim, 12.0, Side::Right);
    }
    fn bar(&mut self, a: &App, w: f32) {
        self.fill(Box4::new(0.0, 0.0, w, BAR), self.tone(0.045));
        if a.full { self.hit(Box4::new(0.0, 0.0, w, BAR), Act::Nothing, "") }
        let at = |i: f32| Box4::new(8.0 + i * 40.0, 5.0, 44.0 + i * 40.0, 39.0);
        let end = |i: f32| Box4::new(w - 44.0 - i * 40.0, 5.0, w - 8.0 - i * 40.0, 39.0);
        let open = !a.view.paras.is_empty();
        self.icon(a, at(0.0), "\u{E8E5}", Act::Open, false, false, t("열기 (Ctrl+O)", "Open (Ctrl+O)"));
        self.icon(a, at(1.0), "\u{E81C}", Act::Panel(Panel::Recent), a.panel == Panel::Recent, false, t("읽던 책", "Recent books"));
        if open {
            self.icon(a, at(2.0), "\u{E8FD}", Act::Panel(Panel::Toc), a.panel == Panel::Toc, false, t("회차 목차 (T)", "Chapters (T)"));
            let tip = if a.clean { t("글 정리 끄기 (R)", "Turn off tidy-up (R)") } else if a.messy { t("글 정리 — 줄이 흐트러진 글로 보입니다 (R)", "Tidy up — the line breaks look broken (R)") } else { t("글 정리 켜기 (R)", "Tidy up the text (R)") };
            self.icon(a, at(3.0), "\u{EA99}", Act::Clean, a.clean, a.messy && !a.clean, tip);
            if a.clean { self.icon(a, at(4.0), "\u{E792}", Act::Save, false, false, t("정리한 글을 새 파일로 저장 (Ctrl+S)", "Save the tidied text as a new file (Ctrl+S)")) }
            self.icon(a, at(if a.clean { 5.0 } else { 4.0 }), "\u{E721}", Act::Panel(Panel::Find), a.panel == Panel::Find, false, t("글 안에서 찾기 (Ctrl+F)", "Find in text (Ctrl+F)"));
        }
        let l = if !open { 100.0 } else if a.clean { 256.0 } else { 216.0 };
        self.label(&a.name(), Box4::new(l, 0.0, w - 140.0, BAR), self.quiet(0.6), 13.0, Side::Left);
        self.icon(a, end(0.0), "\u{E712}", Act::Panel(Panel::More), a.panel == Panel::More, false, t("더 보기", "More"));
        self.icon(a, end(1.0), if a.full { "\u{E73F}" } else { "\u{E740}" }, Act::Full, false, false, if a.full { t("전체 화면 끝내기 (F11)", "Leave full screen (F11)") } else { t("전체 화면 (F11)", "Full screen (F11)") });
        self.icon(a, end(2.0), "\u{E8D2}", Act::Panel(Panel::Look), matches!(a.panel, Panel::Look | Panel::Fonts), false, t("화면 설정 — 배색·글꼴·줄 간격 (V)", "Display — colors, font, spacing (V)"));
    }

    /// 옆에 뜨는 판의 바탕. 안쪽을 돌려준다.
    fn panel(&mut self, a: &mut App, l: f32, h: f32, title: &str) -> Box4 {
        let b = Box4::new(l, BAR, l + PANEL, h - if a.full { 0.0 } else { FOOT });
        self.fill(b, self.tone(0.07));
        self.fill(if l > 1.0 { Box4 { r: b.l + 1.0, ..b } } else { Box4 { l: b.r - 1.0, ..b } }, self.tone(0.18));
        self.hit(b, Act::Nothing, "");
        self.say(title, Box4::new(b.l + 18.0, b.t + 6.0, b.r - 50.0, b.t + 44.0), self.c.1, t("맑은 고딕", "Segoe UI"), 14.0, true, Side::Left, false);
        self.icon(a, Box4::new(b.r - 44.0, b.t + 8.0, b.r - 12.0, b.t + 40.0), "\u{E8BB}", Act::Panel(Panel::None), false, false, t("닫기 (Esc)", "Close (Esc)"));
        if a.panel == Panel::Look { self.icon(a, Box4::new(b.r - 80.0, b.t + 8.0, b.r - 48.0, b.t + 40.0), "\u{E7B3}", Act::Peek, false, false, t("누르고 있는 동안 판을 치우고 글 보기", "Hold to hide this panel and see the text")) }
        Box4 { t: b.t + 48.0, ..b }
    }
    /// 위아래로 넘치는 목록. 보이는 것만 `f` 로 그린다.
    fn list(&mut self, a: &mut App, b: Box4, n: usize, high: f32, mut f: impl FnMut(&mut Paint, &App, usize, Box4)) {
        let most = (n as f32 * high - (b.b - b.t)).max(0.0);
        a.roll = a.roll.clamp(0.0, most);
        unsafe { self.rt.PushAxisAlignedClip(&b.d2d(), D2D1_ANTIALIAS_MODE_ALIASED) }
        let k = (a.roll / high) as usize;
        for i in k..n.min(k + ((b.b - b.t) / high) as usize + 2) {
            let y = b.t + i as f32 * high - a.roll;
            let r = Box4::new(b.l + 8.0, y, b.r - 12.0, y + high);
            let from = self.hits.len();
            f(self, a, i, r);
            // 판 밖으로 넘친 곳은 눌리지 않게 한다.
            for x in &mut self.hits[from..] { x.at.t = x.at.t.max(b.t); x.at.b = x.at.b.min(b.b) }
        }
        self.slider(b, n as f32 * high, a.roll);
        unsafe { self.rt.PopAxisAlignedClip() }
    }
    /// 판이 넘칠 때 어디쯤인지 보이는 막대
    fn slider(&mut self, b: Box4, all: f32, roll: f32) {
        let room = b.b - b.t;
        if all <= room { return }
        let big = (room * room / all).max(30.0);
        let y = b.t + (room - big) * roll / (all - room);
        self.round(Box4::new(b.r - 8.0, y, b.r - 4.0, y + big), 2.0, self.tone(0.3));
    }
    fn row(&mut self, a: &App, r: Box4, act: Act, on: bool) {
        // 목록의 위아래에서 잘린 항목도 같은 곳으로 알아본다.
        let hot = a.hover.is_some_and(|h| h.l == r.l && h.b > r.t + 0.5 && h.t < r.b - 0.5 && h.b - h.t <= r.b - r.t + 0.5);
        if hot { self.round(Box4 { b: r.b - 1.0, ..r }, 6.0, self.tone(0.15)) } else if on { self.round(Box4 { b: r.b - 1.0, ..r }, 6.0, self.tone(0.11)) }
        self.hit(r, act, "");
    }
    fn toc(&mut self, a: &mut App, _w: f32, h: f32) {
        let b = self.panel(a, 0.0, h, &if a.typed.is_empty() { tf!("회차 목차 {}", "Chapters ({})", a.toc.len()) } else { tf!("{}화로 — {}", "Go to {} — {}", a.typed, if a.pick.is_some() { "Enter" } else { t("없음", "none") }) });
        if a.toc.is_empty() { self.say(t("회차 제목을 찾지 못했습니다.", "No chapter titles were found."), Box4::new(b.l + 18.0, b.t + 6.0, b.r - 18.0, b.t + 80.0), self.tone(0.6), t("맑은 고딕", "Segoe UI"), 13.0, false, Side::Left, true); return }
        let now = a.toc.partition_point(|c| c.at <= a.view.pos).max(1) - 1;
        if a.reveal { a.reveal = false; a.roll = a.pick.unwrap_or(now) as f32 * 34.0 - (b.b - b.t) / 2.0 }
        self.list(a, b, a.toc.len(), 34.0, |p, a, i, r| {
            p.row(a, r, Act::Go(i), i == now || a.pick == Some(i));
            if i == now { p.round(Box4::new(r.l, r.t + 7.0, r.l + 3.0, r.b - 8.0), 1.5, 0xD9A441) }
            if a.pick == Some(i) { p.edge(Box4 { b: r.b - 1.0, ..r }, 6.0, 0xD9A441, 1.5) }
            let c = &a.toc[i];
            p.label(&c.title, Box4 { l: r.l + 10.0 + c.level as f32 * 16.0, r: r.r - 8.0, ..r }, if i == now { p.c.1 } else { p.tone(0.75) }, 13.0, Side::Left);
        });
    }
    fn recent(&mut self, a: &mut App, h: f32) {
        let b = self.panel(a, 0.0, h, t("읽던 책", "Recent books"));
        if a.conf.books.is_empty() { self.say(t("아직 읽은 책이 없습니다.", "No books yet."), Box4::new(b.l + 18.0, b.t + 6.0, b.r - 18.0, b.t + 80.0), self.tone(0.6), t("맑은 고딕", "Segoe UI"), 13.0, false, Side::Left, true); return }
        self.list(a, b, a.conf.books.len(), 50.0, |p, a, i, r| {
            let here = a.path.as_deref() == Some(a.conf.books[i].path.as_str());
            let out = a.drop.contains(&a.conf.books[i].path);
            p.row(a, r, if out { Act::Nothing } else { Act::Book(i) }, here);
            let m = &a.conf.books[i];
            let gone = a.gone.get(i).copied().unwrap_or(false);
            p.label(&stem(&m.path), Box4 { l: r.l + 10.0, r: r.r - 38.0, b: r.t + 28.0, t: r.t + 4.0 }, p.tone(if gone || out { 0.35 } else { 0.85 }), 13.0, Side::Left);
            let low = Box4 { l: r.l + 10.0, r: r.r - 38.0, t: r.t + 26.0, b: r.b - 5.0 };
            let part = format!("{}.{}%", m.part / 10, m.part % 10);
            let s = if out { t("목록에서 뺍니다. 파일은 그대로입니다", "Will be removed. The file stays").into() } else if gone { tf!("파일 없음   {part}", "Missing   {part}") } else if m.head.is_empty() { part } else { format!("{part}   {}", m.head) };
            p.label(&s, low, p.quiet(0.5), 11.5, Side::Left);
            if !here { p.icon(a, Box4::new(r.r - 34.0, r.t + 10.0, r.r - 6.0, r.t + 38.0), if out { "\u{E7A7}" } else { "\u{E8BB}" }, Act::Drop(i), false, false, if out { t("되돌리기", "Undo") } else { t("목록에서 빼기 — 읽던 곳도 잊습니다", "Remove from the list — also forgets your position") }) }
        });
    }
    fn fonts(&mut self, a: &mut App, w: f32, h: f32) {
        let b = self.panel(a, w - PANEL, h, t("글꼴 고르기", "Choose a font"));
        let now = a.fonts.iter().position(|f| *f == a.conf.face);
        if a.reveal { a.reveal = false; a.roll = now.unwrap_or(0) as f32 * 40.0 - (b.b - b.t) / 2.0 }
        self.list(a, b, a.fonts.len(), 40.0, |p, a, i, r| {
            p.row(a, r, Act::Font(i), Some(i) == now);
            p.say(&a.fonts[i], Box4 { l: r.l + 10.0, r: r.r - 8.0, ..r }, p.tone(0.88), &a.fonts[i], 15.0, false, Side::Left, false);
        });
    }
    fn look(&mut self, a: &mut App, w: f32, h: f32) {
        let b = self.panel(a, w - PANEL, h, t("화면 설정", "Display"));
        const ALL: f32 = 828.0;
        // 창이 낮으면 판 전체를 굴린다.
        a.roll = a.roll.clamp(0.0, (ALL - (b.b - b.t)).max(0.0));
        unsafe { self.rt.PushAxisAlignedClip(&b.d2d(), D2D1_ANTIALIAS_MODE_ALIASED) }
        let from = self.hits.len();
        let (l, r) = (b.l + 18.0, b.r - 18.0);
        let mut y = b.t - a.roll;
        let cell = (r - l - 16.0) / 3.0;
        for (i, (id, (name, bg, fg))) in themes().filter(|t| luma(t.1.1) < luma(t.1.2)).chain(themes().filter(|t| luma(t.1.1) >= luma(t.1.2))).enumerate() {
            let x = l + (i % 3) as f32 * (cell + 8.0);
            let y = y + (i / 3) as f32 * 50.0;
            let s = Box4::new(x, y, x + cell, y + 43.0);
            self.swatch(a, s, named(name), *bg, *fg, Act::Theme(id), a.conf.theme == id);
        }
        y += 252.0;
        let own = Box4::new(l, y, l + cell, y + 34.0);
        self.swatch(a, own, t("내 색", "My colors"), a.conf.own[0], a.conf.own[1], Act::Theme(OWN), a.conf.theme == OWN);
        self.button(a, Box4::new(own.r + 8.0, y, own.r + 8.0 + cell, y + 34.0), t("바탕색…", "Page…"), Act::Pick(0), false, t("내 색의 바탕을 고르기", "Choose your page color"));
        self.button(a, Box4::new(own.r + 16.0 + cell, y, r, y + 34.0), t("글자색…", "Text…"), Act::Pick(1), false, t("내 색의 글자를 고르기", "Choose your text color"));
        y += 46.0;
        self.skin_pick(a, l, y, r);
        y += 80.0;
        let c = a.conf.clone();
        let mid = l + 92.0;
        let row = |p: &mut Paint, y: f32, s: &str| p.label(s, Box4::new(l, y, mid, y + 32.0), p.quiet(0.62), 13.0, Side::Left);
        row(self, y, t("글꼴", "Font"));
        let f = Box4::new(mid, y, r, y + 32.0);
        self.round(f, 6.0, self.tone(if self.hot(a, f) { 0.20 } else { 0.10 }));
        self.say(&c.face, Box4 { l: f.l + 12.0, r: f.r - 28.0, ..f }, self.c.1, &c.face, 13.5, false, Side::Left, false);
        self.say("\u{E76C}", Box4 { l: f.r - 28.0, ..f }, self.tone(0.6), ICON, 10.0, false, Side::Mid, false);
        self.hit(f, Act::Panel(Panel::Fonts), t("글꼴 고르기", "Choose a font"));
        y += 40.0;
        row(self, y, t("크기", "Size"));
        self.stepper(a, Box4::new(mid, y, r - 70.0, y + 32.0), &c.size.to_string(), Act::Size(-1), Act::Size(1), t("글자 크기", "text size"));
        self.button(a, Box4::new(r - 60.0, y, r, y + 32.0), t("굵게", "Bold"), Act::Bold, c.bold, t("굵은 글자", "Bold text"));
        y += 40.0;
        row(self, y, t("줄 간격", "Line spacing"));
        self.stepper(a, Box4::new(mid, y, r, y + 32.0), &tf!("{} ({}.{}배)", "{} ({}.{}×)", match c.line { ..=14 => t("좁게", "Narrow"), 15..=17 => t("보통", "Normal"), 18..=20 => t("넓게", "Wide"), _ => t("아주 넓게", "Very wide") }, c.line / 10, c.line % 10), Act::Line(-1), Act::Line(1), t("줄 간격", "Line spacing"));
        y += 40.0;
        row(self, y, t("본문 폭", "Text width"));
        self.stepper(a, Box4::new(mid, y, r, y + 32.0), &if c.cols == 0 { t("창에 맞춤", "Fit window").into() } else { tf!("{}자", "{} em", c.cols) }, Act::Cols(-1), Act::Cols(1), t("본문 폭", "Text width"));
        y += 40.0;
        row(self, y, t("여백", "Margins"));
        self.stepper(a, Box4::new(mid, y, r, y + 32.0), named(MARGINS[c.margin].0), Act::Margin(-1), Act::Margin(1), t("여백", "Margins"));
        y += 40.0;
        let three = |p: &mut Paint, y: f32, s: [(&str, &str); 3], now: u32, act: fn(u32) -> Act| {
            let k = (r - mid - 12.0) / 3.0;
            for (i, (s, tip)) in s.iter().enumerate() { let x = mid + i as f32 * (k + 6.0); p.button(a, Box4::new(x, y, x + k, y + 32.0), s, act(i as u32), now == i as u32, tip) }
        };
        row(self, y, t("들여쓰기", "Indent"));
        three(self, y, [(t("그대로", "As is"), t("글에 있는 대로", "As in the file")), (t("한 글자", "1 char"), t("문단 첫머리를 한 글자 띄우기", "Indent paragraphs by one character")), (t("두 글자", "2 chars"), t("문단 첫머리를 두 글자 띄우기", "Indent paragraphs by two characters"))], c.indent, Act::Indent);
        y += 40.0;
        row(self, y, t("줄바꿈", "Line breaks"));
        let two = |p: &mut Paint, y: f32, s: [(&str, &str); 2], now: u32, act: fn(u32) -> Act| {
            let k = (r - mid - 6.0) / 2.0;
            for (i, (s, tip)) in s.iter().enumerate() { let x = mid + i as f32 * (k + 6.0); p.button(a, Box4::new(x, y, x + k, y + 32.0), s, act(i as u32), now == i as u32, tip) }
        };
        two(self, y, [(t("낱말대로", "By word"), t("낱말을 자르지 않고 줄을 바꾸기", "Never split a word")), (t("글자대로", "By letter"), t("줄 끝을 채우고 글자에서 줄을 바꾸기", "Fill each line, splitting words if needed"))], c.wrap, Act::Wrap);
        y += 40.0;
        row(self, y, t("휠", "Wheel"));
        two(self, y, [(t("부드럽게", "Smooth"), t("휠을 굴리면 글이 미끄러지며 옮겨 가기", "The text glides as you scroll")), (t("바로", "Instant"), t("휠을 굴리면 글이 바로 옮겨 가기", "The text jumps as you scroll"))], c.jerk, Act::Wheel);
        y += 40.0;
        row(self, y, t("글자 다듬기", "Smoothing"));
        three(self, y, [(t("자동", "Auto"), t("세워 둔 모니터에서는 부드럽게, 아니면 또렷하게", "Smooth on rotated monitors, sharp otherwise")), (t("부드럽게", "Smooth"), t("색 번짐 없이 회색으로 다듬기", "Gray smoothing without color fringes")), (t("또렷하게", "Sharp"), t("모니터의 색 점까지 써서 다듬기", "Uses the color dots of the monitor"))], c.smooth, Act::Smooth);
        y += 48.0;
        self.button(a, Box4::new(l, y, r, y + 32.0), if a.undo.is_some() { t("맞춰 둔 글꼴·크기·간격으로 되돌리기", "Bring back my font, size and spacing") } else { t("글꼴·크기·간격 처음으로", "Reset font, size and spacing") }, Act::Reset, a.undo.is_some(), if a.undo.is_some() { t("방금 누른 것을 되돌립니다", "Undoes the reset") } else { t("배색과 스킨은 그대로 둡니다", "Colors and skin stay as they are") });
        for x in &mut self.hits[from..] { x.at.t = x.at.t.max(b.t); x.at.b = x.at.b.min(b.b) }
        self.slider(b, ALL, a.roll);
        unsafe { self.rt.PopAxisAlignedClip() }
    }
    #[allow(clippy::too_many_arguments)]
    fn swatch(&mut self, a: &App, s: Box4, name: &str, bg: u32, fg: u32, act: Act, on: bool) {
        self.round(s, 7.0, bg);
        self.edge(s, 7.0, if on { 0xD9A441 } else if self.hot(a, s) { self.c.1 } else { self.tone(0.28) }, if on { 2.5 } else { 1.0 });
        self.label(name, s.pad(3.0), fg, 13.0, Side::Mid);
        self.hit(s, act, "");
    }
    /// 글 안에서 찾기. 본문을 덜 가리도록 맨 아래에 띠로 놓는다.
    fn find(&mut self, a: &App, w: f32, h: f32) {
        let b = Box4::new(0.0, h - FOOT - 46.0, w, h - FOOT);
        self.fill(b, self.tone(0.07)); self.fill(Box4 { b: b.t + 1.0, ..b }, self.tone(0.18));
        self.hit(b, Act::Nothing, "");
        let e = find_box(w, h);
        self.round(e, 6.0, self.tone(0.14));
        let s = if a.word.trim().is_empty() { String::new() } else if a.found.is_empty() { t("없음", "none").into() } else { format!("{}/{}", a.nth + 1, a.found.len()) };
        self.label(&s, Box4::new(e.r + 6.0, e.t, e.r + 72.0, e.b), self.quiet(0.7), 12.5, Side::Mid);
        let at = |i: f32| Box4::new(e.r + 74.0 + i * 34.0, e.t, e.r + 106.0 + i * 34.0, e.b);
        self.icon(a, at(0.0), "\u{E70E}", Act::Next(-1), false, false, t("앞의 것 (Shift+Enter)", "Previous (Shift+Enter)"));
        self.icon(a, at(1.0), "\u{E70D}", Act::Next(1), false, false, t("다음 것 (Enter)", "Next (Enter)"));
        self.icon(a, at(2.0), "\u{E7A7}", Act::Return, false, false, t("찾기 전에 읽던 곳으로", "Back to where I was reading"));
        self.icon(a, at(3.0), "\u{E8BB}", Act::Panel(Panel::None), false, false, t("닫기 (Esc)", "Close (Esc)"));
    }
    fn more(&mut self, a: &mut App, w: f32, h: f32) {
        let b = self.panel(a, w - PANEL, h, t("더 보기", "More"));
        let (l, r) = (b.l + 18.0, b.r - 18.0);
        self.button(a, Box4::new(l, b.t, r, b.t + 34.0), t("「연결 프로그램」에 심플리더 넣기", "Add Simple Reader to “Open with”"), Act::Link, false, t("탐색기에서 txt·epub 을 눌러 바로 열 수 있게", "Lets you open txt and epub from File Explorer"));
let news = a.conf.update.waiting(&KIT).map(|v| tf!("정보 — 새 버전 {v}", "About — new {v}"));
        self.button(a, Box4::new(l, b.t + 42.0, r - 98.0, b.t + 76.0), news.as_deref().unwrap_or(t("심플리더 정보", "About Simple Reader")), Act::About, news.is_some(), "");
        self.button(a, Box4::new(r - 90.0, b.t + 42.0, r, b.t + 76.0), lang::other().0, Act::Lang, false, "");
        let keys: &[(&str, &str)] = &[(t("다음 쪽", "Next page"), t("Space · → · PgDn · 글 누르기", "Space · → · PgDn · click")), (t("앞쪽", "Page back"), t("Shift+Space · ← · PgUp · 왼쪽 누르기", "Shift+Space · ← · PgUp · click left")), (t("한 줄씩", "By line"), "↑ · ↓"), (t("앞뒤 회차", "By chapter"), "Ctrl+← · Ctrl+→"), (t("찾기", "Find"), "Ctrl+F · Enter · Shift+Enter"), (t("처음·끝", "Start, end"), "Home · End"), (t("글자 크기", "Text size"), t("Ctrl+휠 · Ctrl +/−", "Ctrl+wheel · Ctrl +/−")), (t("글 정리", "Tidy up"), "R"), (t("회차 목차", "Chapters"), t("T · 번호를 치고 Enter", "T · type a number, Enter")), (t("화면 설정", "Display"), "V"), (t("전체 화면", "Full screen"), "F11"), (t("닫기", "Close"), "Esc")];
        let mut y = b.t + 96.0;
        for (n, k) in keys {
            if y + 24.0 > b.b { break }
            self.label(n, Box4::new(l, y, l + 80.0, y + 24.0), self.quiet(0.55), 12.5, Side::Left);
            self.label(k, Box4::new(l + 80.0, y, r + 6.0, y + 24.0), self.tone(0.85), 12.5, Side::Left);
            y += 27.0;
        }
    }
    /// 고를 수 있는 글꼴 이름들. 한국어 화면에서는 한글이 든 것만 보인다.
    pub fn faces(&self) -> Vec<String> {
        let mut v = vec![];
        unsafe {
            let mut c = None;
            if self.dw.GetSystemFontCollection(&mut c, false).is_err() { return v }
            let Some(c) = c else { return v };
            for i in 0..c.GetFontFamilyCount() {
                let one = || -> Result<Option<String>> {
                    let f = c.GetFontFamily(i)?;
                    let font = f.GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL)?;
                    if font.IsSymbolFont().as_bool() || !font.HasCharacter(if lang::english() { 'g' } else { '힣' } as u32)?.as_bool() { return Ok(None) }
                    let n = f.GetFamilyNames()?;
                    let (mut at, mut yes) = (0, BOOL(0));
                    let _ = n.FindLocaleName(tw!("ko-kr", "en-us"), &mut at, &mut yes);
                    let at = if yes.as_bool() { at } else { 0 };
                    let mut s = vec![0u16; n.GetStringLength(at)? as usize + 1];
                    n.GetString(at, &mut s)?;
                    s.pop();
                    Ok(Some(String::from_utf16_lossy(&s)))
                };
                if let Ok(Some(s)) = one() { v.push(s) }
            }
        }
        v.sort(); v.dedup();
        v
    }
}
pub fn stem(p: &str) -> String { std::path::Path::new(p).file_stem().map_or(p.into(), |s| s.to_string_lossy().into_owned()) }
/// 지금 시각. 다음 분에 다시 그리게 한다.
fn clock(w: HWND) -> String { unsafe { let n = windows::Win32::System::SystemInformation::GetLocalTime(); SetTimer(Some(w), T_CLOCK, 1000 * (61 - n.wSecond.min(60) as u32), None); let (h, m) = ((n.wHour + 11) % 12 + 1, n.wMinute); if n.wHour < 12 { tf!("오전 {h}:{m:02}", "{h}:{m:02} AM") } else { tf!("오후 {h}:{m:02}", "{h}:{m:02} PM") } } }
