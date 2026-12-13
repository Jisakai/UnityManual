"""Original glass folio artwork. Regenerate with Python + Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw,ImageFilter, ImageChops
from math import sin,cos,pi
from random import Random
root=Path(__file__).resolve().parents[1]/'assets'
root.mkdir(exist_ok=True)
rng=Random(7)
w,h=2160,490
art=Image.new('RGB',(w,h),'#181e32')
def glow(center,size,color):
    global art
    mask=Image.new('L',(w,h));d=ImageDraw.Draw(mask);x,y=center;rx,ry=size
    d.ellipse((x-rx,y-ry,x+rx,y+ry),fill=220)
    art=Image.composite(Image.new('RGB',(w,h),color),art,mask.filter(ImageFilter.GaussianBlur(190)))
glow((1630,260),(760,460),'#41418f');glow((1820,380),(375,200),'#30578b');glow((1350,-40),(360,100),'#733ebe')
ink=ImageDraw.Draw(art,'RGBA')
for i in range(74):
    coords=[(x,405+i*2.45+sin(x/231+i*.014)*118-0.16*(x-700)) for x in range(550,w+10,9)]
    ink.line(coords,fill=(150,200,255,30+int(16*cos(i/4))),width=2)
for i in range(230):
    x=rng.randrange(800,w);y=rng.randrange(h);r=rng.choice((1,1,1,2,3));a=rng.randint(45,160)
    ink.ellipse((x-r,y-r,x+r,y+r),fill=(204,215,255,a))
for x,y,z in [(1210,134,13),(1960,96,12),(1860,397,7),(1455,415,9),(1070,305,6)]:
    ink.polygon([(x-z,y),(x-2,y-2),(x,y-z),(x+2,y-2),(x+z,y),(x+2,y+2),(x,y+z),(x-2,y+2)],fill='#d3e8ff')
def folio(im,x,y,r):
    def points(pts,dy=0):return [(x+round(a*r),y+round((b+dy)*r)) for a,b in pts]
    diamond=[(-1,0),(0,-.445),(1,0),(0,.445)]
    for i,(c1,c2,c3) in enumerate([('#9271f8','#523cbd','#bdacff'),('#5a9cfa','#285ac1','#a0dbff'),('#6af5ff','#4870e9','#ddffff')]):
        dy=.34-.34*i
        poly=points(diamond,dy)
        d=ImageDraw.Draw(im,'RGBA');c=tuple(bytes.fromhex(c1[1:]));c0=tuple(bytes.fromhex(c2[1:]));ct=tuple(bytes.fromhex(c3[1:]));
        for k in range(round(r*.09),0,-1):d.polygon([(a,b+k) for a,b in poly],fill=tuple(round(a+(b-a)*k/(r*.09)) for a,b in zip(c,c0))+(235,))
        mask=Image.new('L',im.size);ImageDraw.Draw(mask).polygon(poly,fill=216)
        sheet=Image.new('RGB',im.size);brush=ImageDraw.Draw(sheet)
        for j in range(-r,r+1):
            t=(j+r)/(2*r);u=.22+.78*t;col=tuple(round(a+(b-a)*u) for a,b in zip(c0,c));brush.line((x+j,0,x+j,im.height),fill=col)
        im.paste(sheet,(0,0),mask);d=ImageDraw.Draw(im,'RGBA');d.line(poly+[poly[0]],fill=ct,width=max(2,r//75),joint='curve')
        d.line(points([(-1,.09),(0,.535),(1,.09)],dy),fill=ct+(156,),width=max(1,r//100));d.line(points([(0,.445),(0,.535)],dy),fill=ct,width=max(1,r//95))
        d.polygon(points([(0,-.44),(.99,0),(0,.44)],dy),fill=(215,255,255,44))
        if i==2:
            d.polygon(points([(-.74,0),(-.08,-.3),(.06,-.24),(-.6,.06)],dy),fill=(244,254,255,150));d.polygon(points([(-.48,.11),(.18,-.19),(.3,-.13),(-.36,.17)],dy),fill=(244,254,255,130))
folio(art,1625,232,245)
for x in range(1180):
    ink=ImageDraw.Draw(art,'RGBA') if x==0 else ink
    ink.line((x,0,x,h),fill=(23,29,48,round(238*(1-(x/1180)**2))))
art.resize((1296,294),Image.Resampling.LANCZOS).save(root/'folio.jpg',quality=94,subsampling=0)
icon=Image.new('RGB',(512,512),'#191f35');folio(icon,256,245,215);icon=icon.convert('RGBA');mask=Image.new('L',icon.size);ImageDraw.Draw(mask).rounded_rectangle((0,0,511,511),112,fill=255);icon.putalpha(mask);icon.resize((128,128),Image.Resampling.LANCZOS).save(root/'icon.png');icon.save(root/'icon.ico',sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])
