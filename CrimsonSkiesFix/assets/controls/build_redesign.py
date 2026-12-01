#!/usr/bin/env python3
"""Rebuild the approved controller diagrams; original frame and invite remain byte-identical where untouched."""
from pathlib import Path
import hashlib, struct, zlib, cv2, numpy as np, os
from PIL import Image, ImageDraw, ImageFilter, ImageFont
ROOT=Path(__file__).parent
S=2; W=800; H=420
R=Image.Resampling.LANCZOS
# coordinates on the 1408x1056 design, cropped to (480,450,1100,875)
WIRES={2:[[(165,38),(120,12),(0,12)],[(142,140),(0,140)],[(216,233),(0,248)],[(366,127),(382,0)],[(492,38),(575,6),(620,6)],[(495,99),(540,89),(592,72),(620,72)],[(535,140),(592,124),(620,124)],[(544,146),(592,177),(620,177)],[(494,184),(592,227),(620,227)],[(417,248),(527,300),(620,300)]],3:[[(124,26),(100,4),(0,4)],[(118,136),(0,135)],[(182,237),(0,237)],[(394,99),(366,0)],[(502,26),(563,0),(620,0)],[(508,103),(599,67),(620,67)],[(549,136),(594,117),(620,117)],[(551,154),(594,166),(620,166)],[(500,187),(582,215),(620,215)],[(424,245),(524,294),(620,294)]]}
def finish_controller(f):
    base=Image.open(ROOT/f'controller-base-{f}.png').convert('RGBA')
    clean=np.array(base.convert('RGB')); mask=np.array(base.getchannel('A'))
    rgb=clean.copy(); wire=np.zeros_like(mask)
    for pts in WIRES[f]:
        cv2.polylines(wire,[np.array(pts)],False,255,13);cv2.circle(wire,pts[0],10,255,-1)
    # Rebuild a clean glossy circular button using the intact X / square
    # button of the very same illustration as the donor. No new shell
    # design. The relief and highlight remain photographic; only the
    # affected button faces and rings are restored.
    yy,xx=np.indices(mask.shape)
    donor_center=(443,139) if f==2 else (448,146)
    cx,cy=donor_center; rad=26
    donor=clean[cy-rad:cy+rad+1,cx-rad:cx+rad+1].copy()
    py,px=np.indices(donor.shape[:2]); dx=px-rad;dy=py-rad;rr=np.hypot(dx,dy)
    hsv=cv2.cvtColor(donor,cv2.COLOR_RGB2HSV)
    if f==2:
        glyph=((hsv[:,:,2]<100)&(rr<16)).astype(np.uint8)*255
    else:
        glyph=((hsv[:,:,1]>65)&(hsv[:,:,2]>110)&(rr<16)).astype(np.uint8)*255
    glyph=cv2.dilate(glyph,np.ones((3,3),np.uint8))
    blank=cv2.inpaint(donor,glyph,3,cv2.INPAINT_TELEA)
    if f==2:
        # Fit a smooth illumination field to the donor's unmarked blue
        # center, avoiding a ghost of the original black X glyph.
        z=hsv[:,:,2].astype(float); valid=(rr<17)&(hsv[:,:,0]>82)&(hsv[:,:,0]<135)&(hsv[:,:,1]>65)&(z>100)&(glyph==0)
        design=np.stack([np.ones_like(dx),dx,dy,dx*dx,dx*dy,dy*dy],axis=-1)
        if valid.sum()>30:
            predicted=np.empty_like(donor,dtype=float)
            for k in range(3):
                fit=np.linalg.lstsq(design[valid],donor[:,:,k][valid],rcond=None)[0]
                predicted[:,:,k]=design@fit
            a=np.clip((17-rr)/4,0,1)[...,None]
            blank=np.clip(blank*(1-a)+predicted*a,0,255).astype(np.uint8)
    # The Xbox donor's face is recolored in HSV, retaining the original
    # ring metal, gloss, and shading. Match original local hue and saturation.
    centers=([(484,96,'Y',24),(526,138,'B',23),(484,181,'A',24)] if f==2 else [(489,106,'triangle',23),(531,146,'circle',23),(490,186,'cross',23)])
    for cx,cy,symbol,r in centers:
        tile=blank.copy()
        if f==2:
            bh=cv2.cvtColor(tile,cv2.COLOR_RGB2HSV).astype(np.float32)
            # Keep neutral white specular glints and the ring unchanged.
            hue={'Y':21,'B':1,'A':40}[symbol]
            face=(rr<23)&(bh[:,:,0]>82)&(bh[:,:,0]<135)&(bh[:,:,1]>25)
            bh[:,:,0][face]=hue
            bh[:,:,1][face]=np.minimum(255,bh[:,:,1][face]*1.08)
            bh[:,:,2][face]=np.minimum(255,bh[:,:,2][face]*({'Y':1.13,'B':1.00,'A':.94}[symbol]))
            tile=cv2.cvtColor(bh.astype(np.uint8),cv2.COLOR_HSV2RGB)
        # Reuse the donor ring and surface, scale by the existing button
        # radius. Fade only the last few pixels outside the metal ring.
        t=Image.fromarray(tile);d=ImageDraw.Draw(t)
        if f==2:
            font=ImageFont.truetype(os.environ.get('CSF_CONDENSED_FONT','/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-Bold.ttf'),29)
            d.text((rad,rad-1),symbol,font=font,anchor='mm',fill=(245,223,187) if symbol=='B' else (16,20,13))
        else:
            # Crisp PlayStation symbols, with the original colors.
            c={'triangle':(42,219,145),'circle':(243,64,42),'cross':(46,156,234)}[symbol];t=t.resize((t.width*4,t.height*4),R);d=ImageDraw.Draw(t);q=rad*4;z=44
            if symbol=='triangle': d.line([(q,q-z),(q-z,q+z),(q+z,q+z),(q,q-z)],fill=c,width=12,joint='curve')
            elif symbol=='circle':d.ellipse((q-z,q-z,q+z,q+z),outline=c,width=16)
            else:
                d.line([(q-z,q-z),(q+z,q+z)],fill=c,width=16);d.line([(q-z,q+z),(q+z,q-z)],fill=c,width=16)
            t=t.resize((2*rad+1,2*rad+1),R)
        # Keep the donor at native scale and restore the damaged rim.
        # Blend from ring edge into existing local shell only.
        n=2*(r+2)+1
        tile=cv2.resize(np.array(t),(n,n),interpolation=cv2.INTER_CUBIC)
        iy,ix=np.indices((n,n));a=np.clip((r+2-np.hypot(ix-r-2,iy-r-2))/3,0,1)[...,None]
        dest=clean[cy-r-2:cy+r+3,cx-r-2:cx+r+3]
        if dest.shape==tile.shape:dest[:]=np.round(dest*(1-a)+tile*a).astype(np.uint8)
    # Add fine texture only where old lines crossed the metal outside the
    # buttons. This avoids turning the removed leader into a blurred stripe.
    radius=np.ones(mask.shape,dtype=bool)
    for cx,cy,_,r in centers:radius &= np.hypot(xx-cx,yy-cy)>r+2
    detail=clean.astype(np.float32)-cv2.GaussianBlur(clean.astype(np.float32),(0,0),1.2)
    grain=detail[245:290,470:510]
    tiled=grain[(yy-245)%grain.shape[0],(xx-470)%grain.shape[1]]
    blend=(cv2.GaussianBlur(wire,(5,5),.9).astype(np.float32)/255*radius*(mask>0)*(xx>495)*(yy>75))[...,None]
    clean=np.clip(clean.astype(np.float32)+tiled*blend,0,255).astype(np.uint8)
    if f==3:
        # Remove the former R2 marker and remaining prototype Options
        # leader from the source; no extra stroke survives underneath.
        m=np.zeros(mask.shape,np.uint8)
        cv2.circle(m,(502,26),8,255,-1)
        cv2.line(m,(502,26),(521,18),255,9)
        cv2.line(m,(374,43),(394,98),255,10)
        cv2.circle(m,(394,99),8,255,-1)
        m=cv2.bitwise_and(m,mask)
        clean=cv2.inpaint(clean,m,3,cv2.INPAINT_TELEA)
    return Image.fromarray(np.dstack((clean,mask)),'RGBA')

