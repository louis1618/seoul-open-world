"""번호판 글자 그림: 윗줄 숫자 0~9, 아랫줄 한글 여덟 자. 빨강 채널이 글자의 짙기다."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
A = Path(__file__).resolve().parent.parent / "assets"
im = Image.new("RGBA", (1024, 256), (0, 0, 0, 255)); d = ImageDraw.Draw(im)
def put(ch, x, y, w, h, m):
    f = ImageFont.truetype(str(A / "fonts/Pretendard-SemiBold.ttf"), 200); g = Image.new("L", (400, 400)); ImageDraw.Draw(g).text((100, 60), ch, 255, font=f)
    g = g.crop(g.getbbox()); im.paste(Image.merge("RGBA", [(q := g.resize((w - 2 * m, h - 2 * m), 3)), q, q, Image.new("L", q.size, 255)]), (x + m, y + m))
for i in range(10): put(str(i), i * 64, 0, 64 if i != 1 else 48, 128, 8)
for i, ch in enumerate("가나다라마아바사"): put(ch, i * 128, 128, 128, 128, 10)
im.save(A / "textures/plate.png")
