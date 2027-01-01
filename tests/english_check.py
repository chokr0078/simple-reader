"""영어 화면과 영어 소설 시험. 글은 모두 지어낸 것이다. 보이지 않는 데스크톱에서 돌린다.
    python -X utf8 tests/english_check.py <결과 폴더>"""
import os, re, sys
sys.argv = ['x', '영어', sys.argv[1]]; os.environ['APPKIT_LANG'] = 'en'
import window_check as w
from window_check import App, ok, out, write, until, time
T = ['The rain had been falling since noon, and the old lighthouse keeper folded his umbrella before he climbed the hill to his small house by the sea.', '“No ships came in today,” said the boy waiting at the door.',
     'The keeper nodded and hung his wet coat on the wall. A kettle was humming on the stove, and the lamps outside the window trembled faintly in the fog.', '“They will come tomorrow. The wind is turning, and by dawn we shall see every sail in the bay.”', 'The boy did not answer.',
     'He sat by the window and watched the dark water for a long time. Somewhere a bell seemed to ring, but it was only a chain striking the harbor wall.']
HEAD = ['Prologue', 'Chapter 1. The Lighthouse', 'Chapter 2. A Letter', 'CHAPTER III', 'Chapter Four: The Bay', 'Epilogue']
def novel(k=4): return '\n\n'.join(h + '\n\n' + '\n\n'.join(T * k) for h in HEAD) + '\n'
hangul = lambda s: re.findall('[가-힣]+', s)
f = write('The Lighthouse.txt', novel()); a = App(out / 'd', f)
def see(n): a.st(); a.shot(n); h = [x for x in a.hits if hangul(x[2])]; ok(f'{n}: 설명에 한글이 없음', not h, h[:5]); ok(f'{n}: 알림에 한글이 없음', not hangul(a.v['note']), a.v['note'])
def title(): b = w.C.create_unicode_buffer(300); w.u.GetWindowTextW(a.w, b, 300); return b.value
see('1 본문'); ok('영어 제목', title() == 'The Lighthouse - Simple Reader', title()); ok('영어 회차 여섯을 찾음', a.v['toc'] == '6', a.v['toc'])
for n, p in (('2 목차', 'Toc'), ('3 최근', 'Recent'), ('4 설정', 'Look'), ('5 더 보기', 'More')): a.click(f'Panel({p})'); see(n); a.key(0x1B)
a.click('Panel(Look)'); a.click('Reset'); see('6 설정 아래'); a.key(0x1B)
a.click('Panel(Look)'); a.click('Panel(Fonts)'); see('7 글꼴'); a.key(0x1B); a.key(0x1B)
for k in (3, 4):
    a.click('Panel(Look)'); a.click(f'Skin({k})'); a.key(0x1B); see(f'8 스킨 {k}')
a.click('Panel(Look)'); a.click('Skin(0)'); a.key(0x1B)
# 줄이 중간에서 끊긴 영어 글
def cut(p, m=60):
    v, l = [], ''
    for x in p.split(' '):
        if l and len(l) + 1 + len(x) > m: v.append(l); l = ''
        l += (' ' if l else '') + x
    return '\n'.join(v + [l])
g = write('Broken.txt', '\n\n'.join('\n\n'.join([h] + [cut(p) for p in T * 4]) for h in HEAD) + '\n'); a.close(); a = App(out / 'd', g); see('9 끊긴 글'); n = int(a.v['paras'])
ok('줄이 흐트러졌다고 알림', a.v['messy'] == 'true', a.v['messy']); a.key(0x52); see('10 정리'); ok('정리하면 문단이 줄어듦', int(a.v['paras']) < n * 0.7, (n, a.v['paras'])); ok('정리해도 회차 여섯', a.v['toc'] == '6', a.v['toc'])
# 언어를 바꾸면 바로 바뀌고 기억한다
a.click('Panel(More)'); a.click('Lang'); a.shot('11 한국어로'); ok('누르면 한국어 제목', title().endswith('- 심플리더'), title()); ok('설명도 한국어', any(hangul(x[2]) for x in a.hits)); s = a.close(); ok('고른 말을 적음', 'lang=ko' in s, s[:200])
del os.environ['APPKIT_LANG']; a = App(out / 'd'); ok('다시 켜도 한국어', title().endswith('- 심플리더'), title()); a.click('Panel(More)'); a.click('Lang'); ok('다시 영어', title().endswith('- Simple Reader'), title()); s = a.close(); ok('영어를 적음', 'lang=en' in s); a = App(out / 'd'); ok('다시 켜도 영어', title().endswith('- Simple Reader'), title()); see('12 다시 켬'); a.close()
print('실패', w.bad); sys.exit(bool(w.bad))
