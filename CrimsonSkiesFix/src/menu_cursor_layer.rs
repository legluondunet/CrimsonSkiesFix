//! Preserve the original software cursor through the added Controls invite.
//! The game has already rendered its 40x40 GOS cursor into the source
//! frame. Recompose its original alpha against the late GDI decoration.
//! Never draw a second cursor, change OS visibility, or modify game data.
use std::{ffi::c_void,io::Read,ptr,sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
use crate::borderless_native_blt::Rect;
type H=*mut c_void;
const SIDE:usize=40;
#[cfg(test)]
const ROW:usize=SIDE*4;
const PIXELS:usize=SIDE*SIDE*4;
const SEARCH:i32=4;
const CAP:usize=SIDE+2*SEARCH as usize;
const MAX_PNG:usize=16384;
static SPRITES:OnceLock<Option<[Vec<u8>;2]>>=OnceLock::new();
static MATCH_LOG:AtomicBool=AtomicBool::new(false);
static MISS_LOG:AtomicBool=AtomicBool::new(false);
static ACTIVE_LOG:AtomicBool=AtomicBool::new(false);

fn paeth(a:u8,b:u8,c:u8)->u8{
    let (a,b,c)=(i32::from(a),i32::from(b),i32::from(c));
    let p=a+b-c;
    let (da,db,dc)=((p-a).abs(),(p-b).abs(),(p-c).abs());
    if da<=db&&da<=dc{a as u8}else if db<=dc{b as u8}else{c as u8}
}
fn unfilter_rgba(raw:&[u8],w:usize,h:usize)->Option<Vec<u8>>{
    let row=w.checked_mul(4)?;
    if raw.len()!=h.checked_mul(row.checked_add(1)?)?{return None;}
    let mut out=vec![0u8;row.checked_mul(h)?];
    for y in 0..h{
        let filter=raw[y*(row+1)];
        if filter>4{return None;}
        for x in 0..row{
            let i=y*row+x;
            let a=if x>=4{out[i-4]}else{0};
            let b=if y>0{out[i-row]}else{0};
            let c=if y>0&&x>=4{out[i-row-4]}else{0};
            let predictor=match filter{0=>0,1=>a,2=>b,3=>((u16::from(a)+u16::from(b))/2) as u8,_=>paeth(a,b,c)};
            out[i]=raw[y*(row+1)+1+x].wrapping_add(predictor);
        }
    }
    Some(out)
}
#[cfg(test)]
fn unfilter(raw:&[u8])->Option<Vec<u8>>{unfilter_rgba(raw,SIDE,SIDE)}
// Bounded decoder for authenticated 8-bit, noninterlaced RGBA assets.
// Only exact expected dimensions are accepted.
pub(crate) fn decode_rgba(p:&[u8],w:usize,h:usize,max_png:usize)->Option<Vec<u8>>{
    if w==0||h==0||w>512||h>512||p.len()>max_png||p.get(..8)?!=b"\x89PNG\r\n\x1a\n"{return None;}
    let mut pos=8usize;let mut compressed=Vec::new();let mut header=false;let mut end=false;
    while pos<p.len(){
        let n=u32::from_be_bytes(p.get(pos..pos.checked_add(4)?)?.try_into().ok()?) as usize;
        let kind=p.get(pos+4..pos+8)?;
        let start=pos.checked_add(8)?;let finish=start.checked_add(n)?;
        let data=p.get(start..finish)?;
        pos=finish.checked_add(4)?;
        if pos>p.len(){return None;}
        match kind{
            b"IHDR" if !header&&compressed.is_empty()=>{
                if data.len()!=13||data[..4]!=(w as u32).to_be_bytes()||data[4..8]!=(h as u32).to_be_bytes()||data[8..]!=[8,6,0,0,0]{return None;}
                header=true;
            }
            b"IDAT" if header=>{if compressed.len().checked_add(n)?>max_png{return None;}compressed.extend_from_slice(data);}
            b"IEND" if header&&n==0=>{end=true;break;}
            _ if header&&kind[0]&0x20!=0=>{}, // bounded ancillary chunk
            _=>return None,
        }
    }
    if !end||pos!=p.len()||compressed.is_empty(){return None;}
    let mut raw=Vec::new();
    flate2::read::ZlibDecoder::new(compressed.as_slice())
        .take((h*(w*4+1)+1) as u64).read_to_end(&mut raw).ok()?;
    unfilter_rgba(&raw,w,h)
}
fn decode(p:&[u8])->Option<Vec<u8>>{
    let rgba=decode_rgba(p,SIDE,SIDE,MAX_PNG)?;
    let opaque=rgba.chunks_exact(4).filter(|p|p[3]==255).count();
    let transparent=rgba.chunks_exact(4).filter(|p|p[3]==0).count();
    (opaque>=200&&transparent>=200).then_some(rgba)
}
fn sprites()->Option<&'static [Vec<u8>;2]>{
    SPRITES.get_or_init(||{
        let loaded=crate::gos_video_lock::read_original_cursor_pair().ok().and_then(|[a,b]|Some([decode(&a)?,decode(&b)?]));
        if crate::cfg().log_enabled{
            crate::log(if loaded.is_some(){"MENU-CURSOR-LAYER: authenticated installed 40x40 passive/active GOS cursor pair"}
                else{"MENU-CURSOR-LAYER: native cursor artwork unavailable; original frame retained without cursor clip"});
        }
        loaded
    }).as_ref()
}
#[repr(C)]struct BitmapInfo{size:u32,width:i32,height:i32,planes:u16,bits:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
fn info()->BitmapInfo{BitmapInfo{size:40,width:CAP as i32,height:-(CAP as i32),planes:1,bits:32,compression:0,image_size:(CAP*CAP*4) as u32,xppm:0,yppm:0,used:0,important:0}}
#[link(name="gdi32")]
extern "system"{
    fn CreateCompatibleDC(dc:H)->H;
    fn DeleteDC(dc:H)->i32;
    fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:u32,bits:*mut H,section:H,offset:u32)->H;
    fn SelectObject(dc:H,obj:H)->H;
    fn DeleteObject(obj:H)->i32;
    fn GdiFlush()->i32;
    fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;
    fn SaveDC(dc:H)->i32;
    fn RestoreDC(dc:H,saved:i32)->i32;
    fn ExcludeClipRect(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;
    fn StretchDIBits(dc:H,x:i32,y:i32,w:i32,h:i32,sx:i32,sy:i32,sw:i32,sh:i32,bits:*const c_void,info:*const BitmapInfo,usage:u32,rop:u32)->i32;
}
unsafe fn capture(dc:H,x:i32,y:i32)->Option<Vec<u8>>{
    let mem=CreateCompatibleDC(dc);
    if mem.is_null(){return None;}
    let mut bits:H=ptr::null_mut();
    let dib=CreateDIBSection(mem,&info(),0,&mut bits,ptr::null_mut(),0);
    if dib.is_null()||bits.is_null(){if !dib.is_null(){DeleteObject(dib);}DeleteDC(mem);return None;}
    let old=SelectObject(mem,dib);
    if old.is_null()||old as isize == -1{DeleteObject(dib);DeleteDC(mem);return None;}
    let ok=BitBlt(mem,0,0,CAP as i32,CAP as i32,dc,x,y,0x00cc0020)!=0&&GdiFlush()!=0;
    let pixels=if ok{Some(std::slice::from_raw_parts(bits.cast::<u8>(),CAP*CAP*4).to_vec())}else{None};
    SelectObject(mem,old);DeleteObject(dib);DeleteDC(mem);
    pixels
}
// Find the existing native cursor in the small logical capture. Compare
// only fully opaque texels (RGB565 conversion tolerated). Both cursor
// states are tested; the current native state is preserved, not inferred
// from whether the added button happens to be hovered.
fn match_sprite(frame:&[u8],sprites:&[Vec<u8>;2])->Option<(usize,usize,usize)>{
    if frame.len()!=CAP*CAP*4{return None;}
    let mut best:Option<(u32,usize,usize,usize)>=None;
    for (index,sprite) in sprites.iter().enumerate(){
        if sprite.len()!=PIXELS{continue;}
        let samples:Vec<_>=(0..SIDE).step_by(2).flat_map(|y|(0..SIDE).step_by(2).map(move|x|(x,y)))
            .filter(|&(x,y)|sprite[(y*SIDE+x)*4+3]==255).collect();
        if samples.len()<80{continue;}
        for dy in 0..=2*SEARCH as usize{for dx in 0..=2*SEARCH as usize{
            let mut error=0u32;
            for &(x,y) in &samples{
                let s=(y*SIDE+x)*4;let d=((y+dy)*CAP+x+dx)*4;
                for c in 0..3{error+=u32::from(sprite[s+c].abs_diff(frame[d+2-c]));}
            }
            let score=error*100/(samples.len() as u32*3);
            if best.is_none_or(|b|score<b.0){best=Some((score,index,dx,dy));}
        }}
    }
    // Fail open if the native sprite is not recognizable, for example
    // on a nonstandard driver. Do not cut an arbitrary hole in the button.
    best.filter(|b|b.0<=3000).map(|(_,i,x,y)|(i,x,y))
}
// One logical pixel of tolerance for filtered texture edges. Only the
// existing sprite silhouette is protected, never its entire bounding box.
fn protected(sprite:&[u8],x:i32,y:i32)->bool{
    (-1..=1).any(|dy|(-1..=1).any(|dx|{
        let (x,y)=(x+dx,y+dy);
        (0..SIDE as i32).contains(&x)&&(0..SIDE as i32).contains(&y)&&
            sprite[((y as usize)*SIDE+x as usize)*4+3]>=16
    }))
}
fn overlaps(x:i32,y:i32,plaque:Rect)->bool{
    x-SEARCH<plaque.right&&y-SEARCH<plaque.bottom&&
        x+SIDE as i32+SEARCH>plaque.left&&y+SIDE as i32+SEARCH>plaque.top
}
pub struct CursorPatch{
    left:i32,top:i32,dx:usize,dy:usize,index:usize,
    sprite:&'static [u8],active:&'static [u8],before:Vec<u8>,
}
pub unsafe fn prepare(dc:H,x:i32,y:i32,plaque:Rect)->Option<CursorPatch>{
    if dc.is_null()||!overlaps(x,y,plaque){return None;}
    let (left,top)=(x-SEARCH,y-SEARCH);
    if left<0||top<0||left+CAP as i32>800||top+CAP as i32>600{return None;}
    let sprites=sprites()?;
    let before=capture(dc,left,top)?;
    let Some((index,dx,dy))=match_sprite(&before,sprites)else{
        if crate::cfg().log_enabled&&!MISS_LOG.swap(true,Ordering::AcqRel){
            crate::log("MENU-CURSOR-LAYER: native cursor match not confirmed; no alpha repair applied");
        }
        return None;
    };
    Some(CursorPatch{left,top,dx,dy,index,sprite:&sprites[index],active:&sprites[1],before})
}
// Existing frame N = cursor over background. After the button draw,
// P = button over N. Move the cursor in front of that same button:
// result = (1-s)*P + s*(1-a)*N + s*a*C,
// where s is cursor alpha, a is button alpha, C is cursor RGB.
// For fully opaque cursor texels use the actual native RGB readback.
// No inverse alpha division (unstable on near-opaque texels).
fn recompose_channel(before:u8,after:u8,source:u8,s:u8,a:u8)->u8{
    if s==0||a==0{return after;}
    let (s,a)=(u32::from(s),u32::from(a));
    let source=if s==255{before}else{source};
    let n=(255-s)*255*u32::from(after)
        +s*(255-a)*u32::from(before)+s*a*u32::from(source);
    ((n+32512)/65025) as u8
}
fn recompose(before:&[u8],after:&mut [u8],sprite:&[u8],dx:usize,dy:usize,coverage:impl Fn(usize,usize)->u8)->bool{
    if before.len()!=CAP*CAP*4||after.len()!=before.len()||sprite.len()!=PIXELS||
        dx>CAP-SIDE||dy>CAP-SIDE{return false;}
    let mut changed=false;
    for y in 0..SIDE{for x in 0..SIDE{
        let at=(y*SIDE+x)*4;
        let s=sprite[at+3];
        if s==0{continue;}
        let (px,py)=(x+dx,y+dy);
        let a=coverage(px,py);
        if a==0{continue;}
        let out=(py*CAP+px)*4;
        for channel in 0..3{
            let value=recompose_channel(before[out+channel],after[out+channel],sprite[at+2-channel],s,a);
            changed|=value!=after[out+channel];
            after[out+channel]=value;
        }
    }}
    changed
}
// Both original sprites have the exact same alpha plane in the inspected
// retail archive. Verify this again at runtime before replacing any color.
fn same_alpha(a:&[u8],b:&[u8])->bool{
    a.len()==PIXELS&&b.len()==PIXELS&&
        a.chunks_exact(4).zip(b.chunks_exact(4)).all(|(a,b)|a[3]==b[3])
}
// Recolor the existing composite by the premultiplied RGB difference.
// This changes the entire visible cursor (also the part beyond the button),
// without double-blending its edge or disturbing the background. The native
// RGB565 readback is retained for texels whose original colors are identical.
fn recolor(frame:&mut [u8],from:&[u8],to:&[u8],dx:usize,dy:usize)->bool{
    if frame.len()!=CAP*CAP*4||dx>CAP-SIDE||dy>CAP-SIDE||!same_alpha(from,to){return false;}
    let mut changed=false;
    for y in 0..SIDE{for x in 0..SIDE{
        let at=(y*SIDE+x)*4;
        let s=i32::from(from[at+3]);
        if s==0{continue;}
        let out=((y+dy)*CAP+x+dx)*4;
        for channel in 0..3{
            let k=at+2-channel;
            let delta=(i32::from(to[k])-i32::from(from[k]))*s;
            let shift=if delta>=0{(delta+127)/255}else{(delta-127)/255};
            let value=(i32::from(frame[out+channel])+shift).clamp(0,255) as u8;
            changed|=value!=frame[out+channel];
            frame[out+channel]=value;
        }
    }}
    changed
}
impl CursorPatch{
    // The vector fallback has no authenticated alpha plane. Retain the
    // old conservative clip only for that exceptional path.
    pub unsafe fn clip_fallback(&self,dc:H){
        let (sx,sy)=(self.left+self.dx as i32,self.top+self.dy as i32);
        let saved=SaveDC(dc);if saved==0{return;}
        for yy in -1..=SIDE as i32{
            let mut xx=-1;
            while xx<=SIDE as i32{
                if !protected(self.sprite,xx,yy){xx+=1;continue;}
                let start=xx;
                while xx<=SIDE as i32&&protected(self.sprite,xx,yy){xx+=1;}
                if ExcludeClipRect(dc,sx+start,sy+yy,sx+xx,sy+yy+1)==0{
                    RestoreDC(dc,saved);return;
                }
            }
        }
        // Outer caller restores the saved clip.
    }
    pub unsafe fn finish(self,dc:H,hovered:bool){
        let Some(mut after)=capture(dc,self.left,self.top)else{return;};
        let changed=recompose(&self.before,&mut after,self.sprite,self.dx,self.dy,|x,y|
            crate::menu_controls_art::decoration_alpha(self.left+x as i32,self.top+y as i32));
        // GameOS does not know about the added button. Promote its passive
        // cursor to the authentic active sprite only on the same hit region
        // used for the hovered label. Leave native active cursors untouched.
        let promoted=hovered&&self.index==0&&recolor(&mut after,self.sprite,self.active,self.dx,self.dy);
        if !changed&&!promoted{return;}
        let result=StretchDIBits(dc,self.left,self.top,CAP as i32,CAP as i32,
            0,0,CAP as i32,CAP as i32,after.as_ptr().cast(),&info(),0,0x00cc0020);
        if result>0&&crate::cfg().log_enabled{
            if !MATCH_LOG.swap(true,Ordering::AcqRel){
                crate::log(&format!("MENU-CURSOR-LAYER: native cursor alpha recomposed over finished invite state={} delta=({},{})",
                    if self.index==0{"passive"}else{"active"},self.dx as i32-SEARCH,self.dy as i32-SEARCH));
            }
            if promoted&&!ACTIVE_LOG.swap(true,Ordering::AcqRel){
                crate::log("MENU-CURSOR-LAYER: original active red cursor applied on gamepad button hover; identical alpha verified");
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn png_filters_restore_original_rows(){
        let original:Vec<u8>=(0..PIXELS).map(|i|(i.wrapping_mul(37).wrapping_add(i/ROW*13)) as u8).collect();
        let mut raw=vec![0u8;SIDE*(ROW+1)];
        for y in 0..SIDE{
            let filter=(y%5) as u8;raw[y*(ROW+1)]=filter;
            for x in 0..ROW{
                let i=y*ROW+x;
                let a=if x>=4{original[i-4]}else{0};
                let b=if y>0{original[i-ROW]}else{0};
                let c=if y>0&&x>=4{original[i-ROW-4]}else{0};
                let pred=match filter{0=>0,1=>a,2=>b,3=>((u16::from(a)+u16::from(b))/2) as u8,_=>paeth(a,b,c)};
                raw[y*(ROW+1)+1+x]=original[i].wrapping_sub(pred);
            }
        }
        assert_eq!(unfilter(&raw),Some(original));
        raw[0]=5;assert!(unfilter(&raw).is_none());
        assert!(decode(b"not a PNG").is_none());
    }
    #[test]fn alpha_recomposition_matches_correct_layer_order(){
        let blend=|fg:u8,bg:u8,a:u8|->u8{
            ((u32::from(fg)*u32::from(a)+u32::from(bg)*(255-u32::from(a))+127)/255) as u8
        };
        for s in [0,1,6,22,34,128,210,235,254,255]{
            for a in [0,1,64,128,191,254,255]{
                for (cursor,background,button) in [(240,10,150),(12,220,70),(100,30,255)]{
                    let before=blend(cursor,background,s);
                    let after=blend(button,before,a);
                    let expected=blend(cursor,blend(button,background,a),s);
                    assert!(recompose_channel(before,after,cursor,s,a).abs_diff(expected)<=1);
                }
            }
        }
        assert_eq!(recompose_channel(91,177,89,255,255),91);
        assert_eq!(recompose_channel(91,177,89,0,255),177);
        assert_eq!(recompose_channel(91,177,89,255,0),177);
    }
    #[test]fn repair_touches_only_sprite_and_button_intersection(){
        let before=vec![40u8;CAP*CAP*4];let mut after=vec![180u8;CAP*CAP*4];
        let mut sprite=vec![0u8;PIXELS];
        sprite[..4].copy_from_slice(&[200,100,20,128]);
        sprite[4..8].copy_from_slice(&[200,100,20,255]);
        assert!(recompose(&before,&mut after,&sprite,3,2,|x,y|if (x,y)==(3,2){255}else{0}));
        let at=(2*CAP+3)*4;
        assert_eq!(&after[at..at+4],&[100,140,190,180]);
        assert!(after.iter().enumerate().all(|(i,&v)| (at..at+3).contains(&i)||v==180));
    }
    #[test]fn active_color_delta_preserves_transparency_and_background(){
        let mut a=vec![0u8;PIXELS];let mut b=a.clone();
        a[..4].copy_from_slice(&[200,140,20,255]);
        b[..4].copy_from_slice(&[220,20,10,255]);
        a[4..8].copy_from_slice(&[200,140,20,128]);
        b[4..8].copy_from_slice(&[220,20,10,128]);
        b[8..12].copy_from_slice(&[255,0,0,0]);
        let mut frame=vec![80;CAP*CAP*4];
        let at=(2*CAP+3)*4;
        frame[at..at+4].copy_from_slice(&[20,140,200,0]);
        frame[at+4..at+8].copy_from_slice(&[50,110,140,0]);
        assert!(same_alpha(&a,&b));
        assert!(recolor(&mut frame,&a,&b,3,2));
        assert_eq!(&frame[at..at+8],&[10,20,220,0,45,50,150,0]);
        assert_eq!(&frame[at+8..at+12],&[80;4]);
        let saved=frame.clone();b[3]=254;
        assert!(!recolor(&mut frame,&a,&b,3,2));assert_eq!(frame,saved);
        assert!(!recolor(&mut frame,&a,&a,3,2));assert_eq!(frame,saved);
    }
    #[test]fn matches_only_existing_sprite_and_preserves_shape(){
        let mut a=vec![0u8;PIXELS];
        for y in 0..24{for x in 0..24{
            let i=(y*SIDE+x)*4;
            a[i..i+4].copy_from_slice(&[(x*9) as u8,(y*8) as u8,190,255]);
        }}
        let mut b=a.clone();
        for p in b.chunks_exact_mut(4){if p[3]==255{p[2]=30;}}
        let sprites=[a,b];
        let mut frame=vec![0u8;CAP*CAP*4];
        for y in 0..24{for x in 0..24{
            let s=(y*SIDE+x)*4;let d=((y+2)*CAP+x+5)*4;
            for c in 0..3{frame[d+c]=sprites[1][s+2-c];}
        }}
        assert_eq!(match_sprite(&frame,&sprites),Some((1,5,2)));
        frame.fill(0);assert!(match_sprite(&frame,&sprites).is_none());
        assert!(protected(&sprites[0],23,23));assert!(protected(&sprites[0],24,24));
        assert!(!protected(&sprites[0],26,26));assert!(!protected(&sprites[0],39,39));
        use crate::menu_controls_panel::{INVITE_LEFT,INVITE_TOP,INVITE_RIGHT,INVITE_BOTTOM};
        let plaque=Rect{left:INVITE_LEFT,top:INVITE_TOP,right:INVITE_RIGHT,bottom:INVITE_BOTTOM};
        assert!(overlaps(110,240,plaque));assert!(overlaps(222,275,plaque));
        assert!(!overlaps(450,534,plaque));assert!(!overlaps(222,300,plaque));
    }
}