def box(b):return tuple(round(v*S) for v in b)
def line(d,pts,fill,width=1):d.line([tuple(round(v*S) for v in p) for p in pts],fill=fill,width=width*S,joint='curve')
def wire(im,pts):
    assert 2 <= len(pts) <= 3, pts
    d=ImageDraw.Draw(im);line(d,[(x,y+1) for x,y in pts],(35,15,7,210),3);line(d,pts,(174,126,60),2);line(d,pts,(251,225,164),1)
    x,y=pts[-1];d.ellipse(box((x-3.5,y-3.5,x+3.5,y+3.5)),fill=(227,176,66),outline=(54,33,12),width=2);d.ellipse(box((x-1.6,y-2,x+1,y+1)),fill=(255,234,167))
def badge(im,b,c=None):
    d=ImageDraw.Draw(im);x,y,x2,y2=b
    if c:
        d.ellipse(box(b),fill=(34,25,18),outline=(124,78,32),width=3)
        d.ellipse(box((x+1,y+1,x2-1,y2-1)),fill=c,outline=(245,216,143),width=2)
        d.arc(box((x+3,y+3,x2-3,y2-3)),190,330,fill=(255,244,204),width=2)
    else:
        d.rounded_rectangle(box(b),radius=6*S,fill=(38,29,23),outline=(120,79,31),width=3)
        d.rounded_rectangle(box((x+1,y+1,x2-1,y2-1)),radius=5*S,outline=(231,196,126),width=2)
        line(d,[(x+6,y+2),(x2-6,y+2)],(255,230,167),1)

