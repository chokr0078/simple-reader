//! 흐트러진 글을 화면에서만 정리한다. 글자를 지어내거나 문장을 없애지 않고, 줄바꿈·빈 줄·빈칸과 웹에서 묻어 온 표시만 다룬다.

use crate::chapter::{buried, is_head};
use crate::text::{push, Kind, Para};

struct Line { text: String, map: Vec<(u32, usize)>, /// 앞에 빈칸이 있었는가
    lead: bool, /// 끝에 빈칸이 있었는가
    tail: bool, wide: usize, head: bool }

/// 반각을 1 로 센 폭
fn wide(s: &str) -> usize { s.chars().map(|c| if (c as u32) < 0x1100 || ('\u{2010}'..='\u{2027}').contains(&c) || ('\u{FF61}'..='\u{FFDC}').contains(&c) { 1 } else { 2 }).sum() }

/// 웹에서 묻어 온 꼬리표의 길이와, 그곳에서 줄이 바뀌는지. 「<상태창>」이나 「<A>」처럼 글에 쓴 것은 건드리지 않는다.
fn tag(s: &str) -> Option<(usize, bool)> {
    let end = s.bytes().take(300).position(|b| b == b'>')?;
    let t = s[1..end].trim_end_matches('/').trim();
    let (close, body) = match t.strip_prefix('/') { Some(r) => (true, r), None => (false, t) };
    let (name, more) = body.split_once(|c: char| c.is_whitespace()).unwrap_or((body, ""));
    let low = name.to_ascii_lowercase();
    let sure = close || more.contains('=');
    match low.as_str() {
        "br" | "hr" => Some((end + 1, true)),
        "p" | "div" => Some((end + 1, true)),
        "span" | "font" | "strong" | "em" | "center" | "img" | "nobr" => Some((end + 1, false)),
        "a" => sure.then_some((end + 1, false)),
        "b" | "i" | "u" => (sure || name != name.to_uppercase()).then_some((end + 1, false)),
        _ => None,
    }
}
fn entity(s: &str) -> Option<(usize, char)> {
    let end = s.bytes().take(10).position(|b| b == b';')?;
    let c = match &s[1..end] {
        "nbsp" => ' ', "lt" => '<', "gt" => '>', "amp" => '&', "quot" => '"', "apos" => '\'', "lsquo" => '‘', "rsquo" => '’', "ldquo" => '“', "rdquo" => '”', "hellip" => '…', "middot" => '·', "mdash" => '—', "ndash" => '–',
        n => { let n = n.strip_prefix('#')?; char::from_u32(match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.parse().ok()? }).filter(|c| !c.is_control())? }
    };
    Some((end + 1, c))
}
fn marks(raw: &str) -> usize {
    raw.match_indices('<').filter(|(i, _)| tag(&raw[*i..]).is_some()).count() + raw.match_indices('&').filter(|(i, _)| entity(&raw[*i..]).is_some()).count()
}

/// 빈칸과 꼬리표를 정리한 줄들. 빈 줄도 남긴다.
fn scrub(raw: &str) -> Vec<Line> {
    let mut v = vec![];
    let mut at = 0;
    for l in raw.split('\n') {
        let mut o = Line { text: String::new(), map: vec![], lead: l.starts_with([' ', '\t', '\u{3000}', '\u{A0}']), tail: false, wide: 0, head: false };
        let mut i = 0;
        let mut gap = false;
        let mut first = true;
        let end = |o: &mut Line, gap: bool, v: &mut Vec<Line>, here: usize| {
            if o.map.is_empty() { o.map.push((0, here)) }
            o.tail = gap; o.wide = wide(&o.text); o.head = is_head(&o.text);
            v.push(std::mem::replace(o, Line { text: String::new(), map: vec![], lead: false, tail: false, wide: 0, head: false }));
        };
        while i < l.len() {
            let c = l[i..].chars().next().unwrap();
            let (mut n, mut put) = (c.len_utf8(), Some(c));
            match c {
                '<' => if let Some((k, new)) = tag(&l[i..]) { n = k; put = None; if new { if !o.text.is_empty() { end(&mut o, gap, &mut v, at + i); } gap = false; first = false } },
                '&' => if let Some((k, c)) = entity(&l[i..]) { n = k; put = Some(c) },
                '\u{200B}'..='\u{200F}' | '\u{FEFF}' | '\u{AD}' | '\u{2060}' | '\u{3164}' | '\u{FFFC}' => put = None,
                _ => {}
            }
            if let Some(c) = put {
                if c.is_whitespace() || c.is_control() { gap = true } else {
                    if gap && !o.text.is_empty() { o.text.push(' ') }
                    gap = false;
                    let (p, r) = (o.text.len(), at + i);
                    if o.map.last().is_none_or(|m| r.wrapping_sub(m.1) != p - m.0 as usize) { o.map.push((if o.map.is_empty() { 0 } else { p as u32 }, r)) }
                    o.text.push(c);
                }
            }
            i += n;
        }
        if first || !o.text.is_empty() { end(&mut o, gap, &mut v, at); }
        at += l.len() + 1;
    }
    v
}

