//! 스킨 — 읽는 화면을 문서나 전자책처럼 꾸민다. 그림 파일 없이 모두 그리고, 색은 고른 배색에서 섞는다.

use super::*;

/// 문서 스킨의 도구 줄 높이
const TOOLS: f32 = 38.0;

/// 스킨이 차지하는 둘레(왼쪽, 위, 오른쪽, 아래), 본문 옆 여백, 본문 위 여백
pub fn around(skin: u32, full: bool, m: f32) -> (f32, f32, f32, f32, f32, f32) {
    match skin {
        3 => (10.0, TOOLS + 10.0, 14.0, 0.0, m * 0.6, m * 0.6 + 6.0),
        _ => { let x = if full { 0.0 } else { 16.0 }; (x, 30.0, x, 38.0, m * 0.5, m * 0.2 + 6.0) }
    }
}

impl Paint {
    /// 본문을 놓기 전에 그리는 바탕
    pub(super) fn skin_back(&mut self, a: &mut App, t: Box4, w: f32, h: f32) {
        let (y0, y1) = if a.full { (0.0, h) } else { (BAR, h - FOOT) };
        match a.conf.skin {
            3 => {
                self.fill(Box4::new(0.0, y0, w, y1), self.tone(0.10));
                let sheet = Box4::new((t.l - 64.0).max(8.0), y0 + TOOLS + 10.0, (t.r + 64.0).min(w - 18.0), y1 + 2.0);
                unsafe { self.rt.PushAxisAlignedClip(&Box4::new(0.0, y0, w, y1).d2d(), D2D1_ANTIALIAS_MODE_ALIASED) }
                if luma(self.c.0) > luma(self.c.1) { self.fill(Box4::new(sheet.l + 2.0, sheet.t + 2.0, sheet.r + 2.0, sheet.b), self.tone(0.18)) }
                self.fill(sheet, self.c.0); self.edge(sheet, 0.0, self.tone(0.20), 0.5);
                unsafe { self.rt.PopAxisAlignedClip() }
                // 도구 줄의 단추는 화면 설정의 것과 똑같이 움직인다.
                let bar = Box4::new(0.0, y0, w, y0 + TOOLS);
                self.fill(bar, self.tone(0.03)); self.fill(Box4 { t: bar.b - 0.5, ..bar }, self.tone(0.2));
                self.hit(bar, Act::Nothing, "");
                let (t, b, c) = (y0 + 6.0, y0 + TOOLS - 6.0, a.conf.clone());
                self.button(a, Box4::new(10.0, t, 134.0, b), &c.face, Act::Panel(Panel::Fonts), false, lang::t("글꼴 고르기", "Choose a font"));
                self.stepper(a, Box4::new(142.0, t, 242.0, b), &c.size.to_string(), Act::Size(-1), Act::Size(1), lang::t("글자 크기", "text size"));
                self.stepper(a, Box4::new(250.0, t, 354.0, b), &format!("{}.{}", c.line / 10, c.line % 10), Act::Line(-1), Act::Line(1), lang::t("줄 간격", "line spacing"));
                let k = Box4::new(362.0, t, 392.0, b);
                self.button(a, k, "", Act::Bold, c.bold, lang::t("굵은 글자", "Bold text")); self.say(lang::t("가", "B"), k, self.tone(0.85), lang::t("맑은 고딕", "Segoe UI"), 13.0, true, Side::Mid, false);
                if w > 488.0 { let n = if c.indent == 0 { 1 } else { 0 }; self.button(a, Box4::new(400.0, t, 474.0, b), lang::t("들여쓰기", "Indent"), Act::Indent(n), c.indent > 0, lang::t("문단 첫머리 들여쓰기", "Indent paragraphs")) }
            }
            4 => {
                let s = self.screen(a, w, h);
                if !a.full {
                    self.fill(Box4::new(0.0, 0.0, w, h), a.conf.frame().0);
                    self.round(s, 6.0, self.c.0); self.edge(s.pad(-1.0), 7.0, mix(a.conf.frame().0, a.conf.frame().1, 0.22), 1.0);
                }
                let dim = self.quiet(0.62);
                let (l, r) = (t.l.max(s.l + 14.0), t.r.min(s.r - 14.0));
                let clock = clock(a.w);
                self.label(&a.name(), Box4::new(l, s.t + 4.0, r - 90.0, s.t + 28.0), dim, 11.5, Side::Left);
                self.label(&clock, Box4::new(r - 86.0, s.t + 4.0, r, s.t + 28.0), dim, 11.5, Side::Right);
            }
            _ => {}
        }
    }
    /// 전자책 기기의 화면
    fn screen(&self, a: &App, w: f32, h: f32) -> Box4 { if a.full { Box4::new(0.0, 0.0, w, h) } else { Box4::new(16.0, BAR, w - 16.0, h - FOOT) } }

