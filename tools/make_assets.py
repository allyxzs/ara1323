#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic, fictional demo values)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
ROOT=Path(__file__).resolve().parent.parent; ASSETS=ROOT/"assets"
BG=(24, 4, 4); PANEL=(48, 10, 10); ACCENT=(248, 113, 113); TEXT=(255, 241, 241); MUTED=(216, 168, 168)
TITLE="ARA 1323 · Old Photography Explorer"; SUB="Discovers connections and curiosities in old photography, under the magnifier."
BARS=[('Daguerre', 90), ('Talbot', 86), ('Kodak', 94), ('Leica', 88), ('Polaroid', 84), ('Paris', 78)]
def font(s,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try: return ImageFont.truetype(p,s)
    except OSError: return ImageFont.load_default()
def draw(im,frac=1.0):
    d=ImageDraw.Draw(im); W,H=im.size; s=W/1280
    d.rounded_rectangle([40*s,36*s,W-40*s,H-36*s],radius=28*s,fill=PANEL,outline=ACCENT,width=max(2,int(3*s)))
    d.text((76*s,70*s),TITLE,font=font(int(44*s),True),fill=TEXT)
    d.text((76*s,132*s),SUB[:88],font=font(int(22*s)),fill=MUTED)
    kind="lens"
    if kind=="film":
        d.rounded_rectangle([76*s,190*s,W-76*s,330*s],radius=14*s,fill=(18,11,2))
        for i in range(14):
            x=(96+i*78)*s; d.rounded_rectangle([x,202*s,x+34*s,218*s],radius=4*s,fill=ACCENT); d.rounded_rectangle([x,302*s,x+34*s,318*s],radius=4*s,fill=ACCENT)
        for i,y in enumerate([1839,1841,1851,1888,1925,1948]):
            x=(96+i*178)*s; d.rounded_rectangle([x,228*s,x+150*s,292*s],radius=8*s,fill=ACCENT); d.text((x+14*s,246*s),str(y),font=font(int(30*s),True),fill=(28,18,2))
    elif kind=="box":
        for i in range(8):
            x=(76+i*138)*s; d.rounded_rectangle([x,195*s,x+118*s,325*s],radius=12*s,fill=(12,40,64),outline=ACCENT,width=2)
            d.text((x+12*s,212*s),f"NEG-{i+1:02d}",font=font(int(18*s),True),fill=ACCENT); d.text((x+12*s,262*s),str([1897,1904,1912,1926,1935,1948,1957,1969][i]),font=font(int(30*s),True),fill=TEXT)
    elif kind=="lens":
        d.rounded_rectangle([76*s,190*s,W-76*s,340*s],radius=16*s,fill=(124,74,45))
        cx,cy,r=360*s,265*s,86*s; d.ellipse([cx-r,cy-r,cx+r,cy+r],outline=(26,5,5),width=int(16*s)); d.line([cx+62*s,cy+62*s,cx+150*s,cy+118*s],fill=(26,5,5),width=int(22*s))
        d.text((cx-70*s,cy-16*s),"1839 > 1948",font=font(int(26*s),True),fill=(255,255,255))
    else:
        d.ellipse([W-150*s,180*s,W-104*s,226*s],fill=ACCENT)
        for i,label in enumerate(["DEV","STOP","FIX","WASH"]):
            x=(76+i*282)*s; d.polygon([(x,220*s),(x+250*s,220*s),(x+224*s,335*s),(x+26*s,335*s)],fill=(6,40,20),outline=ACCENT)
            d.text((x+88*s,292*s),label,font=font(int(26*s),True),fill=ACCENT)
    y=380*s
    for label,val in BARS:
        d.text((76*s,y),str(label)[:26],font=font(int(22*s)),fill=TEXT)
        d.rounded_rectangle([380*s,y,W-220*s,y+26*s],radius=13*s,fill=(0,0,0))
        d.rounded_rectangle([380*s,y,380*s+(W-600*s)*min(1,val/100)*frac,y+26*s],radius=13*s,fill=ACCENT)
        d.text((W-190*s,y),str(val),font=font(int(24*s),True),fill=ACCENT); y+=52*s
    d.text((76*s,H-86*s),"127.0.0.1:13230  ·  EN / PT / ES  ·  local & private",font=font(int(22*s),True),fill=MUTED)
    return im
def main():
    ASSETS.mkdir(exist_ok=True)
    draw(Image.new("RGB",(1280,800),BG)).save(ASSETS/"print.png")
    frames=[draw(Image.new("RGB",(960,600),BG),(i+1)/12) for i in range(12)]
    frames[0].save(ASSETS/"demo.gif",save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets/print.png assets/demo.gif")
if __name__=="__main__": main()