const OPEN: &[char] = &['"', '“', '‘', '「', '『', '\'', '〈', '《', '[', '【', '(', '<'];
const CLOSE: &[char] = &['"', '”', '’', '」', '』', '\''];
fn stops(s: &str) -> bool { s.chars().next_back().is_none_or(|c| ".!?…~―—♥♡*:;)]〉》】>".contains(c) || CLOSE.contains(&c) || c == '。' || c == '！' || c == '？') }
/// 말이 더 계속되어야 하는 끝. 토씨나 앞뒤를 묶는 말끝이다.
fn hangs(s: &str) -> bool {
    let Some(c) = s.chars().next_back() else { return false };
    c == ',' || "은는이가을를에의로와과도고며면서게던한할된될듯채려자".contains(c) || ["는데", "지만", "처럼", "보다", "까지", "부터", "에서", "하여", "해서", "하지", "않은", "있는", "없는", "그리고", "하지만", "그러나"].iter().any(|e| s.ends_with(e))
}
/// 앞 글에 붙어야 하는 토씨·말끝이 홀로 줄 머리에 왔는가
fn stray(s: &str) -> bool {
    let w = s.split(' ').next().unwrap_or("").trim_end_matches(['.', ',', '!', '?', '…']);
    ["은", "는", "이", "가", "을", "를", "에", "의", "도", "만", "로", "와", "과", "고", "며", "면", "서", "다", "요", "까", "지", "에서", "에게", "으로", "까지", "부터", "처럼", "보다", "이다", "였다", "이었다", "했다", "하고", "라고", "이라고", "라는", "이라는", "니다", "습니다", "는데", "지만"].contains(&w)
}
fn says(s: &str) -> bool { ["라고", "하고", "라는", "라며", "이라", "하며", "고 ", "라 ", "는 ", "란 ", "라니"].iter().any(|e| s.starts_with(e)) }

/// 일정한 폭에서 줄이 잘린 글의 폭. 아니면 없다.
fn cut_width(v: &[Line]) -> Option<usize> {
    let w: Vec<&Line> = v.iter().filter(|l| !l.text.is_empty() && !l.head).collect();
    if w.len() < 8 { return None }
    let mut s: Vec<usize> = w.iter().map(|l| l.wide).collect();
    s.sort_unstable();
    let max = s[(s.len() - 1) * 98 / 100];
    if !(24..=130).contains(&max) || s[s.len() - 1] > max + 6 { return None }
    let near: Vec<&&Line> = w.iter().filter(|l| l.wide + 12 >= max).collect();
    let cut = near.iter().filter(|l| !stops(&l.text)).count();
    (near.len() * 4 >= w.len() && cut * 2 >= near.len()).then_some(max)
}
struct How { width: Option<usize>, /// 낱말 가운데에서도 잘렸는가
    chars: bool, /// 잘린 곳의 빈칸이 남아 있는가
    spaced: bool, /// 들여쓰기로 문단을 나눴는가
    indent: bool }
fn how(v: &[Line]) -> How {
    let width = cut_width(v);
    let Some(w) = width else { return How { width, chars: false, spaced: false, indent: false } };
    let full: Vec<&Line> = v.iter().filter(|l| l.wide + 12 >= w && !stops(&l.text)).collect();
    let tight = full.iter().filter(|l| l.wide + 2 >= w).count();
    // 글자 단위로 자른 글은 거의 모든 줄이 폭을 꽉 채운다. 낱말에서 자른 글은 폭이 들쭉날쭉하다.
    let chars = tight * 100 >= full.len() * 85;
    let n = v.iter().filter(|l| !l.text.is_empty()).count();
    // 낱말 사이에서 잘려 다음 줄 머리에 남은 빈칸과, 문단을 들여 쓴 빈칸을 나누어 센다.
    let (mut lead, mut rest) = (0, 0);
    for (i, l) in v.iter().enumerate().filter(|(_, l)| l.lead && !l.text.is_empty()) {
        if i > 0 && !v[i - 1].text.is_empty() && v[i - 1].wide + 2 >= w && !stops(&v[i - 1].text) { rest += 1 } else if l.text.len() > 3 { lead += 1 }
    }
    let indent = lead * 100 >= n * 4 && lead * 100 <= n * 80 && lead > rest * 2;
    let marked = full.iter().filter(|l| l.tail).count() + if indent { 0 } else { rest };
    How { width, chars, spaced: marked * 100 >= full.len() * 8, indent }
}

