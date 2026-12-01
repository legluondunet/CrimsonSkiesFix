//! Textured controller artwork, bounded and authenticated. Prefer the
//! exact checked-in asset embedded by the build. The unsigned launcher
//! overlay remains a compatibility path for migration/test candidates.
//! No game asset, font, or new dependency.
use std::{collections::VecDeque,ffi::c_void,io::{Read,Seek,SeekFrom},ptr,sync::{Mutex,OnceLock,atomic::{AtomicBool,AtomicU32,Ordering}}};
use crate::borderless_native_blt::Rect;
type H=*mut c_void;
const PACK_SHA:&str="04d9d242b0bb6b0f4de14b39adb37e368deb24351649ede2745490830e154aba";
const PACK_LEN:usize=1824417;
const W:usize=1600;
const HGT:usize=1200;
const ART_H:usize=840;
const ART_Y:usize=360;
const RAW:usize=W*ART_H*4;
const FRAME_BYTES:usize=W*HGT*4;
const NATIVE_BYTES:usize=800*600*4;
const MAGIC:&[u8;8]=b"CSFART14";
const END:&[u8;8]=b"CSFEND14";
static PACK:OnceLock<Option<Vec<u8>>>=OnceLock::new();
static CACHE:OnceLock<Mutex<Option<Art>>>=OnceLock::new();
static HD_LOG:AtomicBool=AtomicBool::new(false);
static LOW_LOG:AtomicBool=AtomicBool::new(false);
static GENERATION:AtomicU32=AtomicU32::new(1);
struct Art{family:u8,lang:u8,generation:u32,pixels:Vec<u8>}
pub fn invalidate(){GENERATION.fetch_add(1,Ordering::AcqRel);}
fn le32(s:&[u8])->Option<u32>{Some(u32::from_le_bytes(s.try_into().ok()?))}
fn ranges(p:&[u8])->Option<[(usize,usize);3]>{
    if p.get(..8)?!=MAGIC||le32(p.get(8..12)?)?!=W as u32||
        le32(p.get(12..16)?)?!=ART_H as u32||le32(p.get(16..20)?)?!=3{return None;}
    let mut pos=20usize;let mut r=[(0,0);3];
    for out in &mut r{
        let start=pos.checked_add(4)?;
        let len=le32(p.get(pos..start)?)? as usize;
        if len==0||len>RAW{return None;}
        let end=start.checked_add(len)?;
        p.get(start..end)?;
        *out=(start,end);pos=end;
    }
    (pos==p.len()).then_some(r)
}
fn authenticated_pack(p:&[u8])->bool{
    p.len()==PACK_LEN&&ranges(p).is_some()&&crate::exe_gate::sha256(p)==PACK_SHA
}
fn load_overlay()->Option<Vec<u8>>{
    let path=std::env::var_os("CRIMSONSKIESFIX_ART_LAUNCHER")?;
    let mut f=std::fs::File::open(path).ok()?;
    let meta=f.metadata().ok()?;
    if !meta.is_file()||meta.len()<(PACK_LEN+16) as u64||meta.len()>64*1024*1024{return None;}
    f.seek(SeekFrom::End(-16)).ok()?;
    let mut tail=[0u8;16];f.read_exact(&mut tail).ok()?;
    if &tail[..8]!=END||u64::from_le_bytes(tail[8..].try_into().ok()?)!=PACK_LEN as u64{return None;}
    f.seek(SeekFrom::End(-((PACK_LEN+16) as i64))).ok()?;
    let mut p=vec![0u8;PACK_LEN];f.read_exact(&mut p).ok()?;
    if !authenticated_pack(&p){return None;}
    Some(p)
}
fn pack()->Option<&'static [u8]>{
    PACK.get_or_init(||{
        #[cfg(crimson_controls_embedded)]
        {
            let p=include_bytes!("../assets/controls/controls-art.pack");
            if authenticated_pack(p){
                crate::log("MENU-CONTROLS-ART: authenticated embedded 1600x840 artwork loaded");
                return Some(p.to_vec());
            }
            crate::log("MENU-CONTROLS-ART: invalid embedded artwork; checking migration overlay");
        }
        let p=load_overlay();
        crate::log(if p.is_some(){"MENU-CONTROLS-ART: authenticated generated 1600x840 controller and native decoration artwork loaded (migration overlay)"}else{"MENU-CONTROLS-ART: no authenticated artwork; prior generic/vector fallback retained"});
        p
    }).as_deref()
}
pub fn available()->bool{pack().is_some()}
fn unpack(p:&[u8],family:u8)->Option<Vec<u8>>{
    let r=ranges(p)?;
    let (a,b)=*r.get(match family{2=>0,3=>1,4=>2,_=>return None})?;
    let mut data=Vec::with_capacity(RAW);
    flate2::read::ZlibDecoder::new(p.get(a..b)?).take((RAW+1) as u64).read_to_end(&mut data).ok()?;
    (data.len()==RAW).then_some(data)
}
#[repr(C)]struct BitmapInfo{size:u32,width:i32,height:i32,planes:u16,bits:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
fn info_for(w:usize,h:usize)->BitmapInfo{BitmapInfo{size:40,width:w as i32,height:-(h as i32),planes:1,bits:32,compression:0,image_size:(w*h*4) as u32,xppm:0,yppm:0,used:0,important:0}}
fn info()->BitmapInfo{info_for(W,HGT)}
#[repr(C)]struct Size{cx:i32,cy:i32}
#[repr(C)]#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct Point{x:i32,y:i32}
#[link(name="gdi32")]
extern "system"{
    fn CreateCompatibleDC(dc:H)->H;
    fn DeleteDC(dc:H)->i32;
    fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:u32,bits:*mut H,section:H,offset:u32)->H;
    fn SelectObject(dc:H,obj:H)->H;
    fn DeleteObject(obj:H)->i32;
    fn CreateFontW(height:i32,width:i32,escapement:i32,orientation:i32,weight:i32,italic:u32,underline:u32,strikeout:u32,charset:u32,out_precision:u32,clip_precision:u32,quality:u32,pitch_and_family:u32,face:*const u16)->H;
    fn SetBkMode(dc:H,mode:i32)->i32;
    fn SetTextColor(dc:H,c:u32)->u32;
    fn GetTextExtentPoint32W(dc:H,t:*const u16,len:i32,size:*mut Size)->i32;
    fn CreatePen(style:i32,width:i32,color:u32)->H;
    fn Polyline(dc:H,points:*const Point,count:i32)->i32;
    fn CreateSolidBrush(color:u32)->H;
    fn Ellipse(dc:H,left:i32,top:i32,right:i32,bottom:i32)->i32;
    fn GdiFlush()->i32;
    fn SaveDC(dc:H)->i32;
    fn RestoreDC(dc:H,saved:i32)->i32;
    fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;
    fn SetStretchBltMode(dc:H,mode:i32)->i32;

    fn StretchDIBits(dc:H,x:i32,y:i32,w:i32,h:i32,sx:i32,sy:i32,sw:i32,sh:i32,bits:*const c_void,info:*const BitmapInfo,usage:u32,rop:u32)->i32;
}
// BLENDFUNCTION is four BYTEs passed by value (packed little-endian).
#[link(name="msimg32")]
extern "system"{
    fn AlphaBlend(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,sw:i32,sh:i32,blend:u32)->i32;
}
#[link(name="user32")]
extern "system"{fn DrawTextW(dc:H,text:*const u16,count:i32,rect:*mut Rect,flags:u32)->i32;}
fn rect(l:i32,t:i32,r:i32,b:i32)->Rect{Rect{left:l,top:t,right:r,bottom:b}}
fn scaled(r:Rect)->Rect{rect(r.left*2,r.top*2+ART_Y as i32,r.right*2,r.bottom*2+ART_Y as i32)}
const GOLD:u32=0x009de1ff;
const LIGHT:u32=0x00c5e8ff;
const SHADOW:u32=0x00080a11;
fn tr<'a>(lang:u8,en:&'a str,fr:&'a str,de:&'a str)->&'a str{match lang{2=>fr,3=>de,_=>en}}
unsafe fn text_fit(dc:H,logical:Rect,t:&str,max:i32,center:bool,color:u32,bold:bool)->Option<i32>{
    let r=scaled(logical);
    let s:Vec<u16>=t.encode_utf16().collect();
    let face:Vec<u16>=if bold{"Arial Narrow"}else{"Arial"}.encode_utf16().chain([0]).collect();
    for px in (9..=max).rev(){
        let font=CreateFontW(-px*2,0,0,0,if bold{700}else{400},0,0,0,1,0,0,4,0,face.as_ptr());
        if font.is_null(){return None;}
        let old=SelectObject(dc,font);
        if old.is_null()||old as isize == -1{DeleteObject(font);return None;}
        let mut size=Size{cx:0,cy:0};
        let fits=GetTextExtentPoint32W(dc,s.as_ptr(),s.len() as i32,&mut size)!=0
            &&size.cx<=r.right-r.left-4&&size.cy<=r.bottom-r.top;
        let mut ok=false;
        if fits{
            let flags=0x20|0x4|0x800|if center{1}else{0};
            SetBkMode(dc,1);
            let mut shadow=rect(r.left+2,r.top+2,r.right+2,r.bottom+2);
            SetTextColor(dc,SHADOW);
            let a=DrawTextW(dc,s.as_ptr(),s.len() as i32,&mut shadow,flags)>0;
            let mut dst=r;SetTextColor(dc,color);
            ok=a&&DrawTextW(dc,s.as_ptr(),s.len() as i32,&mut dst,flags)>0;
        }
        SelectObject(dc,old);DeleteObject(font);
        if fits{return ok.then_some(size.cx);}
    }
    None // never silently truncate a label
}
// The generated artwork contains no left leader pixels. Draw the entire
// two-segment leader with one Polyline per relief layer, never splice
// a GDI horizontal stroke onto a separately rasterized diagonal.
// Anchor coordinates are HD panel-local pixels from build_redesign.py.
const LEFT_XBOX:[(i32,i32);5]=[(618,256),(598,293),(609,367),(636,395),(693,472)];
const LEFT_SONY:[(i32,i32);5]=[(567,256),(565,291),(582,362),(655,477),(674,502)];
// Match the 22-logical-pixel inset of the frozen left badges.
const LEFT_SHIFT:i32=22;
const LEFT_TEXT_X:i32=80+LEFT_SHIFT;
const LEFT_ELBOW_HD:i32=480;
fn left_leader_bounds(width:i32)->Option<(i32,i32)>{
    if !(1..=254).contains(&width){return None;}
    let start=LEFT_TEXT_X*2+width+12;
    (start<LEFT_ELBOW_HD).then_some((start,LEFT_ELBOW_HD))
}
fn left_leader_points(family:u8,index:usize,width:i32)->Option<[Point;3]>{
    let (start,elbow)=left_leader_bounds(width)?;
    let row=*LEFT_ROWS.get(index)?;
    let (ax,ay)=*if family==3{LEFT_SONY.get(index)?}else{LEFT_XBOX.get(index)?};
    let y=(row+13)*2+ART_Y as i32;
    Some([Point{x:start,y},Point{x:elbow,y},Point{x:ax,y:ay+ART_Y as i32}])
}
unsafe fn draw_left_leader(dc:H,family:u8,index:usize,width:i32)->bool{
    let Some(points)=left_leader_points(family,index,width)else{return false;};
    let mut ok=true;
    for (dy,weight,color) in [(2,6,0x00070f23),(0,4,0x003c7eae),(0,2,0x00a4e1fb)]{
        let pen=CreatePen(0,weight,color);
        if pen.is_null(){return false;}
        let old=SelectObject(dc,pen);
        if old.is_null()||old as isize == -1{DeleteObject(pen);return false;}
        let path=points.map(|p|Point{x:p.x,y:p.y+dy});
        ok&=Polyline(dc,path.as_ptr(),path.len() as i32)!=0;
        SelectObject(dc,old);DeleteObject(pen);
    }
    let p=points[2];
    let pen=CreatePen(0,2,0x000c2136);
    let brush=CreateSolidBrush(0x0042b0e3);
    if pen.is_null()||brush.is_null(){
        if !pen.is_null(){DeleteObject(pen);}if !brush.is_null(){DeleteObject(brush);}
        return false;
    }
    let old_pen=SelectObject(dc,pen);
    if old_pen.is_null()||old_pen as isize == -1{DeleteObject(pen);DeleteObject(brush);return false;}
    let old_brush=SelectObject(dc,brush);
    if old_brush.is_null()||old_brush as isize == -1{
        SelectObject(dc,old_pen);DeleteObject(pen);DeleteObject(brush);return false;
    }
    ok&=Ellipse(dc,p.x-7,p.y-7,p.x+8,p.y+8)!=0;
    SelectObject(dc,old_brush);SelectObject(dc,old_pen);DeleteObject(brush);DeleteObject(pen);
    let glint=CreateSolidBrush(0x00a7eaff);
    let glint_pen=CreatePen(0,1,0x00a7eaff);
    if glint.is_null()||glint_pen.is_null(){
        if !glint.is_null(){DeleteObject(glint);}if !glint_pen.is_null(){DeleteObject(glint_pen);}return false;
    }
    let op=SelectObject(dc,glint_pen);
    if op.is_null()||op as isize == -1{DeleteObject(glint);DeleteObject(glint_pen);return false;}
    let ob=SelectObject(dc,glint);
    if ob.is_null()||ob as isize == -1{SelectObject(dc,op);DeleteObject(glint);DeleteObject(glint_pen);return false;}
    ok&=Ellipse(dc,p.x-3,p.y-4,p.x+2,p.y+2)!=0;
    SelectObject(dc,ob);SelectObject(dc,op);DeleteObject(glint);DeleteObject(glint_pen);
    ok
}
// Text stays separate from the artwork, so the exact same layout and
// real SDL3 mapping are used in each supported language. The colored
// face-button symbols are included in the transparent artwork, not fonts.
// Same 42-pixel baseline rhythm for both columns, with extra space
// for the right column's three-line throttle explanation.
const LEFT_ROWS:[i32;5]=[84,126,168,210,252];
const RIGHT_ROWS:[i32;7]=[84,126,168,210,252,294,336];
unsafe fn lettering(dc:H,family:u8,lang:u8)->bool{
    let ps=family==3;
    let t=|e,f,d|tr(lang,e,f,d);
    let mut ok=true;
    let mut leaders_ok=true;
    let mut draw=|r,s:&str,n,c,col,bold|{
        let result=text_fit(dc,r,s,n,c,col,bold);
        ok&=result.is_some();
        result.unwrap_or(0)
    };
    draw(rect(283,20,517,51),t("GAMEPAD CONTROLS","COMMANDES - MANETTE","GAMEPAD-STEUERUNG"),22,true,GOLD,true);
    let pause=if ps{"Options"}else{"Start"};
    draw(rect(336,71,392,91),pause,13,true,LIGHT,true);
    draw(rect(400,71,450,91),"Pause",14,false,GOLD,true);
    let ls=("LS",t("Pitch / Roll","Tangage / roulis","Nicken / Rollen"),Some(t("Menu: cursor","Menu : curseur","Menü: Zeiger")));
    let l3=(if ps{"L3"}else{"LS↓"},t("Cycle rockets","Changer roquettes","Raketen wechseln"),None);
    let dp=("D-PAD",t("Menu cursor","Curseur menu","Menüzeiger"),None);
    let lt=(if ps{"L2"}else{"LT"},t("Fire rockets","Tir roquettes","Raketenfeuer"),None);
    let lb=(if ps{"L1"}else{"LB"},t("Previous enemy","Ennemi précédent","Voriger Gegner"),None);
    let left=if ps{[lt,lb,dp,ls,l3]}else{[lt,lb,ls,l3,dp]};
    for (index,(y,(head,action,menu))) in LEFT_ROWS.into_iter().zip(left).enumerate(){
        draw(rect(34+LEFT_SHIFT,y+3,72+LEFT_SHIFT,y+23),head,12,true,LIGHT,true);
        let width=if let Some(menu)=menu{
            let action_width=draw(rect(LEFT_TEXT_X,y-1,209+LEFT_SHIFT,y+16),action,14,false,GOLD,true);
            let menu_width=draw(rect(LEFT_TEXT_X,y+16,209+LEFT_SHIFT,y+31),menu,12,false,LIGHT,false);
            action_width.max(menu_width)
        }else{
            draw(rect(LEFT_TEXT_X,y+1,209+LEFT_SHIFT,y+26),action,14,false,GOLD,true)
        };
        leaders_ok&=draw_left_leader(dc,family,index,width);
    }
    let right=[
        (if ps{"R2"}else{"RT"},t("Fire guns","Tir mitrailleuses","MG-Feuer"),None),
        (if ps{"R1"}else{"RB"},t("Next enemy","Ennemi suivant","Nächster Gegner"),None),
        ("",t("Target attacker","Cibler l'attaquant","Angreifer wählen"),None),
        ("",t("Nitro","Nitro","Nitro"),Some(t("Menu: Back","Menu : Retour","Menü: Zurück"))),
        ("",t("Cycle guns","Changer d'arme","Waffen wechseln"),Some(t("Menu: Select","Menu : Valider","Menü: Auswählen"))),
        ("",t("Cycle views","Changer de vue","Ansicht wechseln"),None),
        ("RS",t("Yaw / Throttle","Lacet / gaz","Gieren / Gas"),None),
    ];
    for (i,(y,(head,action,menu))) in RIGHT_ROWS.into_iter().zip(right).enumerate(){
        if !head.is_empty(){draw(rect(593,y+3,629,y+23),head,12,true,LIGHT,true);}
        if let Some(menu)=menu{
            draw(rect(637,y-1,773,y+16),action,14,false,GOLD,true);
            draw(rect(637,y+16,773,y+31),menu,12,false,LIGHT,false);
        }else if i==6{
            draw(rect(637,y-1,773,y+16),action,14,false,GOLD,true);
            draw(rect(637,y+16,773,y+31),t("Up: increase","Haut : augmenter","Oben: mehr"),12,false,LIGHT,false);
            draw(rect(637,y+31,773,y+46),t("Down: decrease","Bas : réduire","Unten: weniger"),12,false,LIGHT,false);
        }else{
            draw(rect(637,y+1,773,y+26),action,14,false,GOLD,true);
        }
    }
    draw(rect(215,392,585,414),t("ESC / ENTER / SPACE OR BUTTON TO RETURN","ÉCHAP / ENTRÉE / ESPACE OU BOUTON","ESC / ENTER / LEERTASTE ODER TASTE"),13,true,GOLD,true);
    ok&&leaders_ok
}
// Read only the original 800x600 private scratch BEFORE drawing our
// modal. The resulting frame stays in memory; no game pixels are written
// to the launcher, source repository, screenshots, logs or disk.
unsafe fn capture_native(dc:H)->Option<Vec<u8>>{
    let mem=CreateCompatibleDC(dc);if mem.is_null(){return None;}
    let mut bits:H=ptr::null_mut();let dib=CreateDIBSection(mem,&info_for(800,600),0,&mut bits,ptr::null_mut(),0);
    if dib.is_null()||bits.is_null(){if !dib.is_null(){DeleteObject(dib);}DeleteDC(mem);return None;}
    let old=SelectObject(mem,dib);
    if old.is_null()||old as isize == -1{DeleteObject(dib);DeleteDC(mem);return None;}
    let ok=BitBlt(mem,0,0,800,600,dc,0,0,0x00cc0020)!=0&&GdiFlush()!=0;
    let out=if ok{Some(std::slice::from_raw_parts(bits.cast::<u8>(),NATIVE_BYTES).to_vec())}else{None};
    SelectObject(mem,old);DeleteObject(dib);DeleteDC(mem);
    let native=out?;
    // Reject a driver returning an empty/black staging read. The native
    // logo has many bright pixels and the verified background is red.
    let mut red=0;let mut light=0;
    for y in (16..200).step_by(4){for x in (8..792).step_by(4){
        let at=(y*800+x)*4;
        let (b,g,r)=(native[at],native[at+1],native[at+2]);
        if r>35&&u16::from(r)>u16::from(g)*2&&u16::from(r)>u16::from(b)*2{red+=1;}
        if r>140&&g>100&&b>55{light+=1;}
    }}
    (red>=50&&light>=50).then_some(native)
}
fn mix(a:u8,b:u8,weight:i32)->u8{
    ((i32::from(a)*(255-weight)+i32::from(b)*weight+127)/255) as u8
}
// Reflected two-dimensional sampling, with three independent phases and
// diagonal transforms. Unlike dev.11, no row is stretched across the screen.
fn mirror(v:i32,span:i32)->i32{
    let z=v.rem_euclid(2*span);z.min(2*span-z)
}
fn source(x0:i32,y0:i32,h:i32,u:i32,v:i32)->usize{
    (((y0+mirror(v,h))*800+x0+mirror(u,89))*4) as usize
}
fn native_sources(x:i32,y:i32)->[usize;3]{
    // All coordinates are within clean side margins x8..97, x702..791
    // and y270..557; never sample old controls, title or back arrow.
    let x=x/2;let y=y/2;
    [source(8,270,287,(81*x+20*y)/100,(85*y+39*x)/100),
     source(702,270,287,(67*x-29*y)/100+37,(71*y-29*x)/100+91),
     source(8,280,277,(141*x+25*y)/100+19,(129*y-48*x)/100+33)]
}
fn logo_safe(x:usize,y:usize)->bool{
    (132..670).contains(&x)&&(14..247).contains(&y)&&
        (y<214||(345..=463).contains(&x))
}
const NW:usize=800;const NH:usize=600;
fn dilate(mask:&[u8])->Vec<u8>{
    let mut out=vec![0;NW*NH];
    for y in 14..247{for x in 132..670{
        if !logo_safe(x,y){continue;}
        let i=y*NW+x;
        if [i,i-1,i+1,i-NW,i+NW].into_iter().any(|j|mask[j]!=0){out[i]=1;}
    }}
    out
}
fn logo_mask(native:&[u8])->Vec<u8>{
    let mut seed=vec![0u8;NW*NH];
    for y in 14..247{for x in 132..670{
        if !logo_safe(x,y){continue;}
        let i=y*NW+x;let (g,r)=(u16::from(native[i*4+1]),u16::from(native[i*4+2]));
        // The red background is excluded, while gold and ivory borders
        // seed the genuine title, wings and skull outline.
        // Preserve the red enamel and dark inner ring of the original
        // skull medallion. This ellipse stays inside the verified logo-safe
        // region and cannot include the native Controls tab.
        let dx=x as i32-403;let dy=y as i32-191;
        let disk=dx*dx*2601+dy*dy*2401<=2401*2601;
        if disk||(r>=80&&g>=55&&g*100>=r*43){seed[i]=1;}
    }}
    let mut mask=dilate(&seed);
    // Fill only enclosed interiors. Flood the exterior of the full
    // native frame, preserving red letters and the emblem inside gold rims.
    let mut seen=vec![false;NW*NH];let mut q=VecDeque::new();
    seen[0]=true;q.push_back(0usize);
    while let Some(i)=q.pop_front(){
        let x=i%NW;let y=i/NW;
        let mut push=|j:usize|{if !seen[j]&&mask[j]==0{seen[j]=true;q.push_back(j);}};
        if x>0{push(i-1);}if x+1<NW{push(i+1);}
        if y>0{push(i-NW);}if y+1<NH{push(i+NW);}
    }
    for y in 14..247{for x in 132..670{
        let i=y*NW+x;if logo_safe(x,y)&&!seen[i]{mask[i]=1;}
    }}
    mask=dilate(&mask);
    let mut alpha=vec![0u8;NW*NH];
    for y in 14..247{for x in 132..670{
        if !logo_safe(x,y){continue;}
        let mut sum=0u32;
        for dy in -1..=1{for dx in -1..=1{
            let i=(y as i32+dy) as usize*NW+(x as i32+dx) as usize;
            sum+=u32::from(mask[i])*if dx==0&&dy==0{4}else if dx==0||dy==0{2}else{1};
        }}
        alpha[y*NW+x]=(sum*255/16) as u8;
    }}
    alpha
}
fn logo_source(x:i32,y:i32)->Option<usize>{
    if x<176{return None;}
    let sx=(x-176)*50/78;let sy=y*50/78;
    if sx>=800||sy>=247||!logo_safe(sx as usize,sy as usize){return None;}
    Some((sy*800+sx) as usize)
}
fn compose(native:&[u8],art:&[u8])->Option<Vec<u8>>{
    if native.len()!=NATIVE_BYTES||art.len()!=RAW{return None;}
    let alpha=logo_mask(native);
    let mut out=vec![0u8;FRAME_BYTES];
    for y in 0..HGT{for x in 0..W{
        let at=(y*W+x)*4;
        let [a,b,d]=native_sources(x as i32,y as i32);
        let logo=logo_source(x as i32,y as i32);
        let overlay=if y>=ART_Y{Some(((y-ART_Y)*W+x)*4)}else{None};
        let dx=x as i32/2-400;let dy=y as i32/2-305;
        let vignette=1000-210*dx*dx/(400*400)-140*dy*dy/(305*305);
        // Fine deterministic film grain, without changing original logo pixels.
        let n=((x as u32).wrapping_mul(0x9e3779b1)^(y as u32).wrapping_mul(0x85ebca6b)).wrapping_mul(0xc2b2ae35);
        let grain=((n^(n>>15))%7) as i32-3;
        for c in 0..3{
            // Keep the genuine palette and texture but reduce contrast
            // and introduce a continuous, subtle warm-red base.
            let sampled=(43*i32::from(native[a+c])+39*i32::from(native[b+c])+18*i32::from(native[d+c]))/100;
            let v=(sampled*76/100+[5,4,37][c])*vignette/1000+grain;
            let mut v=v.clamp(0,255) as u8;
            if let Some(src)=logo{v=mix(v,native[src*4+c],i32::from(alpha[src]));}
            if let Some(src)=overlay{v=mix(v,art[src+c],i32::from(art[src+3]));}
            out[at+c]=v;
        }
        out[at+3]=255;
    }}
    Some(out)
}
// Third image: transparent decorative perimeter and winged invite, at the
// native widget positions. No synthetic widget or hit-test coordinates.
// Premultiplied 800x420 BGRA, cached as bytes (not cross-thread GDI handles).
const DEC_W:usize=800;
const DEC_H:usize=420;
static DECOR:OnceLock<Option<Vec<u8>>>=OnceLock::new();
static DECOR_LOG:AtomicBool=AtomicBool::new(false);
fn premultiplied_half(raw:&[u8])->Option<Vec<u8>>{
    if raw.len()!=RAW{return None;}
    let mut dst=vec![0u8;DEC_W*DEC_H*4];
    for y in 0..DEC_H{for x in 0..DEC_W{
        let at=(y*DEC_W+x)*4;
        let s0=(y*2*W+x*2)*4;
        let ids=[s0,s0+4,s0+W*4,s0+W*4+4];
        let alpha: u32=ids.iter().map(|&i|u32::from(raw[i+3])).sum();
        dst[at+3]=((alpha+2)/4) as u8;
        for c in 0..3{
            let sum:u32=ids.iter().map(|&i|u32::from(raw[i+c])*u32::from(raw[i+3])).sum();
            dst[at+c]=((sum+510)/1020) as u8;
        }
    }}
    Some(dst)
}
// The frozen authenticated decoration includes an obsolete dark Y/Triangle
// keycap. Refill only that patch from the same unlettered gold strip, with a
// four-pixel feather. Keep the pack bytes, rim, alpha and modal art unchanged.
fn remove_invite_keycap(pixels:&mut [u8])->Option<()>{
    if pixels.len()!=DEC_W*DEC_H*4{return None;}
    for y in 340usize..=368{
        for x in 315usize..=371{
            let dst=(y*DEC_W+x)*4;
            let src=(y*DEC_W+x+90)*4;
            let weight=4usize.min(x-315).min(371-x).min(y-340).min(368-y) as u16;
            for c in 0..4{
                pixels[dst+c]=((u16::from(pixels[dst+c])*(4-weight)
                    +u16::from(pixels[src+c])*weight+2)/4) as u8;
            }
        }
    }
    Some(())
}
// Crop the sole original overlay component and resize its middle while
// preserving the rim and rounded caps. Keep the authenticated pack intact.
use crate::menu_controls_panel::{INVITE_LEFT,INVITE_TOP,INVITE_RIGHT,INVITE_BOTTOM};
const BUTTON_W:usize=(INVITE_RIGHT-INVITE_LEFT) as usize;
const BUTTON_H:usize=(INVITE_BOTTOM-INVITE_TOP) as usize;
const SOURCE_X:usize=299;
const SOURCE_Y:usize=336;
const SOURCE_W:usize=309;
const SOURCE_H:usize=40;
fn sliced_axis(i:usize,dst:usize,src:usize,edge:usize)->usize{
    if i<edge{i}
    else if i>=dst-edge{src-(dst-i)}
    else{edge+(i-edge)*(src-2*edge)/(dst-2*edge)}
}
fn relocate_invite(source:&[u8])->Option<Vec<u8>>{
    if source.len()!=DEC_W*DEC_H*4{return None;}
    let mut button=vec![0u8;BUTTON_W*BUTTON_H*4];
    for y in 0..BUTTON_H{for x in 0..BUTTON_W{
        let sx=SOURCE_X+sliced_axis(x,BUTTON_W,SOURCE_W,12);
        let sy=SOURCE_Y+sliced_axis(y,BUTTON_H,SOURCE_H,5);
        let src=(sy*DEC_W+sx)*4;
        let dst=(y*BUTTON_W+x)*4;
        button[dst..dst+4].copy_from_slice(&source[src..src+4]);
    }}
    Some(button)
}
const NATIVE_W:usize=221;
const NATIVE_H:usize=42;
// The Preferences Audio atlas has four 221x42 states. Use its normal
// gold state (second row). The label is baked in, so reconstruct only
// the central gold field from nearby unlettered gold in that same row.
// The audio and Keys and Buttons atlases share identical native side
// fasteners (8x8 source patches at y=16..24). Preserve them 1:1, as
// well as the original rounded ends, dark bezel and lower metal rail.
// Only compress the intervening rows; the output stays 220x33.
fn native_invite_row(y:usize)->usize{
    debug_assert_eq!(BUTTON_H,33);
    match y{
        0..=3=>y,
        4..=11=>4+(y-4)*12/8,
        12..=19=>y+4,
        20..=23=>24+(y-20)*9/4,
        _=>y+9,
    }
}
fn native_invite(atlas:&[u8])->Option<Vec<u8>>{
    if atlas.len()!=NATIVE_W*NATIVE_H*4*4{return None;}
    let mut tile=atlas[NATIVE_W*NATIVE_H*4..NATIVE_W*NATIVE_H*8].to_vec();
    let original=tile.clone();
    for y in 7usize..32{for x in 68usize..153{
        let i=(y*NATIVE_W+x)*4;
        let l=(y*NATIVE_W+30+(x-68)%35)*4;
        let r=(y*NATIVE_W+156+(x-68)%35)*4;
        let blend=((x-68)*16/84).min(16) as u16;
        let feather=3usize.min(x-68).min(152-x).min(y-7).min(31-y) as u16;
        // The text lies on the opaque plaque. Do not edit any silhouette.
        if original[i+3]!=255||original[l+3]!=255||original[r+3]!=255{continue;}
        for k in 0..3{
            let gold=(u16::from(original[l+k])*(16-blend)+u16::from(original[r+k])*blend+8)/16;
            tile[i+k]=((u16::from(original[i+k])*(3-feather)+gold*feather+1)/3) as u8;
        }
    }}
    let mut out=vec![0u8;BUTTON_W*BUTTON_H*4];
    // Do not filter the original side tabs: preserve exact texels and
    // their alpha. The native rail and rim also retain their pixel colors.
    for y in 0..BUTTON_H{for x in 0..BUTTON_W{
        let sx=sliced_axis(x,BUTTON_W,NATIVE_W,24);
        let sy=native_invite_row(y);
        let i=(sy*NATIVE_W+sx)*4;
        let j=(y*BUTTON_W+x)*4;
        let alpha=u32::from(tile[i+3]);
        for k in 0..3{out[j+k]=((u32::from(tile[i+2-k])*alpha+127)/255) as u8;}
        out[j+3]=alpha as u8;
    }}
    Some(out)
}
fn decoration()->Option<&'static [u8]>{
    DECOR.get_or_init(||{
        if let Some(native)=crate::gos_video_lock::read_original_audio_button().ok()
            .and_then(|png|crate::menu_cursor_layer::decode_rgba(&png,NATIVE_W,NATIVE_H*4,512*1024))
            .and_then(|rgba|native_invite(&rgba)){
            if crate::cfg().log_enabled{crate::log("MENU-CONTROLS-ART: authenticated native PF_B_AUDIO rounded chassis and original square side tabs preserved 1:1; gold field reconstructed in memory");}
            return Some(native);
        }
        if crate::cfg().log_enabled{crate::log("MENU-CONTROLS-ART: original button atlas unavailable; using previous authenticated decoration");}
        let mut pixels=premultiplied_half(&unpack(pack()?,4)?)?;
        remove_invite_keycap(&mut pixels)?;
        relocate_invite(&pixels)
    }).as_deref()
}
// Conservative gold-field bounds measured on the 220x33 native tile.
// In particular, row 24 begins the original bottom rail. Do not use
// the overall decoration alpha as a text mask: the steel is opaque too.
pub(crate) const GOLD_LEFT:i32=24;
pub(crate) const GOLD_RIGHT:i32=196;
pub(crate) const GOLD_TOP:i32=7;
pub(crate) const GOLD_BOTTOM:i32=24;
fn gold_texel(pixel:&[u8])->bool{
    pixel.len()==4&&pixel[3]==255&&
        i32::from(pixel[2])-i32::from(pixel[0])>=24&&
        i32::from(pixel[1])-i32::from(pixel[0])>=12
}
pub(crate) fn lettering_gold(x:i32,y:i32)->bool{
    let (x,y)=(x-INVITE_LEFT,y-INVITE_TOP);
    if !(GOLD_LEFT..GOLD_RIGHT).contains(&x)||!(GOLD_TOP..GOLD_BOTTOM).contains(&y){return false;}
    decoration().is_some_and(|p|{
        let i=(y as usize*BUTTON_W+x as usize)*4;
        gold_texel(&p[i..i+4])
    })
}
/// Coverage of the exact premultiplied button texture on the logical
/// frame. Includes both the gold and the metal chassis.
pub fn decoration_alpha(x:i32,y:i32)->u8{
    if !(INVITE_LEFT..INVITE_RIGHT).contains(&x)||!(INVITE_TOP..INVITE_BOTTOM).contains(&y){return 0;}
    decoration().map_or(0,|p|p[(((y-INVITE_TOP) as usize)*BUTTON_W+(x-INVITE_LEFT) as usize)*4+3])
}
pub unsafe fn draw_native_decoration(dc:H)->bool{
    if dc.is_null(){return false;}
    let Some(pixels)=decoration()else{return false;};
    let mem=CreateCompatibleDC(dc);if mem.is_null(){return false;}
    let mut bits:H=ptr::null_mut();
    let dib=CreateDIBSection(mem,&info_for(BUTTON_W,BUTTON_H),0,&mut bits,ptr::null_mut(),0);
    if dib.is_null()||bits.is_null(){if !dib.is_null(){DeleteObject(dib);}DeleteDC(mem);return false;}
    let old=SelectObject(mem,dib);
    if old.is_null()||old as isize == -1{DeleteObject(dib);DeleteDC(mem);return false;}
    ptr::copy_nonoverlapping(pixels.as_ptr(),bits.cast::<u8>(),pixels.len());
    // AC_SRC_OVER=0, flags=0, constant alpha=255, AC_SRC_ALPHA=1.
    let ok=AlphaBlend(dc,INVITE_LEFT,INVITE_TOP,BUTTON_W as i32,BUTTON_H as i32,mem,0,0,BUTTON_W as i32,BUTTON_H as i32,0x01ff0000)!=0;
    GdiFlush();
    SelectObject(mem,old);DeleteObject(dib);DeleteDC(mem);
    if ok&&!DECOR_LOG.swap(true,Ordering::AcqRel){
        crate::log("MENU-CONTROLS-ART: full-width gamepad plaque composed above control type; original widgets retained");
    }
    ok
}
unsafe fn render(dc:H,family:u8,lang:u8,generation:u32)->Option<Art>{
    let raw=unpack(pack()?,family)?;
    let native=capture_native(dc)?;
    let frame=compose(&native,&raw)?;
    let mem=CreateCompatibleDC(dc);if mem.is_null(){return None;}
    let mut bits:H=ptr::null_mut();let dib=CreateDIBSection(mem,&info(),0,&mut bits,ptr::null_mut(),0);
    if dib.is_null()||bits.is_null(){if !dib.is_null(){DeleteObject(dib);}DeleteDC(mem);return None;}
    let old=SelectObject(mem,dib);
    if old.is_null()||old as isize == -1{DeleteObject(dib);DeleteDC(mem);return None;}
    ptr::copy_nonoverlapping(frame.as_ptr(),bits.cast::<u8>(),FRAME_BYTES);
    let ok=lettering(mem,family,lang)&&GdiFlush()!=0;
    let out=if ok{Some(Art{family,lang,generation,pixels:std::slice::from_raw_parts(bits.cast::<u8>(),FRAME_BYTES).to_vec()})}else{None};
    SelectObject(mem,old);DeleteObject(dib);DeleteDC(mem);
    if out.is_some(){crate::log("MENU-CONTROLS-ART: complete opaque 1600x1200 frame; 2D native texture blend and isolated original logo");}
    out
}
fn layout(view:Rect)->Option<Rect>{
    let w=view.right.checked_sub(view.left)?;let h=view.bottom.checked_sub(view.top)?;
    if w<800||h<600||w>8192||h>4320||(i64::from(w)*3-i64::from(h)*4).abs()>4{return None;}
    Some(view)
}
pub unsafe fn draw(dc:H,view:Rect,family:u8,lang:u8)->bool{
    if dc.is_null()||!matches!(family,2|3){return false;}
    let Some(dst)=layout(view)else{return false;};
    let generation=GENERATION.load(Ordering::Acquire);
    let mut slot=match CACHE.get_or_init(||Mutex::new(None)).lock(){Ok(s)=>s,Err(_)=>return false};
    if slot.as_ref().is_none_or(|a|a.family!=family||a.lang!=lang||a.generation!=generation){
        // Only a fresh, unmodified native scratch may supply background
        // pixels. The HD presenter must reuse the prepared cached frame.
        if view!=rect(0,0,800,600){return false;}
        let Some(a)=render(dc,family,lang,generation)else{
            crate::log("MENU-CONTROLS-ART: native scratch capture or lettering unavailable; retaining safe fallback");
            return false;
        };
        *slot=Some(a);
    }
    let Some(a)=slot.as_ref()else{return false;};
    let saved=SaveDC(dc);if saved==0{return false;}
    let ok=SetStretchBltMode(dc,4)!=0&&
        StretchDIBits(dc,dst.left,dst.top,dst.right-dst.left,dst.bottom-dst.top,0,0,W as i32,HGT as i32,a.pixels.as_ptr().cast(),&info(),0,0x00cc0020)>0;
    let restored=RestoreDC(dc,saved)!=0;
    if ok&&restored&&view.right-view.left==800&&!LOW_LOG.swap(true,Ordering::AcqRel){
        crate::log("MENU-CONTROLS-ART: full opaque 4:3 artwork composited on legacy scratch (HD final compositor optional)");
    }
    ok&&restored
}
pub fn note_hd(view:Rect){
    if !HD_LOG.swap(true,Ordering::AcqRel){
        crate::log(&format!("MENU-CONTROLS-HD: final textured artwork composed at {}x{} 4:3 viewport",view.right-view.left,view.bottom-view.top));
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn left_leaders_follow_actual_text_width_without_overlap(){
        assert_eq!(left_leader_bounds(100),Some((316,480)));
        assert_eq!(left_leader_bounds(254),Some((470,480)));
        assert_eq!(left_leader_bounds(0),None);
        assert_eq!(left_leader_bounds(255),None);
        for width in 1..=254{
            let (start,end)=left_leader_bounds(width).unwrap();
            assert_eq!(start-(LEFT_TEXT_X*2+width),12);
            assert!(start<LEFT_ELBOW_HD&&end==LEFT_ELBOW_HD);
        }
    }
    #[test]fn direct_callout_rows_leave_room_for_secondary_labels(){
        assert_eq!(LEFT_ROWS.len(),5);
        assert_eq!(RIGHT_ROWS.len(),7);
        assert!(LEFT_ROWS.windows(2).all(|p|p[1]-p[0]==42));
        assert!(RIGHT_ROWS.windows(2).all(|p|p[1]-p[0]==42));
        assert_eq!(&LEFT_ROWS[..],&RIGHT_ROWS[..5]);
        for family in [2,3]{
            for i in 0..5{
                for width in [1,100,254]{
                    let p=left_leader_points(family,i,width).unwrap();
                    assert!(p[0].x<p[1].x&&p[1].x<p[2].x);
                    assert_eq!(p[0].y,p[1].y);
                    assert_eq!(p.len()-1,2);
                }
            }
        }
        assert!(RIGHT_ROWS[6]+46<390);
    }
    #[test]fn exact_bounded_container_structure(){
        let mut p=MAGIC.to_vec();p.extend((W as u32).to_le_bytes());p.extend((ART_H as u32).to_le_bytes());p.extend(3u32.to_le_bytes());
        for v in [b"abc",b"def",b"ghi"]{p.extend(3u32.to_le_bytes());p.extend(v);}
        assert_eq!(ranges(&p),Some([(24,27),(31,34),(38,41)]));
        assert!(unpack(&p,2).is_none());
        p.push(0);assert!(ranges(&p).is_none());p.pop();p[20]=255;assert!(ranges(&p).is_none());
    }
    #[test]fn wrong_or_truncated_art_is_never_authenticated(){
        assert!(!authenticated_pack(&[]));
        assert!(!authenticated_pack(&vec![0;PACK_LEN]));
    }
    #[cfg(crimson_controls_embedded)]
    #[test]fn checked_in_art_authenticates_and_all_images_decode(){
        let bytes=include_bytes!("../assets/controls/controls-art.pack");
        assert!(authenticated_pack(bytes));
        for family in [2,3,4]{assert_eq!(unpack(bytes,family).unwrap().len(),RAW);}
    }
    #[test]fn full_frame_uses_exact_4by3_viewport(){
        for r in [rect(0,0,800,600),rect(240,0,1680,1080),rect(0,0,1600,1200)]{assert_eq!(layout(r),Some(r));}
        assert!(layout(rect(0,0,640,480)).is_none());
        assert!(layout(rect(0,0,1920,1080)).is_none());
    }
    #[test]fn native_sampling_never_reads_legacy_controls_or_arrow(){
        for y in 0..HGT as i32{for x in 0..W as i32{
            for a in native_sources(x,y){
                assert!(a<NATIVE_BYTES);
                assert!((8..=97).contains(&(a/4%800))||(702..=791).contains(&(a/4%800)));
                assert!((270..=557).contains(&(a/4/800)));
            }
            if let Some(src)=logo_source(x,y){
                assert!(logo_safe(src%800,src/800));
            }
        }}
    }
    #[test]fn background_sampling_varies_both_axes(){
        assert_ne!(native_sources(100,300),native_sources(500,300));
        assert_ne!(native_sources(100,300),native_sources(100,500));
        assert_ne!(native_sources(100,300)[0]/4/800,native_sources(500,300)[0]/4/800);
    }
    #[test]fn logo_mask_excludes_old_controls_even_if_bright(){
        let mut native=vec![0;NATIVE_BYTES];
        for y in 218..240{for x in 120..335{
            let at=(y*800+x)*4;native[at..at+4].copy_from_slice(&[200,200,200,255]);
        }}
        for y in 25..45{for x in 200..220{
            let at=(y*800+x)*4;native[at..at+4].copy_from_slice(&[200,200,200,255]);
        }}
        let alpha=logo_mask(&native);
        assert!(alpha[35*800+210]>0);assert_eq!(alpha[225*800+200],0);
    }
    #[test]fn alpha_decoration_is_premultiplied_and_transparent(){
        let mut raw=vec![0;RAW];
        raw[..4].copy_from_slice(&[200,100,60,255]);
        let out=premultiplied_half(&raw).unwrap();
        assert_eq!(&out[..4],&[50,25,15,64]);
        assert_eq!(&out[4..8],&[0,0,0,0]);
        assert!(out.chunks_exact(4).all(|p|p[..3].iter().all(|&c|c<=p[3])));
        assert!(premultiplied_half(&raw[..4]).is_none());
    }
    #[test]fn native_atlas_uses_gold_state_and_preserves_transparent_rim(){
        let mut atlas=vec![0u8;NATIVE_W*NATIVE_H*16];
        let offset=NATIVE_W*NATIVE_H*4;
        for y in 4..38{for x in 3..218{
            let i=offset+(y*NATIVE_W+x)*4;
            atlas[i..i+4].copy_from_slice(&[200,140,60,255]);
        }}
        // A central baked label, safely within the replacement field.
        for y in 12..27{for x in 90..130{
            let i=offset+(y*NATIVE_W+x)*4;
            atlas[i..i+4].copy_from_slice(&[255,0,0,255]);
        }}
        let out=native_invite(&atlas).unwrap();
        assert_eq!(out.len(),BUTTON_W*BUTTON_H*4);
        assert_eq!(&out[..4],&[0;4]);
        let center=(BUTTON_H/2*BUTTON_W+BUTTON_W/2)*4;
        assert_eq!(&out[center..center+4],&[60,140,200,255]);
        // The four synthetic corner rivets no longer exist.
        assert_eq!(native_invite_row(0),0);
        assert_eq!(native_invite_row(BUTTON_H-1),NATIVE_H-1);
        assert!(out.chunks_exact(4).all(|p|p[..3].iter().all(|&c|c<=p[3])));
        assert!(native_invite(&atlas[..4]).is_none());
    }
    #[test]fn lettering_rejects_metal_and_transparent_texels(){
        assert!(gold_texel(&[75,137,168,255]));
        assert!(!gold_texel(&[154,161,159,255]));
        assert!(!gold_texel(&[40,50,53,255]));
        assert!(!gold_texel(&[75,137,168,128]));
        assert!(!gold_texel(&[0;4]));
        assert!(!lettering_gold(INVITE_LEFT+100,INVITE_TOP+24));
        assert!(!lettering_gold(INVITE_LEFT+100,INVITE_TOP+6));
        assert!(!lettering_gold(INVITE_LEFT+4,INVITE_TOP+15));
        assert!(!lettering_gold(INVITE_RIGHT-4,INVITE_TOP+15));
    }
    #[test]fn native_side_tabs_keep_exact_size_color_and_alpha(){
        let mut atlas=vec![0u8;NATIVE_W*NATIVE_H*16];
        let offset=NATIVE_W*NATIVE_H*4;
        for y in 0..NATIVE_H{for x in 0..NATIVE_W{
            let i=offset+(y*NATIVE_W+x)*4;
            atlas[i..i+4].copy_from_slice(&[x as u8,y as u8,17,255]);
        }}
        let out=native_invite(&atlas).unwrap();
        for y in 12..20{for x in (0..8).chain(BUTTON_W-8..BUTTON_W){
            let sx=if x<8{x}else{NATIVE_W-(BUTTON_W-x)};
            let i=(y*BUTTON_W+x)*4;
            assert_eq!(&out[i..i+4],&[17,(y+4) as u8,sx as u8,255]);
        }}
        for y in 1..BUTTON_H{
            assert!(native_invite_row(y)>native_invite_row(y-1));
            assert!(native_invite_row(y)<NATIVE_H);
        }
    }
    #[test]fn relocated_invite_preserves_rim_and_exact_destination_bounds(){
        let mut source=vec![0u8;DEC_W*DEC_H*4];
        for y in 0..SOURCE_H{for x in 0..SOURCE_W{
            let i=((SOURCE_Y+y)*DEC_W+SOURCE_X+x)*4;
            source[i..i+4].copy_from_slice(&[(x%256) as u8,y as u8,0,255]);
        }}
        let button=relocate_invite(&source).unwrap();
        assert_eq!(button.len(),BUTTON_W*BUTTON_H*4);
        for y in 0..BUTTON_H{for x in 0..BUTTON_W{
            let i=(y*BUTTON_W+x)*4;
            let sx=sliced_axis(x,BUTTON_W,SOURCE_W,12);
            let sy=sliced_axis(y,BUTTON_H,SOURCE_H,5);
            assert_eq!(&button[i..i+4],&[(sx%256) as u8,sy as u8,0,255]);
            if x<12{assert_eq!(sx,x);}
            if x>=BUTTON_W-12{assert_eq!(SOURCE_W-sx,BUTTON_W-x);}
        }}
        assert!(relocate_invite(&source[..4]).is_none());
        assert_eq!(decoration_alpha(450,534),0);
        assert_eq!(decoration_alpha(INVITE_RIGHT,INVITE_TOP),0);
    }
    #[test]fn invite_keycap_refill_is_bounded_and_preserves_premultiplication(){
        let mut pixels=vec![0;DEC_W*DEC_H*4];
        for y in 340..=368{for x in 405..=461{
            let i=(y*DEC_W+x)*4;
            pixels[i..i+4].copy_from_slice(&[50,100,150,255]);
        }}
        let before=pixels.clone();
        assert_eq!(remove_invite_keycap(&mut pixels),Some(()));
        let center=(354*DEC_W+343)*4;
        assert_eq!(&pixels[center..center+4],&[50,100,150,255]);
        for (i,(a,b)) in pixels.chunks_exact(4).zip(before.chunks_exact(4)).enumerate(){
            let (x,y)=(i%DEC_W,i/DEC_W);
            if !(316..371).contains(&x)||!(341..368).contains(&y){assert_eq!(a,b);}
            assert!(a[..3].iter().all(|&c|c<=a[3]));
        }
        assert!(remove_invite_keycap(&mut pixels[..4]).is_none());
    }
    #[test]fn transparent_art_composes_to_an_opaque_frame(){
        let native=vec![100;NATIVE_BYTES];let mut art=vec![0;RAW];
        art[..4].copy_from_slice(&[11,22,33,255]);
        let out=compose(&native,&art).unwrap();
        assert_eq!(out.len(),FRAME_BYTES);
        assert!(out.chunks_exact(4).all(|p|p[3]==255));
        assert_eq!(&out[ART_Y*W*4..ART_Y*W*4+4],&[11,22,33,255]);
        assert!(compose(&native[..10],&art).is_none());
    }
}
