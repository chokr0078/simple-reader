"""소개에 쓸 화면 사진. 지어낸 글로 찍는다. 보이지 않는 데스크톱에서 돌린다.
    python -X utf8 tests/screenshots.py <빈 폴더> <그림을 둘 폴더> <ko|en>"""
import os, pathlib, sys
to, lang = pathlib.Path(sys.argv[2]).resolve(), sys.argv[3]; sys.argv = ['x', f'사진-{lang}', sys.argv[1]]; os.environ['APPKIT_LANG'] = lang
import window_check as w
from PIL import Image
KO = ['비는 한낮부터 내렸다. 늙은 등대지기는 우산을 접고 바닷가 언덕 위의 작은 집으로 올라갔다.', '“오늘은 배가 한 척도 들어오지 않았어요.” 문 앞에서 기다리던 아이가 말했다.', '등대지기는 고개를 끄덕이고 젖은 외투를 벽에 걸었다. 난로 위에서 주전자가 끓고, 창밖의 등불이 안개 속에서 희미하게 흔들렸다.', '“내일은 들어올 거다. 바람이 바뀌고 있으니, 새벽이면 만 안의 돛이 모두 보일 게다.”', '그는 창가에 앉아 어두운 바다를 오래 바라보았다. 어디선가 종소리가 들리는 듯했지만, 방파제에 쇠사슬이 부딪치는 소리였다.']
EN = ['The rain had been falling since noon, and the old lighthouse keeper folded his umbrella before he climbed the hill to his small house by the sea.', '“No ships came in today,” said the boy waiting at the door.', 'The keeper nodded and hung his wet coat on the wall. A kettle was humming on the stove, and the lamps outside the window trembled faintly in the fog.', '“They will come tomorrow. The wind is turning, and by dawn we shall see every sail in the bay.”', 'He sat by the window and watched the dark water for a long time. Somewhere a bell seemed to ring, but it was only a chain striking the harbor wall.']
T, heads, name = (KO, ['1화 등대', '2화 편지', '3화 안개', '4화 새벽'], '등대지기.txt') if lang == 'ko' else (EN, ['Chapter 1. The Lighthouse', 'Chapter 2. A Letter', 'Chapter 3. Fog', 'Chapter 4. Dawn'], 'The Lighthouse.txt')
f = w.write(name, '\n\n'.join(h + '\n\n' + '\n\n'.join(T * 5) for h in heads) + '\n'); a = w.App(w.out / 'd', f, size=(1500, 1000)); a.st(); a.shot('사진'); a.close()
p = next(w.out.rglob('사진.png')); im = Image.open(p).convert('RGB'); print(im.size); im.save(to / f'simple-reader{"-en" if lang == "en" else ""}.webp', quality=90)
