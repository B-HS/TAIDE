import json,sys,glob,os
from PIL import Image
base=sys.argv[1]; names=sys.argv[2:]
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5)), (int(h[7:9],16) if len(h)>7 else 255)
for p in sorted(glob.glob(base+'/*.png')):
    n=os.path.basename(p)[:-4]
    if names and n not in names: continue
    try: j=json.load(open(base+'/'+n+'.json'))
    except Exception: continue
    im=Image.open(p).convert('RGB'); W,H=im.size
    for t in j['texts']:
        x,y,w,h=t['rect']; s=t['text'].strip()
        if not s or w<4 or h<4: continue
        x0,y0,x1,y1=max(0,int(x)),max(0,int(y)),min(W,int(x+min(w,400))+1),min(H,int(y+min(h,40))+1)
        if x1-x0<4 or y1-y0<4: continue
        rgb,a=hexrgb(t['color'])
        if a<20: continue
        part=im.crop((x0,y0,x1,y1)); px=list(part.getdata())
        near=min(sum(abs(c-d) for c,d in zip(q,rgb)) for q in px)
        bg=max(part.getcolors(part.size[0]*part.size[1]))[1]
        contrast=max(sum(abs(c-d) for c,d in zip(q,bg)) for q in px)
        want=sum(abs(c-d) for c,d in zip(rgb,bg))*a/255
        if want>60 and contrast<want*0.35:
            print(n, repr(s[:50]), 'rect',[round(v) for v in t['rect']], t['color'], 'contrast',contrast,'want',round(want))
