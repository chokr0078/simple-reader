"""창 시험 — 보이지 않는 데스크톱에서 돌린다. 쓰고 계신 설정과 창은 건드리지 않는다.
    python -X utf8 tests/window_check.py <쪽|모양|스킨|정리|기억|창|사진|독자> <결과 폴더>
부분끼리 상관없어 동시에 돌려도 된다. 글은 모두 지어낸 것이다."""
import ctypes as C, os, pathlib, random, re, struct, subprocess, sys, time
from ctypes import wintypes as W
from PIL import Image
u, g = C.WinDLL('user32'), C.WinDLL('gdi32'); V, I, S = C.c_void_p, C.c_int, C.c_ssize_t
for f, r, a in ((u.FindWindowW, V, [W.LPCWSTR, W.LPCWSTR]), (u.SendMessageW, S, [V, C.c_uint, C.c_size_t, V]), (u.PostMessageW, I, [V, C.c_uint, C.c_size_t, S]), (u.GetWindowRect, I, [V, V]), (u.GetClientRect, I, [V, V]), (u.PrintWindow, I, [V, V, C.c_uint]), (u.GetDC, V, [V]), (u.IsWindow, I, [V]), (u.GetDlgItem, V, [V, I]),
                (u.SetWindowPos, I, [V, V, I, I, I, I, C.c_uint]), (u.GetDpiForWindow, C.c_uint, [V]), (u.GetWindowTextW, I, [V, W.LPWSTR, I]), (g.CreateCompatibleDC, V, [V]), (g.CreateCompatibleBitmap, V, [V, I, I]), (g.SelectObject, V, [V, V]), (g.GetDIBits, I, [V, V, C.c_uint, C.c_uint, V, V, C.c_uint])): f.restype, f.argtypes = r, a
u.SetProcessDpiAwarenessContext(V(-4))
R = pathlib.Path(__file__).parent.parent; exe = R / 'target/release/SimpleReader.exe'
part = sys.argv[1]; out = pathlib.Path(sys.argv[2]).resolve() / f'{part}-{int(time.time())}'; out.mkdir(parents=True)
bad = 0
def ok(n, c, more=''): global bad; bad += not c; print('통과' if c else '실패', n, '' if c else more, flush=True)
A = ['비가 내리는 저녁이었다. 등대지기 노인은 낡은 우산을 접고 언덕 위의 작은 집으로 천천히 걸음을 옮겼다. 바다에서는 아직 바람이 불고 있었다.', '"오늘은 배가 한 척도 들어오지 않았군요."',
     '문 앞에서 기다리던 소년이 말했다. 노인은 고개를 끄덕이고 젖은 외투를 벽에 걸었다. 난로 위의 주전자가 조용히 끓고 있었고, 창밖의 불빛은 안개 속에서 희미하게 흔들렸다.', '"내일은 들어올 거다. 바람이 바뀌고 있으니까, 새벽이면 모두 항구로 돌아올 게다."',
     '소년은 대답하지 않았다.', '다만 창가에 앉아 먼바다를 오래 바라보았다. 어딘가에서 종소리가 들리는 것 같았지만, 그것은 파도에 부딪힌 쇠줄이 우는 소리였다.', '밤이 깊어지자 등대의 불이 한 번 꺼졌다가 다시 켜졌다. 노인은 계단을 올라가 기름을 채우고 유리를 닦았으며, 소년은 그 곁에서 말없이 등불을 들어 주었다.', '"할아버지, 저 불빛이 보이세요?"', '노인은 눈을 가늘게 떴다. 수평선 끝에서 작은 불빛 하나가 깜박이고 있었다.']
def novel(n, k=4): return '\n\n'.join(f'제{i}화 등대의 밤\n\n' + '\n\n'.join(A * k) for i in range(1, n + 1)) + '\n'
wd = lambda s: sum(1 if ord(c) < 0x1100 else 2 for c in s)
def cut(p, m):
    v, l = [], ''
    for x in p.split(' '):
        if l and wd(l) + 1 + wd(x) > m: v.append(l); l = ''
        l += (' ' if l else '') + x
    return '\n'.join(v + [l])
def until(f, sec=6):
    t = time.time()
    while time.time() - t < sec:
        if r := f(): return r
        time.sleep(0.02)
    return f()