    /// 본문을 놓은 뒤에 그리는 것
    pub(super) fn skin_text(&mut self, a: &App, t: Box4, w: f32, h: f32) {
        match a.conf.skin {
            4 => {
                let s = self.screen(a, w, h);
                let (l, r, y) = (t.l.max(s.l + 14.0), t.r.min(s.r - 14.0), s.b - 12.0);
                let dim = self.quiet(0.62);
                let left = match a.now() {
                    Some(i) => {
                        let (from, to) = (a.toc[i].at, a.toc.get(i + 1).map_or(a.total, |c| c.at));
                        tf!("{}   이 회차 {}%", "{}   this chapter {}%", a.toc[i].title, (a.seen.clamp(from, to) - from) * 100 / (to - from).max(1))
                    }
                    None => String::new(),
                };
                self.label(&left, Box4::new(l, y - 24.0, r - 70.0, y - 4.0), dim, 11.5, Side::Left);
                self.label(&a.percent(), Box4::new(r - 66.0, y - 24.0, r, y - 4.0), dim, 11.5, Side::Right);
                self.round(Box4::new(l, y, r, y + 3.0), 1.5, self.tone(0.2));
                let x = l + (r - l) * a.part() as f32 / 1000.0;
                self.round(Box4::new(l, y, x.max(l + 3.0), y + 3.0), 1.5, self.tone(0.7));
            }
            _ => {}
        }
    }
    /// 맨 아래 띠. 스킨이 따로 그렸으면 참
    pub(super) fn skin_foot(&mut self, a: &App, w: f32, h: f32) -> bool {
        let b = Box4::new(0.0, h - FOOT, w, h);
        match a.conf.skin {
            3 => { self.fill(b, self.tone(0.045)); self.fill(Box4 { b: b.t + 0.5, ..b }, self.tone(0.2)); return false }
            4 => { let c = (w / 2.0, (b.t + b.b) / 2.0); self.round(Box4::new(c.0 - 22.0, c.1 - 2.0, c.0 + 22.0, c.1 + 2.0), 2.0, self.tone(0.25)) }
            _ => return false,
        }
        true
    }
    /// 화면 설정의 스킨 견본
    pub(super) fn skin_pick(&mut self, a: &App, l: f32, y: f32, r: f32) {
        let kinds: [(u32, &str, &str); 3] = [(0, t("기본", "Plain"), t("스킨 없이 보기", "No skin")), (3, t("문서", "Document"), t("문서 편집기처럼 보기", "Looks like a word processor")), (4, t("전자책", "E-reader"), t("전자책 단말기처럼 보기", "Looks like an e-reader"))];
        // 위의 배색 견본과 같은 세 칸이고, 그림은 그 가운데에 놓는다.
        let k = (r - l - 16.0) / 3.0;
        for (n, (i, name, tip)) in kinds.into_iter().enumerate() {
            let x = l + n as f32 * (k + 8.0);
            let (all, b, on) = (Box4::new(x, y, x + k, y + 64.0), Box4::new(x, y, x + k, y + 46.0), a.conf.skin == i);
            // 어두운 배색을 쓰고 있으면 스킨도 그 색으로 보인다.
            let (bg, fg) = match i { _ if i == 0 || a.conf.dark() => self.c, 4 => (0xDEDED8, 0x2F2F2E), _ => (0xFFFFFF, 0x303030) };
            let t = |v: f32| mix(bg, fg, v);
            self.round(b, 6.0, if i == 4 { FRAME.0 } else { bg });
            let text = |me: &Paint, l: f32, t0: f32, r: f32, n: usize, step: f32| for j in 0..n { me.fill(Box4::new(l, t0 + j as f32 * step, r - [0.0, 8.0, 3.0, 13.0][j % 4], t0 + j as f32 * step + 1.5), t(0.55)) };
            match i {
                3 => { self.fill(Box4::new(b.l + 3.0, b.t + 11.0, b.r - 3.0, b.b - 3.0), t(0.14)); for j in 0..4 { self.fill(Box4::new(b.l + 6.0 + j as f32 * 9.0, b.t + 5.0, b.l + 12.0 + j as f32 * 9.0, b.t + 8.0), t(0.35)) } self.fill(Box4::new(b.l + 22.0, b.t + 14.0, b.r - 22.0, b.b - 3.0), bg); text(self, b.l + 28.0, b.t + 18.0, b.r - 26.0, 4, 6.0) }
                4 => { let s = Box4::new((b.l + b.r) / 2.0 - 17.0, b.t + 4.0, (b.l + b.r) / 2.0 + 17.0, b.b - 8.0); self.round(s, 1.5, bg); text(self, s.l + 4.0, s.t + 5.0, s.r - 3.0, 5, 5.5); self.round(Box4::new((b.l + b.r) / 2.0 - 5.0, b.b - 5.0, (b.l + b.r) / 2.0 + 5.0, b.b - 3.5), 0.7, mix(FRAME.0, FRAME.1, 0.5)) }
                _ => text(self, b.l + 18.0, b.t + 10.0, b.r - 14.0, 5, 6.5),
            }
            self.edge(b, 6.0, if on { 0xD9A441 } else if self.hot(a, all) { self.c.1 } else { self.tone(0.28) }, if on { 2.5 } else { 1.0 });
            self.label(name, Box4 { t: b.b, ..all }, self.tone(if on { 0.95 } else { 0.7 }), 11.5, Side::Mid);
            self.hit(all, Act::Skin(i), tip);
        }
    }
}