def shoulder_badge(im,b,trigger):
    x,y,x2,y2=b; d=ImageDraw.Draw(im)
    if trigger:
        # Deeper, subtly tapered trigger key with a lower travel bevel.
        pts=[(x+5,y-2),(x2-5,y-2),(x2,y+3),(x2-3,y2+2),(x+3,y2+2),(x,y+3)]
        d.polygon([tuple(round(v*S) for v in q) for q in pts],fill=(32,23,17),outline=(120,79,31),width=3)
        line(d,[(x+6,y),(x2-6,y),(x2-2,y+4),(x2-5,y2),(x+5,y2),(x+2,y+4),(x+6,y)],(231,196,126),1)
        line(d,[(x+8,y2-2),(x2-8,y2-2)],(102,68,31),1)
    else:
        # Slim rounded shoulder button, distinct from the trigger.
        d.rounded_rectangle(box((x,y+4,x2,y2-4)),radius=7*S,fill=(38,29,23),outline=(120,79,31),width=3)
        d.rounded_rectangle(box((x+1,y+5,x2-1,y2-5)),radius=6*S,outline=(231,196,126),width=2)

# The native invite is an independent frozen stream, not regenerated.
native=(ROOT/'native-decoration.zlib').read_bytes()
assert len(zlib.decompress(native))==1600*840*4
entries=[b'',b'',native]
# retain exact header, outer frame and footer, clear old interior plates,
# lines, pad and icons; no per-action plaque remains.
for f in (2,3):
 im=Image.open(ROOT/f'frame-{f}.png').convert('RGBA');assert im.size==(1600,840)
 pad=finish_controller(f);pad.save(ROOT/f'controller-{f}.png');x0,y0=224,104;pw=352;ph=round(pw*pad.height/pad.width);pad=pad.resize((pw*S,ph*S),R)
 shadow=Image.new('RGBA',im.size);shadow.paste((7,3,3,220),box((x0,y0+4,x0+pw,y0+4+ph)),pad.getchannel('A'));im=Image.alpha_composite(im,shadow.filter(ImageFilter.GaussianBlur(8)))
 layer=Image.new('RGBA',im.size);layer.paste(pad,box((x0,y0)));im=Image.alpha_composite(im,layer)
 def anchor(x,y):return (x0+x*pw/620,y0+y*ph/425)
 T=({ 'lt':(150,42),'lb':(132,75),'ls':(142,140),'l3':(166,165),'dp':(216,233),'rt':(496,42),'rb':(523,74),'n':(505,98),'e':(544,140),'s':(506,183),'w':(443,157),'rs':(417,248),'opt':(382,135)} if f==2 else {'lt':(105,42),'lb':(103,73),'dp':(118,136),'ls':(182,237),'l3':(199,259),'rt':(511,42),'rb':(525,74),'n':(510,103),'e':(554,147),'s':(510,187),'w':(448,162),'rs':(424,245),'opt':(414,100)})
 keys=['lt','lb','ls','l3','dp'] if f==2 else ['lt','lb','dp','ls','l3']
 for y,k in zip([84,126,168,210,252],keys):
    a=anchor(*T[k]);print(f,k,tuple(round(v*S) for v in a)) # entire leader drawn at runtime
    if k in ('lt','lb'):shoulder_badge(im,(54,y+2,96,y+24),k=='lt')
    else:badge(im,(54,y+2,96,y+24))
 for i,(y,k) in enumerate(zip([84,126,168,210,252,294,336],['rt','rb','n','e','s','w','rs'])):
    a=anchor(*T[k]);pts=[(596,y+13),(568,y+13),a]
    if k=='w':pts=[(596,y+13),(551,y+13),a]
    if k=='rs':pts=[(596,y+13),(560,y+13),a]
    wire(im,pts)
    if 2<=i<=5:
       if f==2: c=[(190,144,12),(164,31,27),(55,128,28),(24,94,163)][i-2]
       else:c=(35,30,27)
       badge(im,(600,y+1,624,y+25),c)
       d=ImageDraw.Draw(im);cx,cy=612,y+13
       if f==2:
           font=ImageFont.truetype(os.environ.get('CSF_BOLD_FONT','/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'),31)
           d.text(box((cx,cy)),['Y','B','A','X'][i-2],font=font,anchor='mm',fill=(24,20,16) if i==2 else (248,235,205),stroke_width=1,stroke_fill=(35,23,15))
       else:
           col=[(83,220,172),(236,91,93),(104,168,240),(219,118,199)][i-2];r=6.5
           if i==2:line(d,[(cx,cy-r),(cx-r,cy+r),(cx+r,cy+r),(cx,cy-r)],col,2)
           elif i==3:d.ellipse(box((cx-r,cy-r,cx+r,cy+r)),outline=col,width=4)
           elif i==4:
               line(d,[(cx-r,cy-r),(cx+r,cy+r)],col,2);line(d,[(cx-r,cy+r),(cx+r,cy-r)],col,2)
           else:d.rectangle(box((cx-r,cy-r,cx+r,cy+r)),outline=col,width=4)
    elif k in ('rt','rb'):shoulder_badge(im,(591,y+2,631,y+24),k=='rt')
    else:badge(im,(591,y+2,631,y+24))
 a=anchor(*T['opt']);wire(im,[(386,92),a]);badge(im,(334,70,394,92))
 im.save(ROOT/f'panel-{f}.png');entries[f-2]=zlib.compress(im.tobytes('raw','BGRA'),9)
pack=b'CSFART14'+struct.pack('<III',1600,840,3)+b''.join(struct.pack('<I',len(x))+x for x in entries)
(ROOT/'controls-art.pack').write_bytes(pack)
print(len(pack),hashlib.sha256(pack).hexdigest())