class App:
    def __init__(s, d, *arg, size=(900, 1000)):
        s.d = d; d.mkdir(exist_ok=True); s.p = subprocess.Popen([exe, *map(str, arg)], env=dict(os.environ, SIMPLE_READER_DIR=str(d)))
        s.w = until(lambda: u.FindWindowW(f'SimpleReader-{d}'[:250], None)); assert s.w, '창이 뜨지 않음'
        if size: u.SetWindowPos(s.w, None, 0, 0, *size, 6)
        s.st()
    def st(s):
        f = s.d / 'state.txt'; f.unlink(missing_ok=True); s.shot(); u.SendMessageW(s.w, 0x8001, 0, None); t = f.read_text('utf8'); s.t = t
        s.v = dict(l.split('=', 1) for l in t.splitlines() if '=' in l and not l.startswith(('hit=', 'line=')))
        s.hits = [(m[1], tuple(map(int, m[2].split(','))), m[3]) for m in re.finditer(r'^hit=(.*?)\|(.*?)\|(.*)$', t, re.M)]
        s.lines = [tuple(map(int, m.groups())) for m in re.finditer(r'^line=(\d+):(\d+)\+(\d+)$', t, re.M)]; s.pos = int(s.v['pos']); return s
    def key(s, k): u.SendMessageW(s.w, 0x100, k, None); return s.st()
    def at(s, x, y): u.SendMessageW(s.w, 0x201, 1, V(y << 16 | x)); u.SendMessageW(s.w, 0x202, 0, V(y << 16 | x)); return s.st()
    def click(s, name):
        h = next((h for h in s.hits if h[0] == name), None); assert h, f'없음: {name} {[h[0] for h in s.hits]}'
        # 판이 창보다 길면 굴려서 보이게 한 뒤 누른다.
        for d in [-240] * 6 + [240] * 6:
            if h[1][3] - h[1][1] > 20: break
            x = next(h for h in s.hits if h[0] == 'Nothing')[1]; s.wheel(d, x[0] + 6, (x[1] + x[3]) // 2); h = next(h for h in s.hits if h[0] == name)
        l, t, r, b = h[1]; return s.at((l + r) // 2, (t + b) // 2)
    def move(s, x, y): u.SendMessageW(s.w, 0x200, 0, V(y << 16 | x))
    def wheel(s, d, x=300, y=300):
        r = W.RECT(); u.GetWindowRect(s.w, C.byref(r)); c = W.RECT(); u.GetClientRect(s.w, C.byref(c)); e = (r.right - r.left - c.right) // 2
        u.SendMessageW(s.w, 0x20A, (d & 0xFFFF) << 16, V((r.bottom - e - c.bottom + y & 0xFFFF) << 16 | (r.left + e + x & 0xFFFF))); return s.st()
    def shot(s, name=None):
        r = W.RECT(); u.GetClientRect(s.w, C.byref(r)); a, b = r.right, r.bottom; dc = u.GetDC(s.w); d = g.CreateCompatibleDC(dc); m = g.CreateCompatibleBitmap(dc, a, b); o = g.SelectObject(d, m)
        t = time.perf_counter(); u.PrintWindow(s.w, d, 1); s.ms = (time.perf_counter() - t) * 1000
        if name:
            class H(C.Structure): _fields_ = [('s', W.DWORD), ('w', W.LONG), ('h', W.LONG), ('p', W.WORD), ('b', W.WORD), ('c', W.DWORD), ('i', W.DWORD), ('x', W.LONG), ('y', W.LONG), ('u', W.DWORD), ('k', W.DWORD)]
            h = H(40, a, -b, 1, 32); z = C.create_string_buffer(a * b * 4); g.GetDIBits(d, m, 0, b, z, C.byref(h), 0); s.im = Image.frombuffer('RGBA', (a, b), z.raw, 'raw', 'BGRA').convert('RGB'); s.im.save(out / f'{name}.png'); ok(f'  사진 {name}', len(s.im.getcolors(1 << 24)) > 20)
        g.SelectObject(d, o); g.DeleteObject(V(m)); g.DeleteDC(V(d)); u.ReleaseDC(V(s.w), V(dc))
    def close(s): u.PostMessageW(s.w, 0x10, 0, 0); s.p.wait(10); return (s.d / '설정.txt').read_text('utf8')
def write(n, t, enc='utf8'): f = out / n; f.write_bytes(t.replace('\n', '\r\n').encode(enc)); return f

if part == '쪽':
    f = write('등대.txt', novel(12)); a = App(out / 'd', f)
    # 끝까지 넘기며 빠지거나 겹친 줄이 없는지 본다.
    seen, starts = [], [a.pos]; blank = lambda i: rows[i] == ''; rows = f.read_text('utf8').split('\n')
    for _ in range(400):
        seen += [(p, l + k) for p, l, c in a.lines for k in range(c)]
        if a.v['next'] == 'None': break
        a.key(0x22); starts.append(a.pos)
    ok('다음 쪽으로 끝까지 감', a.v['next'] == 'None' and a.v['part'] == '1000', a.v)
    ok('겹친 줄 없음', len(seen) == len(set(seen)))
    ok('빠진 문단 없음', {i for i, r in enumerate(rows) if r} <= {p for p, _ in seen})
    ok('줄 차례가 바름', seen == sorted(seen))
    ok('끝에서 더 가지 않음', a.key(0x22).pos == starts[-1])
    # 뒤에서 거슬러 나눈 쪽은 앞에서 나눈 쪽과 첫 줄이 다를 수 있다. 쪽 수는 비슷하고 빠진 줄은 없어야 한다.
    back, k = set(), 0
    while k < len(starts) + 12:
        back |= {(p, l + k_) for p, l, c in a.lines for k_ in range(c)}
        if a.pos == 0: break
        a.key(0x21); k += 1
    ok('앞쪽으로 처음까지 돌아옴', a.pos == 0, (a.pos, k, len(starts))); ok('거슬러 가도 빠진 줄 없음', set(seen) <= back, sorted(set(seen) - back)[:3])
    a.key(0x23); e = a.pos; ok('End 는 끝을 보임', a.v['next'] == 'None'); a.key(0x24); ok('Home 은 처음', a.pos == 0)
    a.key(0x28).key(0x28); p = a.pos; ok('↓ 두 번이면 두 줄', p > 0); a.key(0x26).key(0x26); ok('↑ 두 번이면 제자리', a.pos == 0)
    a.wheel(-120); ok('휠을 내리면 내려감', a.pos > 0); a.wheel(120); ok('휠을 올리면 제자리', a.pos == 0)
    r = W.RECT(); u.GetClientRect(a.w, C.byref(r)); a.at(r.right * 7 // 10, r.bottom // 2); ok('글 오른쪽을 누르면 다음 쪽', a.pos == starts[1], a.pos); a.at(r.right // 10, r.bottom // 2); ok('왼쪽을 누르면 앞쪽', a.pos == 0)
    tr = next(h for h in a.hits if h[0] == 'Track')[1]; x = (tr[0] + tr[2]) // 2; a.at(x, (tr[1] + tr[3]) // 2); ok('막대 가운데면 절반쯤', 400 < int(a.v['part']) < 600, a.v['part']); a.at(x, tr[3] - 2); ok('막대 끝이면 끝', a.v['next'] == 'None')
    a.click('Panel(Toc)'); ok('목차 열두 개', a.v['toc'] == '12' and a.v['panel'] == 'Toc'); a.click('Go(8)'); t = f.read_bytes().decode('utf8').replace('\r\n', '\n').encode(); ok('9화로 감', t[a.pos:].decode('utf8', 'ignore').startswith('제9화'), t[a.pos:a.pos + 30].decode('utf8', 'ignore'))
    a.key(0x1B); ok('Esc 로 판 닫힘', a.v['panel'] == 'None'); a.shot('9화')
    # 창 크기를 바꿔도 읽던 줄이 화면에 있다.
    p = a.pos
    for z in ((700, 700), (1500, 900), (420, 330), (900, 1000)): u.SetWindowPos(a.w, None, 0, 0, *z, 6); a.st()
    ok('크기를 바꿔도 같은 곳', a.pos == p, (a.pos, p))
    a.key(0x7A); ok('전체 화면', a.v['full'] == 'true'); q = a.pos; a.shot('전체'); print(f'전체 화면 {a.im.size} 그리기 {a.ms:.0f}ms'); a.key(0x7A); ok('돌아와도 같은 곳', a.v['full'] == 'false' and a.pos == p == q)
    a.close()
if part == '모양':
    f = write('등대.txt', novel(6), 'cp949'); a = App(out / 'd', f, size=(1000, 1100))
    a.key(0x22).key(0x22); p = a.pos
    a.key(0x56); ok('화면 설정 열림', a.v['panel'] == 'Look')
    for i in [*range(9), *range(10, 16)]: a.click(f'Theme({i})'); a.shot(f'배색{i}')
    a.click('Theme(0)'); base = len(a.lines)
    n = lambda: sum(c for *_, c in a.lines)
    k = n(); a.click('Size(1)').click('Size(1)').click('Size(1)').click('Size(1)'); ok('글자를 키우면 줄이 줄어듦', n() < k); ok('읽던 곳은 그대로', a.pos == p, (a.pos, p))
    for _ in range(4): a.click('Size(-1)')
    k = n(); [a.click('Line(1)') for _ in range(6)]; ok('줄 간격을 넓히면 줄이 줄어듦', n() < k); [a.click('Line(-1)') for _ in range(6)]
    a.click('Bold'); a.shot('굵게'); a.click('Bold'); a.click('Indent(2)'); a.shot('들여쓰기'); ok('들여써도 같은 곳', a.pos == p); a.click('Indent(0)')
    for x in ('Cols(-1)', 'Cols(1)', 'Margin(1)', 'Margin(-1)', 'Smooth(1)'): a.click(x)
    a.shot('부드럽게'); a.click('Smooth(2)'); a.shot('또렷하게'); a.click('Smooth(0)')
    a.click('Panel(Fonts)'); ok('글꼴 목록', a.v['panel'] == 'Fonts' and sum(h[0].startswith('Font(') for h in a.hits) > 5); a.shot('글꼴'); a.wheel(-600, 600, 500); a.click(next(h[0] for h in a.hits if h[0].startswith('Font(') and h[1][3] - h[1][1] > 20)); a.shot('글꼴 바꿈'); ok('글꼴을 바꿔도 같은 곳', a.pos == p); a.key(0x1B); ok('Esc 면 화면 설정으로', a.v['panel'] == 'Look')
    a.click('Reset'); a.key(0x1B)
    h = next(h for h in a.hits if h[0] == 'Clean'); a.move((h[1][0] + h[1][2]) // 2, (h[1][1] + h[1][3]) // 2); time.sleep(0.1); u.SendMessageW(a.w, 0x113, 2, None); a.shot('이름표'); ok('올려 두면 이름이 나옴', a.st().v['tip'] == 'true')
    a.click('Panel(More)'); a.shot('더 보기'); u.SetWindowPos(a.w, None, 0, 0, 700, 520, 6); a.st(); a.key(0x1B).key(0x56); a.shot('낮은 창'); a.wheel(-1200, 500, 300); ok('낮은 창에서 판이 굴러감', float(a.v['roll']) > 0); a.shot('낮은 창 아래'); a.click('Reset')
    t = a.close(); ok('설정을 적음', 'theme=0' in t and 'size=12' in t, t)
if part == '스킨':
    text = novel(9).split('\n'); f = write('등대.txt', '\n'.join(text), 'cp949'); a = App(out / 'd', f, size=None); a.key(0x56); a.click('Theme(7)').key(0x1B)
    for _ in range(4): a.key(0x22)
    p = a.pos
    for i, n in ((0, '기본'), (3, '문서'), (4, '전자책')):
        a.key(0x56).click(f'Skin({i})'); ok(f'{n}: 읽던 곳 그대로', a.pos == p and a.v['skin'] == str(i), (a.pos, p)); a.shot(f'{n} 고르기'); a.key(0x1B); a.shot(n)
        ok(f'{n}: 배색', a.v['theme'] == {0: '7', 3: '12', 4: '5'}[i], a.v['theme'])
        # 앞으로 다섯 쪽, 뒤로 다섯 쪽. 빠지거나 겹친 줄이 없어야 한다.
        seen = []
        for _ in range(5): seen += [(q, l + k) for q, l, c in a.lines for k in range(c)]; a.key(0x22)
        rows = sorted(set(q for q, _ in seen)); ok(f'{n}: 겹치거나 빠진 줄 없음', len(seen) == len(set(seen)) and all(text[q] == '' for q in range(rows[0], rows[-1]) if q not in rows))
        a.click('Panel(Toc)').click('Go(3)').key(0x1B); a.shot(f'{n} 회차 첫머리')
        if i == 3: q = a.pos; a.click('Size(1)').click('Line(1)').click('Bold').click('Indent(1)'); a.shot('문서 도구'); t = a.pos; a.click('Size(-1)').click('Line(-1)').click('Bold').click('Indent(0)'); ok('문서 도구 단추가 움직임', t == q == a.pos); a.click('Panel(Fonts)'); ok('문서에서 글꼴 고르기', a.v['panel'] == 'Fonts'); a.key(0x1B).key(0x1B)
        a.key(0x7A); a.shot(f'{n} 전체'); a.key(0x7A)
        u.SetWindowPos(a.w, None, 0, 0, 860, 700, 6); a.st(); a.shot(f'{n} 작은 창'); u.SetWindowPos(a.w, None, 0, 0, 1466, 1823, 6); a.st()
        a.key(0x56).click('Theme(2)').key(0x1B); a.shot(f'{n} 밤하늘'); a.key(0x56)
        if i: a.click('Skin(0)')
        a.click('Theme(7)')
        a.key(0x1B); a.key(0x24); [a.key(0x22) for _ in range(4)]; ok(f'{n}: 되돌아옴', a.pos == p and a.v['skin'] == '0', (a.pos, p))
    a.key(0x56).click('Skin(4)'); t = a.close(); ok('스킨을 적음', 'skin=4' in t and 'was=7' in t, t); a = App(out / 'd', f, size=None); ok('다시 켜도 그 스킨', a.v['skin'] == '4'); a.close()
    a = App(out / 'e', size=None); a.key(0x56)
    for i in (3, 4): a.click(f'Skin({i})'); a.key(0x1B); a.shot(f'빈 화면 {i}'); a.key(0x56)
    a.close()
if part == '정리':
    raw = '\n\n'.join(f'제{i}화 항구\n\n' + '\n\n'.join(cut(p, 56) for p in A * 3) for i in range(1, 8)) + '\n'
    f = write('흐트러진 글.txt', raw, 'cp949'); was = f.read_bytes(); a = App(out / 'd', f); a.shot('정리 전')
    ok('흐트러진 글로 알아봄', a.v['messy'] == 'true' and a.v['clean'] == 'false'); k = int(a.v['paras'])
    a.click('Panel(Toc)').click('Go(3)').key(0x1B); p = a.pos; a.key(0x52); ok('정리하면 문단이 줄어듦', a.v['clean'] == 'true' and int(a.v['paras']) < k / 3, a.v); ok('정리해도 같은 곳', a.pos == p, (a.pos, p)); ok('목차도 그대로', a.v['toc'] == '7'); time.sleep(0.1); u.SendMessageW(a.w, 0x113, 3, None); a.shot('정리 뒤')
    ok('저장 단추가 나옴', any(h[0] == 'Save' for h in a.hits)); a.key(0x52); ok('끄면 원래대로', int(a.v['paras']) == k and a.pos == p); a.key(0x52)
    t = a.close(); ok('원본은 그대로', f.read_bytes() == was); ok('정리를 켠 것을 적음', '\t1\t제4화 항구' in t, t)
    a = App(out / 'd', f); ok('다시 열어도 정리된 채 같은 곳', a.v['clean'] == 'true' and a.pos == p); a.close()
    f = write('멀쩡한 글.txt', novel(3)); a = App(out / 'd', f); ok('멀쩡한 글에는 표시 없음', a.v['messy'] == 'false' and a.v['clean'] == 'false'); a.close()
if part == '기억':
    fs = [write(f'책 {i}.txt', novel(3 + i)) for i in range(4)]; a = App(out / 'd', size=None); a.shot('첫 화면'); ok('책 없이도 뜸', a.v['paras'] == '0'); u.GetDpiForWindow.argtypes = [V]; k = u.GetDpiForWindow(a.w) / 96; ok('처음 창의 폭은 720 과 같음', abs(a.im.size[0] / k - 720) < 2, (a.im.size, k)); print('처음 창', a.im.size, k); a.key(0x22).key(0x54).key(0x52).key(0x23); ok('빈 화면에서 글쇠를 눌러도 됨', u.IsWindow(a.w)); a.close()
    a = App(out / 'd', fs[0]); [a.key(0x22) for _ in range(5)]; p = a.pos; q = subprocess.Popen([exe, str(fs[1])], env=dict(os.environ, SIMPLE_READER_DIR=str(out / 'd'))); q.wait(10); a.st(); ok('하나 더 켜면 그 창에서 열림', a.pos == 0 and '책 1' in (b := C.create_unicode_buffer(200), u.GetWindowTextW(a.w, b, 200))[0].value); a.key(0x22)
    a.click('Panel(Recent)'); a.shot('읽던 책'); ok('읽던 책 둘', sum(h[0].startswith('Book(') for h in a.hits) == 2); a.click('Book(1)'); ok('앞 책은 읽던 곳에서', a.pos == p, (a.pos, p)); a.close()
    a = App(out / 'd'); ok('파일 없이 켜면 마지막 책', a.pos == p); a.close()
    new = out / '옮긴 곳'; new.mkdir(); fs[0].rename(new / fs[0].name); a = App(out / 'd', new / fs[0].name); ok('옮긴 파일도 읽던 곳에서', a.pos == p); a.close()
    a = App(out / 'd', fs[2]); [a.key(0x22) for _ in range(3)]; p = a.pos; a.st(); time.sleep(2); u.SendMessageW(a.w, 0x113, 1, None); a.p.kill(); a.p.wait(); a = App(out / 'd', fs[2]); ok('갑자기 꺼져도 읽던 곳에서', a.pos == p, (a.pos, p))
    for n, b in (('빈 글.txt', b''), ('그림.txt', bytes(random.Random(1).randbytes(5000))), ('가짜.epub', b'PK\x03\x04abc'), ('문서.hwp', b'\xd0\xcf\x11\xe0' + bytes(600))):
        f = out / n; f.write_bytes(b); subprocess.run([exe, str(f)], env=dict(os.environ, SIMPLE_READER_DIR=str(out / 'd'))); a.st(); ok(f'이상한 파일도 견딤: {n}', u.IsWindow(a.w)); 
        ok('  이유를 알림', a.v['note'] != 'None'); a.shot(n)
    a.close()
if part == '창':
    k = C.WinDLL('kernel32'); k.GlobalAlloc.restype = k.GlobalLock.restype = V; k.GlobalAlloc.argtypes = [C.c_uint, C.c_size_t]; k.GlobalLock.argtypes = k.GlobalUnlock.argtypes = [V]
    u.FindWindowExW.restype, u.FindWindowExW.argtypes = V, [V, V, W.LPCWSTR, W.LPCWSTR]; u.GetWindowThreadProcessId.argtypes = [V, V]; u.IsWindowVisible.argtypes = [V]; CB = C.WINFUNCTYPE(I, V, V); u.EnumChildWindows.argtypes = [V, CB, V]; u.GetClassNameW.argtypes = [V, W.LPWSTR, I]
    def dlg(a, no=()):
        def f():
            w = None
            while w := u.FindWindowExW(None, w, '#32770', None):
                p = W.DWORD(); u.GetWindowThreadProcessId(w, C.byref(p))
                if p.value == a.p.pid and w not in no and u.IsWindowVisible(w): return w
        w = until(f, 15); time.sleep(0.6); return w
    def edit(d, t):
        v = []
        def f(h, _): b = C.create_unicode_buffer(50); u.GetClassNameW(h, b, 50); v.append(h) if b.value == 'Edit' else None; return 1
        u.EnumChildWindows(d, CB(f), None); b = C.create_unicode_buffer(str(t)); r = C.create_unicode_buffer(600)
        # 창이 기본 이름을 늦게 채우면 넣은 이름이 지워진다. 넣은 이름이 그대로 있는지 두 번 거푸 보고 나간다.
        same = 0
        for _ in range(60):
            if not v: u.EnumChildWindows(d, CB(f), None)
            if v: u.SendMessageW(v[0], 0xD, 600, C.cast(r, V)); same = same + 1 if r.value == str(t) else 0
            if same >= 4: return
            if v and not same: u.SendMessageW(v[0], 0xC, 0, C.cast(b, V))
            time.sleep(0.08)
        ok('이름을 넣지 못함', False, r.value)
    def later(a, name): l, t, r, b = next(h for h in a.hits if h[0] == name)[1]; u.PostMessageW(a.w, 0x201, 1, (t + b) // 2 << 16 | (l + r) // 2)
    gone = lambda d: until(lambda: not u.IsWindow(d))
    f = write('흐트러진 글.txt', '\n\n'.join(f'제{i}화 항구\n\n' + '\n\n'.join(cut(p, 56) for p in A * 3) for i in range(1, 8)), 'cp949'); was = f.read_bytes(); g2 = write('다른 글.txt', novel(3)); a = App(out / 'd', f); a.key(0x52)
    later(a, 'Save'); d = dlg(a); ok('저장 창이 뜸', d); u.PostMessageW(d, 0x111, 1, 0); gone(d); time.sleep(0.2); n = out / '흐트러진 글_정리.txt'; t = n.read_bytes().decode('cp949') if n.exists() else ''
    ok('정리한 글을 저장함', A[0] in t and A[6] in t, a.st().v['note']); a.st(); a.shot('저장'); later(a, 'Save'); d = dlg(a); edit(d, f); u.PostMessageW(d, 0x111, 1, 0); e = dlg(a, (d,))
    # 바쁠 때는 확인 창이 첫 신호를 놓치므로 닫힐 때까지 다시 누른다.
    for _ in range(20):
        if not e or not u.IsWindow(e): break
        u.PostMessageW(e, 0x466, 6, 0); u.PostMessageW(e, 0x111, 6, 0); time.sleep(0.3)
    ok('원본 이름을 고르면 확인 창이 뜨고 닫힘', e and not u.IsWindow(e))
    gone(d); until(lambda: '덮어쓰지' in a.st().v['note'], 5); ok('원본에는 덮어쓰지 않음', '덮어쓰지' in a.v['note'] and f.read_bytes() == was, a.v['note'])
    later(a, 'Open'); d = dlg(a); ok('열기 창이 뜸', d); edit(d, g2); u.PostMessageW(d, 0x111, 1, 0); gone(d); time.sleep(0.2); ok('고른 파일이 열림', a.st().v['path'].endswith('다른 글.txt'), a.v['path'])
    a.key(0x56); later(a, 'Pick(0)'); d = dlg(a); ok('색 고르기 창이 뜸', d); [u.SendMessageW(u.GetDlgItem(V(d), i), 0xC, 0, C.cast(C.create_unicode_buffer(x), V)) for i, x in ((706, '40'), (707, '30'), (708, '60'))]; u.PostMessageW(d, 0x111, 1, 0); gone(d); time.sleep(0.2); ok('내 색으로 바뀜', a.st().v['own'].startswith('281e3c') and a.v['own'].endswith(',9'), a.v['own']); a.shot('내 색'); a.key(0x1B)
    import zipfile
    ep = out / '책.epub'
    with zipfile.ZipFile(ep, 'w') as z:
        z.writestr('mimetype', 'application/epub+zip'); z.writestr('META-INF/container.xml', '<container><rootfiles><rootfile full-path="O/c.opf"/></rootfiles></container>')
        z.writestr('O/c.opf', '<package><manifest><item id="n" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>' + ''.join(f'<item id="c{i}" href="c{i}.xhtml" media-type="application/xhtml+xml"/>' for i in range(4)) + '</manifest><spine>' + ''.join(f'<itemref idref="c{i}"/>' for i in range(4)) + '</spine></package>')
        z.writestr('O/nav.xhtml', '<html><body><nav epub:type="toc"><ol>' + ''.join(f'<li><a href="c{i}.xhtml">{i + 1}장 등대</a></li>' for i in range(4)) + '</ol></nav></body></html>')
        for i in range(4): z.writestr(f'O/c{i}.xhtml', f'<html><body><h1>{i + 1}장 등대</h1>' + ''.join(f'<p>{p}</p>' for p in A * 3) + '</body></html>')
    b = struct.pack('<IiiII', 20, 0, 0, 0, 1) + (str(ep) + '\0\0').encode('utf-16-le'); h = k.GlobalAlloc(0x42, len(b)); C.memmove(k.GlobalLock(h), b, len(b)); k.GlobalUnlock(h); u.PostMessageW(a.w, 0x233, h, 0); time.sleep(0.5)
    ok('끌어다 놓은 전자책이 열림', a.st().v['path'].endswith('책.epub') and a.v['toc'] == '4', (a.v['path'], a.v['toc'])); a.click('Panel(Toc)').click('Go(2)'); a.shot('전자책'); a.key(0x1B); a.click('Panel(More)'); later(a, 'About'); time.sleep(0.8)
    w = u.FindWindowW('AppKitAbout', None); ok('정보 창이 뜸', w)
    if w: q, a.w = a.w, w; a.shot('정보'); a.w = q; u.PostMessageW(w, 0x10, 0, 0); time.sleep(0.3)
    a.close()
if part == '사진':
    big = write('큰 글.txt', novel(3000, 6), 'cp949'); print(f'{big.stat().st_size / 1e6:.0f}MB'); t = time.time(); a = App(out / 'd', big, size=(1000, 1100)); print(f'여는 데 {time.time() - t:.2f}초'); ok('큰 글의 목차', a.v['toc'] == '3000')
    ms = []; [(a.key(0x22), ms.append(a.ms)) for _ in range(20)]; print(f'한 쪽 그리기 {sorted(ms)[10]:.0f}ms'); a.key(0x23); ok('큰 글의 끝', a.v['next'] == 'None'); t = time.time(); a.key(0x52); print(f'정리 {time.time() - t:.2f}초'); ok('정리', a.v['clean'] == 'true')
    # 스킨을 켜도 큰 글의 끝에서 느려지지 않는지 본다.
    a.key(0x56)
    for i in (3, 4): a.click(f'Skin({i})').key(0x1B); a.key(0x23); ms = []; [(a.key(0x21), ms.append(a.ms)) for _ in range(9)]; print(f'스킨 {i} 그리기 {sorted(ms)[4]:.0f}ms'); ok(f'스킨 {i} 이 느리지 않음', sorted(ms)[4] < 80); a.key(0x56)
    m = subprocess.run(['powershell', '-NoProfile', '-Command', f'(Get-Process -Id {a.p.pid}).PrivateMemorySize64/1MB'], capture_output=True, text=True).stdout.strip(); print('메모리', m, 'MB'); a.close()
if part == '독자':
    # 낱말대로 줄을 바꾼다. 줄이 바뀌는 곳은 모두 빈칸 뒤이고, 빠진 글이 없다.
    f = write('등대.txt', novel(60), 'cp949'); raw = f.read_bytes().decode('cp949').replace('\r\n', '\n'); by = raw.encode(); a = App(out / 'd', f, size=None); a.shot('낱말대로')
    def starts(n):
        v = []
        for _ in range(n): a.key(0x28); v.append(a.pos)
        return v
    mid = lambda v: [p for p in v if p and by[p - 1:p] not in (b' ', b'\n') and by[p:p + 1] != b'\n']
    v = starts(40); ok('낱말을 자르지 않음', not mid(v) and v == sorted(set(v)), [by[p - 9:p + 9].decode('utf8', 'ignore') for p in mid(v)][:3])
    a.key(0x24); a.key(0x56).click('Wrap(1)').key(0x1B); ok('글자대로 고르면 낱말 안에서도 바뀜', mid(starts(40))); a.key(0x24); a.shot('글자대로'); a.key(0x56).click('Wrap(0)').key(0x1B)
    g1 = write('긴 낱말.txt', '가' * 300 + ' 나나 ' + 'a' * 300 + ' 그런데' + '…' * 90 + '아니\n'); b = App(out / 'e', g1, size=None); ok('한 줄보다 긴 낱말도 나누어 놓음', sum(c for *_, c in b.lines) > 12, b.lines); b.shot('긴 낱말'); b.close()
    # 누르는 곳은 글에서 잰다. 넓은 창에서도 본문의 왼쪽은 앞쪽이다.
    u.SetWindowPos(a.w, None, 0, 0, 2600, 1200, 6); a.key(0x24); a.key(0x22); p = a.pos; a.shot('넓은 창'); px = a.im.load(); w, h = a.im.size; bg = px[5, 300]
    left = next(x for x in range(w) if any(px[x, y] != bg for y in range(120, h - 120))); a.at(left + 20, h // 2); ok('넓은 창에서 본문 왼쪽을 누르면 앞쪽', a.pos == 0, (a.pos, left, w)); a.at(w // 2, h // 2); ok('본문 가운데는 다음 쪽', a.pos == p)
    a.key(0x56); a.shot('넓은 창 설정'); k = next(h for h in a.hits if h[0] == 'Nothing')[1][0]; px = a.im.load(); ok('판이 글을 가리지 않음', all(px[x, y] == px[k - 20, 300] for x in range(k - 20, k - 2) for y in range(150, h - 150, 3))); q = a.pos; a.key(0x1B).key(0x54); a.shot('넓은 창 목차'); ok('판을 열고 닫아도 같은 곳', a.key(0x1B).pos == q == p)
    u.SetWindowPos(a.w, None, 0, 0, 900, 1000, 6); a.st()
    # 누르고 있는 동안 판을 치운다
    a.key(0x56); l, t, r_, b_ = next(h for h in a.hits if h[0] == 'Peek')[1]; x, y = (l + r_) // 2, (t + b_) // 2; u.SendMessageW(a.w, 0x201, 1, V(y << 16 | x)); a.st(); ok('누르고 있으면 판이 비킴', a.v['peek'] == 'true' and not any(h[0] == 'Reset' for h in a.hits)); a.shot('비켜 둠'); u.SendMessageW(a.w, 0x202, 0, V(y << 16 | x)); a.st(); ok('떼면 돌아옴', a.v['peek'] == 'false' and a.v['panel'] == 'Look' and any(h[0] == 'Reset' for h in a.hits))
    # 처음으로 돌리기와 되돌리기
    a.click('Size(1)').click('Size(1)').click('Line(1)').click('Reset'); n = sum(c for *_, c in a.lines); ok('처음으로 돌리면 되돌릴 수 있음', a.v['undo'] == 'true'); a.shot('되돌리기'); a.click('Reset'); ok('되돌리면 맞춰 둔 대로', a.v['undo'] == 'false' and sum(c for *_, c in a.lines) < n); a.click('Reset').key(0x1B)
    u.SetWindowPos(a.w, None, 0, 0, 900, 600, 6); a.key(0x56); a.wheel(-600, 700, 300); roll = a.v['roll']; a.key(0x1B).key(0x56); ok('판을 다시 열면 보던 곳', a.v['roll'] == roll != '0', (roll, a.v['roll'])); a.key(0x1B); u.SetWindowPos(a.w, None, 0, 0, 900, 1000, 6); a.st()
    # 휠은 미끄러진 뒤 멈추고, 멈춘 화면은 미끄러지지 않은 화면과 똑같다.
    a.key(0x24); u.SendMessageW(a.w, 0x8001, 0, None); a.wheel(-120); lag = float(a.v['lag']); ok('휠을 굴리면 미끄러짐', lag > 0, lag); a.shot('미끄러지는 중'); until(lambda: float(a.st().v['lag']) == 0, 3); a.shot('멈춤'); one = a.im.copy(); p = a.pos; a.key(0x22).key(0x24); [a.key(0x28) for _ in range(3)]; until(lambda: float(a.st().v['lag']) == 0, 3); a.shot('세 줄'); ok('멈춘 화면이 줄 글쇠와 같음', a.pos == p and one.tobytes() == a.im.tobytes())
    a.key(0x56).click('Wheel(1)').key(0x1B); a.wheel(-120); ok('바로 고르면 미끄러지지 않음', float(a.v['lag']) == 0); a.wheel(120); a.key(0x56).click('Wheel(0)').key(0x1B); a.key(0x22)
    a.wheel(120); ok('올릴 때는 반대로', float(a.v['lag']) < 0, a.v['lag']); [a.wheel(-120) for _ in range(5)]; a.key(0x22); ok('쪽을 넘기면 바로 멈춤', float(a.v['lag']) == 0)
    # 목차에서 번호
    a.key(0x54); a.key(0x34).key(0x32); a.shot('번호로 찾기'); ok('42화를 고름', a.v['pick'] == 'Some(41)', a.v['pick']); a.key(0x0D); ok('Enter 로 그 회차에 감', by[a.pos:a.pos + 30].decode('utf8', 'ignore').startswith('제42화') and a.v['panel'] == 'None'); a.key(0x54).key(0x39).key(0x39).key(0x39); ok('없는 번호', a.v['pick'] == 'None'); a.key(0x08).key(0x08); ok('지우면 다시 고름', a.v['pick'] == 'Some(8)', a.v['pick']); a.key(0x1B)
    # 찾기
    u.FindWindowExW.restype, u.FindWindowExW.argtypes = V, [V, V, W.LPCWSTR, W.LPCWSTR]; home = a.pos; a.click('Panel(Find)'); e = u.FindWindowExW(a.w, None, 'Edit', None); ok('찾는 글 칸이 뜸', e and a.v['panel'] == 'Find')
    put = lambda s: (u.SendMessageW(e, 0xC, 0, C.cast(C.create_unicode_buffer(s), V)), a.st()); put('종소리'); cnt = raw.count('종소리'); seen = lambda: by[a.pos:a.pos + 700].decode('utf8', 'ignore')
    ok('모두 셈', a.v['found'].endswith(f'/{cnt}'), (a.v['found'], cnt)); ok('연 곳의 뒤에서 가까운 것', a.pos >= home - 400 and '종소리' in seen(), (a.pos, home)); a.shot('찾기'); ok('찾은 말에 색이 있음', any(abs(c[0] - c[2]) > 50 for _, c in a.im.crop((0, 60, a.im.size[0], a.im.size[1] - 120)).getcolors(1 << 24)))
    n0 = int(a.v['found'].split('/')[0]); u.PostMessageW(e, 0x100, 0x0D, 0); time.sleep(0.2); a.st(); ok('Enter 로 다음 것', int(a.v['found'].split('/')[0]) == n0 + 1); a.click('Next(-1)').click('Next(-1)'); ok('앞의 것', int(a.v['found'].split('/')[0]) == (n0 - 1) % cnt)
    put('없는말입니다'); ok('없으면 없다고 함', a.v['found'] == '0/0' and a.pos == home, a.v['found']); a.shot('찾기 없음'); put('등불을'); a.click('Return'); ok('읽던 곳으로 돌아감', a.pos == home and a.v['panel'] == 'None' and not u.IsWindow(e))
    a.click('Panel(Find)'); e = u.FindWindowExW(a.w, None, 'Edit', None); put('등불을'); p = a.pos; u.PostMessageW(e, 0x100, 0x1B, 0); time.sleep(0.2); ok('Esc 로 닫으면 찾은 곳에 남음', a.st().v['panel'] == 'None' and a.pos == p and not u.IsWindow(e)); a.click('Panel(Find)').key(0x52); ok('찾다가 글을 정리해도 됨', a.v['panel'] == 'None' and a.v['clean'] == 'true'); a.key(0x52)
    # 전체 화면의 아래 줄
    a.key(0x7A); a.shot('전체'); a.move(a.im.size[0] // 2, a.im.size[1] - 5); ok('아래 끝으로 가면 단추 줄이 나옴', a.st().v['bar'] == 'true'); a.shot('전체 아래'); a.move(a.im.size[0] // 2, a.im.size[1] // 2); ok('가운데로 오면 사라짐', a.st().v['bar'] == 'false'); a.key(0x7A)
    # 어두운 배색은 스킨을 바꿔도 그대로
    a.key(0x56).click('Theme(4)')
    for i in (3, 4, 0): a.click(f'Skin({i})'); ok(f'먹색 그대로(스킨 {i})', a.v['theme'] == '4' and a.v['skin'] == str(i)); a.shot(f'먹색 스킨 {i}')
    a.key(0x1B); a.shot('먹색')
    # 읽던 책에서 빼기
    f2 = write('둘째.txt', novel(3)); subprocess.run([exe, str(f2)], env=dict(os.environ, SIMPLE_READER_DIR=str(out / 'd'))); a.st(); a.click('Panel(Recent)'); ok('지금 책에는 빼는 단추가 없음', [h[0] for h in a.hits if h[0].startswith('Drop')] == ['Drop(1)']); a.click('Drop(1)'); a.shot('빼기'); a.click('Drop(1)').key(0x1B).click('Panel(Recent)'); ok('되돌리면 남음', any(h[0] == 'Book(1)' for h in a.hits)); a.shot('읽던 책'); a.click('Drop(1)').key(0x1B).click('Panel(Recent)'); ok('닫으면 빠짐', not any(h[0] == 'Book(1)' for h in a.hits) and f.exists()); t = a.close(); ok('읽던 회차를 적음', '\t제1화 등대의 밤' in t and t.count('book=') == 1, t)
    f = write('흐트러진 글.txt', '\n\n'.join(f'제{i}화 항구\n\n' + '\n\n'.join(cut(p, 56) for p in A * 3) for i in range(1, 8)), 'cp949'); a = App(out / 'n', f, size=None); ok('처음 여는 흐트러진 글이면 알림', '흐트러진' in a.v['note'], a.v['note']); a.shot('알림'); a.close(); a = App(out / 'n', f, size=None); ok('두 번째에는 알리지 않음', a.v['note'] == 'None'); a.close()
if __name__ == '__main__': print('실패', bad); sys.exit(bad > 0)