struct Built { p: Para, wide: usize, tail: bool, blanks: usize }

fn join(o: &mut Built, l: &Line, space: bool) {
    if space { o.p.text.push(' ') }
    let at = o.p.text.len() as u32;
    // 빈칸 하나가 끼어도 앞 글의 위치가 어긋나지 않게 새로 붙은 곳부터 다시 적는다.
    o.p.map.extend(l.map.iter().map(|m| (m.0 + at, m.1)));
    o.p.text.push_str(&l.text);
    o.wide = l.wide; o.tail = l.tail;
}
/// 열린 따옴표가 아직 닫히지 않았는가
fn talking(s: &str) -> bool {
    let n = |c: char| s.matches(c).count();
    n('"') % 2 == 1 || n('“') > n('”') || n('「') > n('」') || n('『') > n('』')
}

/// 앞줄에 붙을 글인지 줄마다 정해 문단으로 모은다.
fn gather(lines: &[Line], out: &mut Vec<Built>) {
    let h = how(lines);
    let mut blanks = 0;
    let mut fresh = true;
    for l in lines {
        if l.text.is_empty() { blanks += 1; continue }
        let mut glue = None;
        if let (false, false, Some(a)) = (fresh, l.head, out.last()) {
            let (t, quote) = (&a.p.text, l.text.starts_with(OPEN));
            if a.p.kind == Kind::Body && blanks <= 1 && !(h.indent && l.lead) {
                let word = wide(l.text.split(' ').next().unwrap_or(""));
                let full = h.width.is_some_and(|w| if h.chars { a.wide + 2 >= w } else { a.wide + 1 + word > w || a.wide + 2 >= w });
                let end = stops(t);
                let open = talking(t);
                let yes = if blanks == 1 { !end && !quote && (full || a.wide >= 24 && hangs(t)) && hangs(t) }
                    else if full { if open { true } else if t.ends_with(CLOSE) { says(&l.text) } else if end { !quote && !t.ends_with(['*', ':', ']', '】', '>']) } else { !quote || !hangs(t) || h.chars } }
                    else { !end && !quote && a.wide >= 24 && hangs(t) };
                if yes {
                    glue = Some(if !full || !h.chars { !(stray(&l.text) && !hangs(t)) }
                        else if h.spaced { a.tail || l.lead }
                        else if stray(&l.text) { false } else { end || hangs(t) });
                }
            }
        }
        match glue {
            Some(space) => join(out.last_mut().unwrap(), l, space),
            None => out.push(Built { p: Para { text: l.text.clone(), kind: if l.head { Kind::Head } else { Kind::Body }, gap: 0, map: l.map.clone() }, wide: l.wide, tail: l.tail, blanks }),
        }
        blanks = 0; fresh = false;
    }
}

