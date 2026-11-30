//! Preserve the original software cursor through the added Controls invite.
//! The game has already rendered its 40x40 GOS cursor into the source
//! frame. Exclude its verified silhouette from our late GDI decoration.
//! Never draw another cursor, change OS visibility, or modify game data.
use std::{ffi::c_void,io::Read,ptr,sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
use crate::borderless_native_blt::Rect;
type H=*mut c_void;
const SIDE:usize=40;
const ROW:usize=SIDE*4;
const PIXELS:usize=SIDE*SIDE*4;
const SEARCH:i32=4;
const CAP:usize=SIDE+2*SEARCH as usize;
const MAX_PNG:usize=16384;
static SPRITES:OnceLock<Option<[Vec<u8>;2]>>=OnceLock::new();
static MATCH_LOG:AtomicBool=AtomicBool::new(false);
static MISS_LOG:AtomicBool=AtomicBool::new(false);

fn paeth(a:u8,b:u8,c:u8)->u8{
    let (a,b,c)=(i32::from(a),i32::from(b),i32::from(c));
    let p=a+b-c;
    let (da,db,dc)=((p-a).abs(),(p-b).abs(),(p-c).abs());
    if da<=db&&da<=dc{a as u8}else if db<=dc{b as u8}else{c as u8}
}
fn unfilter(raw:&[u8])->Option<Vec<u8>>{
    if raw.len()!=SIDE*(ROW+1){return None;}
    let mut out=vec![0u8;PIXELS];
    for y in 0..SIDE{
        let filter=raw[y*(ROW+1)];
        if filter>4{return None;}
        for x in 0..ROW{
            let i=y*ROW+x;
            let a=if x>=4{out[i-4]}else{0};
            let b=if y>0{out[i-ROW]}else{0};
            let c=if y>0&&x>=4{out[i-ROW-4]}else{0};
            let predictor=match filter{0=>0,1=>a,2=>b,3=>((u16::from(a)+u16::from(b))/2) as u8,_=>paeth(a,b,c)};
            out[i]=raw[y*(ROW+1)+1+x].wrapping_add(predictor);
        }
    }
    Some(out)
}
// Fixed, bounded decoder for the two authenticated 8-bit, noninterlaced
// RGBA cursor PNGs only. The enclosing ROF SHA-256 authenticates chunks.
fn decode(p:&[u8])->Option<Vec<u8>>{
    if p.len()>MAX_PNG||p.get(..8)?!=b"\x89PNG\r\n\x1a\n"{return None;}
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
                if data!=[0,0,0,40,0,0,0,40,8,6,0,0,0]{return None;}
                header=true;
            }
            b"IDAT" if header=>{if compressed.len().checked_add(n)?>MAX_PNG{return None;}compressed.extend_from_slice(data);}
            b"IEND" if header&&n==0=>{end=true;break;}
            _ if header&&kind[0]&0x20!=0=>{}, // bounded ancillary chunk
            _=>return None,
        }
    }
    if !end||pos!=p.len()||compressed.is_empty(){return None;}
    let mut raw=Vec::new();
    flate2::read::ZlibDecoder::new(compressed.as_slice())
        .take((SIDE*(ROW+1)+1) as u64).read_to_end(&mut raw).ok()?;
    let rgba=unfilter(&raw)?;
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
pub unsafe fn protect(dc:H,x:i32,y:i32,plaque:Rect){
    if dc.is_null()||!overlaps(x,y,plaque){return;}
    let (left,top)=(x-SEARCH,y-SEARCH);
    if left<0||top<0||left+CAP as i32>800||top+CAP as i32>600{return;}
    let Some(sprites)=sprites()else{return;};
    let Some(frame)=capture(dc,left,top)else{return;};
    let Some((i,dx,dy))=match_sprite(&frame,sprites)else{
        if crate::cfg().log_enabled&&!MISS_LOG.swap(true,Ordering::AcqRel){
            crate::log("MENU-CURSOR-LAYER: native cursor match not confirmed; no clip applied");
        }
        return;
    };
    let (sx,sy)=(left+dx as i32,top+dy as i32);
    let sprite=&sprites[i];
    let saved=SaveDC(dc);if saved==0{return;}
    for yy in -1..=SIDE as i32{
        let mut xx=-1;
        while xx<=SIDE as i32{
            if !protected(sprite,xx,yy){xx+=1;continue;}
            let start=xx;
            while xx<=SIDE as i32&&protected(sprite,xx,yy){xx+=1;}
            if ExcludeClipRect(dc,sx+start,sy+yy,sx+xx,sy+yy+1)==0{
                RestoreDC(dc,saved);return;
            }
        }
    }
    // Caller owns the outer SaveDC/RestoreDC, which discards this layer.
    if crate::cfg().log_enabled&&!MATCH_LOG.swap(true,Ordering::AcqRel){
        crate::log(&format!("MENU-CURSOR-LAYER: existing native GOS cursor pixels preserved above invite state={} delta=({},{})",if i==0{"passive"}else{"active"},sx-x,sy-y));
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
        let plaque=Rect{left:300,top:516,right:606,bottom:552};
        assert!(overlaps(280,493,plaque));assert!(overlaps(450,530,plaque));
        assert!(!overlaps(650,530,plaque));assert!(!overlaps(450,400,plaque));
    }
}