/// 여러 문장이 한 덩어리로 뭉친 문단을 문장과 대사에서 나눈다.
fn split(p: Para, out: &mut Vec<Para>) {
    let t = &p.text;
    let c: Vec<(usize, char)> = t.char_indices().collect();
    let mut cuts = vec![]; // 나눌 곳과, 대사 앞뒤라 꼭 나눌 곳인지
    let (mut quote, mut from) = (None::<char>, 0);
    let mut i = 0;
    while i < c.len() {
        let (at, ch) = c[i];
        let next = c.get(i + 1).map(|x| x.1);
        if let Some(q) = quote {
            if ch == q {
                quote = None;
                let rest = t[at + ch.len_utf8()..].trim_start();
                if !rest.is_empty() && !says(rest) && !stray(rest) && !rest.starts_with([',', '.']) { cuts.push((t.len() - rest.len(), true)) }
            } else if i - from > 500 { quote = None }
        } else if let Some(q) = match ch { '"' => Some('"'), '“' => Some('”'), '「' => Some('」'), '『' => Some('』'), _ => None } {
            quote = Some(q); from = i;
            if stops(t[..at].trim_end()) && at > 0 { cuts.push((at, true)) }
        } else if ".!?…。".contains(ch) && next.is_some_and(|n| !".!?…。)]’'\"”」』~".contains(n)) {
            let before = if i > 0 { c[i - 1].1 } else { ' ' };
            let gap = next == Some(' ');
            let sure = if ch == '.' { !before.is_ascii_digit() && !before.is_ascii_alphabetic() && (gap || next.is_some_and(|n| ('가'..='힣').contains(&n))) } else { gap && ch != '…' || gap && before == '.' };
            if sure { let rest = t[at + ch.len_utf8()..].trim_start(); cuts.push((t.len() - rest.len(), false)) }
        }
        i += 1;
    }
    let mut ends = vec![];
    let (mut last, mut n) = (0, 0);
    for (k, must) in cuts {
        if k <= last { continue }
        let title = buried(&t[k..]);
        n += 1;
        if must || n >= 3 || t[last..k].chars().count() >= 120 || title.is_some() { ends.push(k); last = k; n = 0; if let Some(len) = title { if k + len < t.len() { ends.push(k + len); last = k + len } } }
    }
    ends.push(t.len());
    let mut a = 0;
    for b in ends {
        let s = &t[a..b];
        let lead = s.len() - s.trim_start().len();
        if !s.trim().is_empty() {
            let base = a + lead;
            let mut map = vec![(0, p.raw(base))];
            map.extend(p.map.iter().filter(|m| (m.0 as usize) > base && (m.0 as usize) < b).map(|m| (m.0 - base as u32, m.1)));
            let s = s.trim();
            out.push(Para { text: s.into(), kind: if buried(s) == Some(s.len()) { Kind::Head } else { Kind::Body }, gap: 1, map });
        }
        a = b;
    }
}
fn lump(t: &str) -> bool { t.len() > 1500 && t.matches(['.', '!', '?']).count() >= 6 }

/// 정리한 문단들
pub fn clean(raw: &str) -> Vec<Para> {
    let lines = scrub(raw);
    let mut b: Vec<Built> = vec![];
    // 모두 같은 폭으로 잘린 글이 아니면, 일부만 잘린 글일 수 있어 나누어 본다.
    if cut_width(&lines).is_some() || lines.len() <= 160 { gather(&lines, &mut b) } else {
        let mut i = 0;
        while i < lines.len() {
            let mut j = (i + 120).min(lines.len());
            // 빈 줄이나 문장이 끝난 곳에서 나눈다.
            while j < lines.len() && j < i + 200 && !stops(&lines[j - 1].text) { j += 1 }
            if lines.len() - j < 40 { j = lines.len() }
            let k = b.len();
            gather(&lines[i..j], &mut b);
            if let (Some(x), true) = (b.get_mut(k), k > 0) { x.blanks += lines[..i].iter().rev().take_while(|l| l.text.is_empty()).count() }
            i = j;
        }
    }
    // 문단 사이에 가장 흔한 빈 줄 수를 보통으로 보고, 그보다 더 띄운 곳만 장면이 바뀌는 곳으로 남긴다.
    let mut n = [0usize; 4];
    for x in b.iter().skip(1) { n[x.blanks.min(3)] += 1 }
    let total: usize = n.iter().sum();
    let usual = (0..4).max_by_key(|&k| (n[k], 4 - k)).unwrap_or(0);
    // 빈 줄이 없는 곳과 하나인 곳이 비슷하게 섞인 글은 하나까지를 보통으로 본다.
    let usual = if usual == 0 && n[1] * 100 >= total * 30 { 1 } else { usual };
    let mut v = vec![];
    for (i, x) in b.into_iter().enumerate() {
        let gap = if i > 0 && x.blanks > usual { 2 } else { 1 };
        let k = v.len();
        if x.p.kind == Kind::Body && lump(&x.p.text) { split(x.p, &mut v) } else { push(&mut v, x.p); for p in &mut v[k..] { if p.kind != Kind::Cont { p.gap = 1 } } }
        if let Some(p) = v.get_mut(k) { p.gap = if i == 0 { 0 } else { gap } }
    }
    if v.is_empty() { v.push(Para { text: String::new(), kind: Kind::Blank, gap: 0, map: vec![(0, 0)] }) }
    v
}

/// 정리하면 좋아질 글로 보이는가. 단추에 표시만 하는 데 쓴다.
pub fn messy(raw: &str) -> bool {
    let mut end = raw.len().min(400_000);
    while !raw.is_char_boundary(end) { end -= 1 }
    let r = &raw[..end];
    marks(r) >= 5 || r.split('\n').any(lump) || cut_width(&scrub(r)).is_some()
}
