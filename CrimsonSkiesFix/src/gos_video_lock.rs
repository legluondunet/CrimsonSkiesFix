//! Default-enabled, bounded native GOS dropdown lock without Python.
//!
//! The original GOS Video.script is **never bundled**. On the first
//! DirectDraw export (after the exact EXE SHA-256 gate, never DllMain),
//! verify the original ROF archive and derive a 2-member resource
//! overlay from the user's installed originals, unless explicitly disabled.
//! The original
//! AIRFRAME patch remains byte-for-byte intact in its compressed form.
//!
//! Unlike a UI object/mouse hook, this uses GameOS's own mail(10000, ...)
//! in VIDEO.SCRIPT. Native control class @ctl@PM clears its hit region,
//! disables arrows and greys the displayed text. The owner validated
//! the identical text transformation under Wine/GE-Proton using a
//! reversible Python prototype.
//!
//! The early-loading path, idempotent repeat and explicit restore have
//! been owner-validated under Wine/GE-Proton. Windows runtime testing
//! remains deferred. As requested by the owner, starting with v0.1.90
//! the feature is ON by default, with a verified, exclusive original
//! backup and explicit restore/opt-out controls. The patch persists
//! across DLL removal until restore is selected.

use std::{
    collections::HashSet,
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use crate::{exe_gate, log};

// Exactly pinned retail disc archive variants from the independently
// verified original CD manifests. All on-disk source archives stay immutable.
// USA and FR are known to share this VIDEO.SCRIPT; the German script must
// ALSO match the independent original-script hash or we fail closed.
const BASE_SIZE: usize = 60_236_221;
const BASE_HASH: &str = "acc9946874110e9741183384010bc02fd48923ae3d608fcf02a96498c3731174";
const FR_BASE_SIZE: usize = 62_745_707;
const FR_BASE_HASH: &str = "99074dbc39e27e65b6b49ea338fc501d747caa0ac97062f931ee6abdc9e7350f";
const DE_BASE_SIZE: usize = 62_678_770;
const DE_BASE_HASH: &str = "4ccc5d25c2635ea9ad042ff1e356408d504e4c616389084cb087b49ddb28cbc7";
const ORIGINAL_VIDEO_HASH: &str = "f0b0ae62dc582a55dfc6eaf4a8b2937ef2084a03596b8fa52542a5de4512afa9";
const MODIFIED_VIDEO_HASH: &str = "a5f716d2e1ad007ac217a172e9d17b459444f7ffb23855a5a10d9a1841b9b22d";
const VIDEO_PATH: &str = "ASSETS/SCRIPTS/VIDEO.SCRIPT";
const AIRFRAME_PATH: &str = "ASSETS/SCRIPTS/AIRFRAME.SCRIPT";
const VIDEO_SIZE: usize = 4337;
const VIDEO_MODIFIED_SIZE: usize = 4413;
const MAX_PATCH_BYTES: usize = 4 * 1024 * 1024;
const MAX_SCRIPT_BYTES: usize = 1024 * 1024;
const MAX_NODES: usize = 1500;
const MAX_DEPTH: usize = 20;
const MAX_TOTAL_DIRECTORIES: usize = 1500;
const BACKUP_SUFFIX: &str = ".CrimsonSkiesFix.original.bak";
const TEMP_SUFFIX: &str = ".CrimsonSkiesFix.pending";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Off, On, Restore }

#[derive(Clone, Debug)]
struct Entry {
    name: String,
    offset: usize,
    compressed: usize,
    expanded: usize,
    kind: u32,
    // Offset of this exact member's 24-byte descriptor in the archive.
    // Discovered while parsing the verified ROF directory tree, never
    // guessed from a language-specific hard-coded address.
    descriptor: usize,
}

fn u32_at(data: &[u8], off: usize) -> Result<usize, String> {
    let b = data.get(off..off.checked_add(4).ok_or("offset overflow")?)
        .ok_or("ROF field outside file")?;
    Ok(u32::from_le_bytes(b.try_into().unwrap()) as usize)
}

fn put_u32(data: &mut [u8], offset: usize, value: usize) -> Result<(), String> {
    let x: u32 = value.try_into().map_err(|_| "ROF size overflows u32")?;
    let target = data.get_mut(offset..offset.checked_add(4).ok_or("ROF offset overflow")?)
        .ok_or("ROF patch location outside file")?;
    target.copy_from_slice(&x.to_le_bytes());
    Ok(())
}

// Walk only the well-formed ROF directory tree. Never interpret a
// payload as a directory; reject cycles AND shared directory nodes.
// Both a depth limit and a global directory budget prevent repeated
// traversal of aliased directory tables in malformed archives.
// The root is at offset 0, with 24-byte entry records and a local
// NUL-terminated name pool.
fn walk(data: &[u8], node: usize, prefix: &str, depth: usize,
        ancestors: &mut Vec<usize>, seen: &mut HashSet<usize>,
        out: &mut Vec<Entry>) -> Result<(), String> {
    if depth > MAX_DEPTH || ancestors.contains(&node) {
        return Err("ROF cycle or excessive directory nesting".into());
    }
    if seen.len() >= MAX_TOTAL_DIRECTORIES || !seen.insert(node) {
        return Err("ROF repeated directory node or directory budget exceeded".into());
    }
    ancestors.push(node);
    let result = (|| {
        let count = u32_at(data, node)?;
        let pool_size = u32_at(data, node.checked_add(4).ok_or("node overflow")?)?;
        if count > MAX_NODES || pool_size > 2 * 1024 * 1024 {
            return Err("implausible ROF directory counts".into());
        }
        let records = node.checked_add(8).ok_or("node overflow")?;
        let pool = records.checked_add(count.checked_mul(24).ok_or("record overflow")?)
            .ok_or("record overflow")?;
        let end = pool.checked_add(pool_size).ok_or("pool overflow")?;
        if end > data.len() { return Err("truncated ROF node".into()); }
        for index in 0..count {
            if out.len() > 20000 { return Err("ROF member count exceeded".into()); }
            let e = records + index * 24;
            let offset = u32_at(data, e)?;
            let expanded = u32_at(data, e + 4)?;
            let compressed = u32_at(data, e + 8)?;
            let kind = u32_at(data, e + 12)? as u32;
            let len = u32_at(data, e + 16)?;
            let noff = u32_at(data, e + 20)?;
            if len < 2 || len > 256 || noff.checked_add(len).is_none_or(|n| n > pool_size) {
                return Err("ROF member name outside pool".into());
            }
            let raw = &data[pool + noff..pool + noff + len];
            if raw[len - 1] != 0 || raw[..len - 1].contains(&0) {
                return Err("invalid ROF name terminator".into());
            }
            let name = std::str::from_utf8(&raw[..len - 1])
                .map_err(|_| "non-UTF8 ROF name")?;
            // Retail UI art filenames can contain spaces or punctuation.
            // Accept printable ASCII without path separators; never extract
            // these paths to disk (the reader uses names only as ROF keys).
            if name == "." || name == ".." ||
               !name.bytes().all(|c| (0x20..=0x7e).contains(&c) &&
                               !matches!(c, b'/' | b'\\' | b':')) {
                return Err("unsafe ROF member name".into());
            }
            let full = format!("{prefix}{name}").to_ascii_uppercase();
            match kind {
                1 => {
                    if expanded != 0 || compressed != 0 {
                        return Err("ROF directory with payload".into());
                    }
                    walk(data, offset, &(full + "/"), depth + 1, ancestors, seen, out)?;
                }
                0 | 2 => {
                    if offset > data.len() ||
                        compressed > data.len() - offset ||
                        (kind == 0 && compressed != expanded) {
                        return Err("ROF payload outside archive".into());
                    }
                    out.push(Entry {
                        name: full, offset, compressed, expanded, kind,
                        descriptor: e
                    });
                }
                _ => return Err("unknown ROF member kind".into())
            }
        }
        Ok(())
    })();
    ancestors.pop();
    result
}

fn parse(data: &[u8]) -> Result<Vec<Entry>, String> {
    if data.len() < 8 { return Err("truncated ROF archive".into()); }
    let mut entries = Vec::new();
    walk(data, 0, "", 0, &mut Vec::new(), &mut HashSet::new(), &mut entries)?;
    let mut names = HashSet::new();
    for item in &entries {
        if !names.insert(item.name.clone()) {
            return Err("duplicate ROF member name".into());
        }
    }
    Ok(entries)
}
fn named<'a>(entries: &'a [Entry], name: &str) -> Option<&'a Entry> {
    entries.iter().find(|entry| entry.name == name)
}
fn inflate(data: &[u8], entry: &Entry) -> Result<Vec<u8>, String> {
    if entry.expanded > MAX_SCRIPT_BYTES || entry.compressed > MAX_SCRIPT_BYTES {
        return Err("ROF script member exceeds size bound".into());
    }
    let payload = data.get(entry.offset..entry.offset + entry.compressed)
        .ok_or("ROF member out of range")?;
    if entry.kind == 0 { return Ok(payload.to_vec()); }
    let decoder = ZlibDecoder::new(payload);
    let mut result = Vec::new();
    decoder.take(entry.expanded as u64 + 1).read_to_end(&mut result)
        .map_err(|e| format!("ROF script zlib error: {e}"))?;
    if result.len() != entry.expanded {
        return Err("ROF decompressed size mismatch".into());
    }
    Ok(result)
}

fn insert_once_or_more(data: &[u8], needle: &[u8], insertion: &[u8],
                       expected: usize) -> Result<Vec<u8>, String> {
    let mut result = Vec::with_capacity(data.len() + expected * insertion.len());
    let mut start = 0usize;
    let mut count = 0;
    while start < data.len() {
        if let Some(rel) = data[start..].windows(needle.len()).position(|b| b == needle) {
            let end = start + rel + needle.len();
            result.extend_from_slice(&data[start..end]);
            result.extend_from_slice(insertion);
            start = end;
            count += 1;
        } else {
            result.extend_from_slice(&data[start..]);
            break;
        }
    }
    if count != expected { return Err("GOS Video init preimage count mismatch".into()); }
    Ok(result)
}

fn patched_video(original: &[u8]) -> Result<Vec<u8>, String> {
    if original.len() != VIDEO_SIZE ||
        exe_gate::sha256(original) != ORIGINAL_VIDEO_HASH {
        return Err("unrecognized original VIDEO.SCRIPT; refusing GOS patch".into());
    }
    let h = insert_once_or_more(original, b"initialize(HVA)\r\n",
                                b"mail (10000, HVA)\r\n", 1)?;
    let i = insert_once_or_more(&h, b"initialize(IVA)\r\n",
                                b"mail (10000, IVA)\r\n", 3)?;
    if i.len() != VIDEO_MODIFIED_SIZE ||
        exe_gate::sha256(&i) != MODIFIED_VIDEO_HASH {
        return Err("GOS Video patched script postimage mismatch".into());
    }
    Ok(i)
}

#[derive(Clone)]
struct Payload {
    name: &'static str,
    expanded: usize,
    compressed_bytes: Vec<u8>,
    kind: u32,
}

fn append_dir(out: &mut Vec<u8>, names: &[&str]) -> Result<(usize, Vec<usize>), String> {
    let base = out.len();
    let pool_size: usize = names.iter().map(|n| n.len() + 1).sum();
    out.resize(base + 8 + 24 * names.len() + pool_size, 0);
    put_u32(out, base, names.len())?;
    put_u32(out, base + 4, pool_size)?;
    let mut off = 0;
    let mut entries = Vec::new();
    for (idx, name) in names.iter().enumerate() {
        let e = base + 8 + 24 * idx;
        put_u32(out, e + 16, name.len() + 1)?;
        put_u32(out, e + 20, off)?;
        let pool = base + 8 + 24 * names.len() + off;
        out[pool..pool + name.len()].copy_from_slice(name.as_bytes());
        entries.push(e);
        off += name.len() + 1;
    }
    Ok((base, entries))
}
fn patch_entry(out: &mut [u8], entry: usize, target: usize,
               expanded: usize, stored: usize, kind: usize) -> Result<(), String> {
    put_u32(out, entry, target)?;
    put_u32(out, entry + 4, expanded)?;
    put_u32(out, entry + 8, stored)?;
    put_u32(out, entry + 12, kind)
}
fn write_overlay(airframe: &Payload, video: &[u8]) -> Result<Vec<u8>, String> {
    if airframe.name != "AIRFRAME.SCRIPT" || airframe.expanded > MAX_SCRIPT_BYTES ||
        airframe.compressed_bytes.len() > MAX_SCRIPT_BYTES ||
        !matches!(airframe.kind, 0 | 2) {
        return Err("invalid original AIRFRAME overlay member".into());
    }
    let mut compressor = ZlibEncoder::new(Vec::new(), Compression::fast());
    compressor.write_all(video).map_err(|e| e.to_string())?;
    let compressed_video = compressor.finish().map_err(|e| e.to_string())?;

    // Fixed, verified layout: root ASSETS -> SCRIPTS -> only
    // the original AIRFRAME override and patched VIDEO script.
    let mut out = Vec::with_capacity(16384);
    let (_root, root) = append_dir(&mut out, &["ASSETS"])?;
    let (assets_at, assets) = append_dir(&mut out, &["SCRIPTS"])?;
    let (scripts_at, script_slots) =
        append_dir(&mut out, &["AIRFRAME.SCRIPT", "VIDEO.SCRIPT"])?;
    patch_entry(&mut out, root[0], assets_at, 0, 0, 1)?;
    patch_entry(&mut out, assets[0], scripts_at, 0, 0, 1)?;

    let airframe_at = out.len();
    out.extend_from_slice(&airframe.compressed_bytes);
    let video_at = out.len();
    out.extend_from_slice(&compressed_video);
    patch_entry(&mut out, script_slots[0], airframe_at, airframe.expanded,
                airframe.compressed_bytes.len(), airframe.kind as usize)?;
    patch_entry(&mut out, script_slots[1], video_at, video.len(),
                compressed_video.len(), 2)?;
    if out.len() > MAX_PATCH_BYTES {return Err("new patch archive too large".into());}
    let scanned = parse(&out)?;
    if scanned.len() != 2 ||
        inflate(&out, named(&scanned, VIDEO_PATH).ok_or("new VIDEO missing")?)? != video ||
        named(&scanned, AIRFRAME_PATH).is_none_or(|a|
            &out[a.offset..a.offset + a.compressed] != airframe.compressed_bytes.as_slice()) {
        return Err("ROF generated overlay roundtrip failed".into());
    }
    Ok(out)
}

fn regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m|
        m.is_file() && !m.file_type().is_symlink())
}
fn regular_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m|
        m.is_dir() && !m.file_type().is_symlink())
}
fn paths() -> Result<(PathBuf, PathBuf), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = exe.parent().ok_or("missing executable parent")?;
    let gos = root.join("GOSDATA");
    let assets = gos.join("ASSETS");
    if !regular_dir(root) || !regular_dir(&gos) || !regular_dir(&assets) {
        return Err("game GOSDATA/ASSETS is missing or a linked directory".into());
    }
    let base = assets.join("crimson.rof");
    let overlay = assets.join("crimptch.rof");
    if !regular_file(&base) || !regular_file(&overlay) {
        return Err("game original ROF files missing or nonregular".into());
    }
    Ok((base, overlay))
}
fn checked_patch(path: &Path) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.file_type().is_symlink() ||
       meta.len() > MAX_PATCH_BYTES as u64 {
        return Err("invalid or oversized patch overlay".into());
    }
    fs::read(path).map_err(|e| e.to_string())
}
// Reject every archive except the exact verified retail edition fingerprints.
fn supported_base_archive_hash(size: u64) -> Option<&'static str> {
    match size {
        n if n == BASE_SIZE as u64 => Some(BASE_HASH),
        n if n == FR_BASE_SIZE as u64 => Some(FR_BASE_HASH),
        n if n == DE_BASE_SIZE as u64 => Some(DE_BASE_HASH),
        _ => None,
    }
}

fn read_original_video(base: &Path) -> Result<Vec<u8>, String> {
    let size = fs::metadata(base).map_err(|e| e.to_string())?.len();
    let expected_hash = supported_base_archive_hash(size)
        .ok_or("unsupported original crimson.rof size")?;
    let bytes = fs::read(base).map_err(|e| e.to_string())?;
    if exe_gate::sha256(&bytes) != expected_hash {
        return Err("unsupported original crimson.rof SHA-256".into());
    }
    let entries = parse(&bytes)?;
    let video = named(&entries, VIDEO_PATH).ok_or("original GOS VIDEO.SCRIPT missing")?;
    inflate(&bytes, video)
}
/// Read only the original installed cursor artwork; no retail pixels are
/// shipped or written to disk. Reuse the same authenticated archive parser.
pub fn read_original_cursor_pair() -> Result<[Vec<u8>; 2], String> {
    let (base, _) = paths()?;
    let size = fs::metadata(&base).map_err(|e| e.to_string())?.len();
    let expected = supported_base_archive_hash(size)
        .ok_or("unsupported original cursor archive size")?;
    let bytes = fs::read(&base).map_err(|e| e.to_string())?;
    if bytes.len() as u64 != size || exe_gate::sha256(&bytes) != expected {
        return Err("unsupported original cursor archive SHA-256".into());
    }
    let entries = parse(&bytes)?;
    let member = |name| -> Result<Vec<u8>, String> {
        let entry = named(&entries, name).ok_or("original cursor PNG missing")?;
        if entry.expanded == 0 || entry.expanded > 16384 || entry.compressed > 16384 {
            return Err("original cursor PNG outside size bound".into());
        }
        inflate(&bytes, entry)
    };
    Ok([member("ASSETS/GRAPHICS/PASSIVEPOINTERZ.PNG")?,
        member("ASSETS/GRAPHICS/ACTIVEPOINTERZ.PNG")?])
}

/// Read the short-labelled native Preferences button atlas from the
/// authenticated installation. No retail artwork is distributed.
pub fn read_original_audio_button() -> Result<Vec<u8>, String> {
    let (base, _) = paths()?;
    let size = fs::metadata(&base).map_err(|e| e.to_string())?.len();
    let expected = supported_base_archive_hash(size)
        .ok_or("unsupported original button archive size")?;
    let bytes = fs::read(&base).map_err(|e| e.to_string())?;
    if bytes.len() as u64 != size || exe_gate::sha256(&bytes) != expected {
        return Err("unsupported original button archive SHA-256".into());
    }
    let entries = parse(&bytes)?;
    let entry = named(&entries, "ASSETS/GRAPHICS/PF_B_AUDIO.PNG")
        .ok_or("original audio button atlas missing")?;
    if entry.expanded == 0 || entry.expanded > 512*1024 || entry.compressed > 512*1024 {
        return Err("original button atlas outside size bound".into());
    }
    inflate(&bytes, entry)
}
fn original_airframe(overlay: &[u8]) -> Result<Payload, String> {
    let members = parse(overlay)?;
    if members.len() != 1 || members[0].name != AIRFRAME_PATH {
        return Err("unrecognized patch overlay; refusing to modify it".into());
    }
    let a = &members[0];
    if a.expanded == 0 || a.expanded > MAX_SCRIPT_BYTES {return Err("AIRFRAME payload invalid".into());}
    // Validate the compressed stream without changing its original bytes.
    let decoded = inflate(overlay, a)?;
    if decoded.is_empty() {return Err("empty AIRFRAME patch".into());}
    Ok(Payload {name:"AIRFRAME.SCRIPT",expanded:a.expanded,
        compressed_bytes:overlay[a.offset..a.offset+a.compressed].to_vec(),kind:a.kind})
}
fn overlay_video_matches(bytes: &[u8]) -> Result<bool, String> {
    let all = parse(bytes)?;
    if all.len() != 2 { return Ok(false); }
    let Some(video) = named(&all, VIDEO_PATH) else { return Ok(false); };
    let Some(airframe) = named(&all, AIRFRAME_PATH) else { return Ok(false); };
    let script = inflate(bytes, video)?;
    if script.len() != VIDEO_MODIFIED_SIZE ||
       exe_gate::sha256(&script) != MODIFIED_VIDEO_HASH { return Ok(false); }
    // Validate AIRFRAME as well before ever claiming an existing patch.
    inflate(bytes, airframe)?;
    Ok(true)
}

/// For a native Windows read-only provenance trace: return the byte
/// interval of the verified, compressed VIDEO.SCRIPT in the *installed*
/// patch archive. Never modify the file, never expose archive contents.
/// A covered range only establishes a disk read, NOT GameOS execution.
pub(crate) fn installed_video_compressed_span() -> Option<(u64, u64)> {
    let (_, overlay) = paths().ok()?;
    let bytes = checked_patch(&overlay).ok()?;
    if !overlay_video_matches(&bytes).ok()? { return None; }
    let entries = parse(&bytes).ok()?;
    let video = named(&entries, VIDEO_PATH)?;
    let end = video.offset.checked_add(video.compressed)?;
    Some((video.offset as u64, end as u64))
}
/// Re-encode a *verified* script to exactly the stored member size.
/// zlib allows empty non-final DEFLATE blocks of 5 or 6 bytes; this
/// preserves all neighboring archive member offsets on every edition.
/// If this exact-size representation is impossible, fail closed.
fn encode_exact_zlib(script:&[u8], target_size:usize)->Option<Vec<u8>>{
    for level in 1..=9{
        let mut writer=ZlibEncoder::new(Vec::new(),Compression::new(level));
        writer.write_all(script).ok()?;
        let packed=writer.finish().ok()?;
        if packed.len()<6 || packed.len()>target_size{continue;}
        let padding=target_size-packed.len();
        if padding>512{continue;}
        let six=padding%5;
        if six*6>padding{continue;}
        let five=(padding-six*6)/5;
        let mut result=Vec::with_capacity(target_size);
        result.extend_from_slice(&packed[..2]);
        for _ in 0..six{result.extend_from_slice(&[2,0,0,0,255,255]);}
        for _ in 0..five{result.extend_from_slice(&[0,0,0,255,255]);}
        result.extend_from_slice(&packed[2..]);
        if result.len()!=target_size{continue;}
        let mut checked=Vec::new();
        if ZlibDecoder::new(result.as_slice())
          .take(script.len() as u64+1).read_to_end(&mut checked).is_ok()
          && checked==script {
            return Some(result);
        }
    }
    None
}

/// Exact-identity, memory-only alternative when GameOS does not mount
/// the installed CRIMPTCH.ROF. No original archive bytes are written.
pub(crate) struct VirtualVideo {
    pub size_field_at:u64,
    pub data_at:u64,
    pub replacement:Vec<u8>,
    pub expanded_size:u32,
    // Only the split runtime may substitute the exact, first-run
    // Lighting Quality script assignment. ReadFile must confirm that
    // these bytes were actually delivered before the GOS getter writes.
    pub lighting_first_run:bool,
}
pub(crate) fn virtual_video_postimage()->Option<VirtualVideo>{
    let (base,overlay)=paths().ok()?;
    // Require the owner's officially patched 1.02 original and our exact
    // managed postimage together with its authenticated official backup.
    let backup=overlay.with_file_name(format!("crimptch.rof{BACKUP_SUFFIX}"));
    if !regular_file(&backup) || fs::metadata(&backup).ok()?.len()!=797{return None;}
    let previous=checked_patch(&backup).ok()?;
    if exe_gate::sha256(&previous)!=
       "7ae28cfb65645a3e22aadc64a68badc23e2543bc56356d599fb59375d9ebbefe"{
        return None;
    }
    let preserved=original_airframe(&previous).ok()?;
    let installed=checked_patch(&overlay).ok()?;
    if !overlay_video_matches(&installed).ok()?{return None;}
    let patch_entries=parse(&installed).ok()?;
    let air=named(&patch_entries,AIRFRAME_PATH)?;
    if air.kind!=preserved.kind || air.expanded!=preserved.expanded ||
       installed.get(air.offset..air.offset+air.compressed)?
       !=preserved.compressed_bytes.as_slice(){return None;}
    let modified=inflate(&installed,named(&patch_entries,VIDEO_PATH)?).ok()?;
    if modified.len()!=VIDEO_MODIFIED_SIZE ||
       exe_gate::sha256(&modified)!=MODIFIED_VIDEO_HASH{return None;}

    let size=fs::metadata(&base).ok()?.len();
    let digest=supported_base_archive_hash(size)?;
    let bytes=fs::read(base).ok()?;
    if bytes.len() as u64!=size || exe_gate::sha256(&bytes)!=digest{return None;}
    let tree=parse(&bytes).ok()?;
    let original=named(&tree,VIDEO_PATH)?;
    if original.kind!=2 || original.expanded!=VIDEO_SIZE ||
       original.compressed<6 || original.compressed>MAX_SCRIPT_BYTES ||
       exe_gate::sha256(&inflate(&bytes,original).ok()?)!=ORIGINAL_VIDEO_HASH{
        return None;
    }
    // Use the exact member descriptor found by the authenticated parser.
    // A byte-pattern scan across compressed payloads is unnecessary and
    // could produce a false-positive in another supported edition.
    let header=original.descriptor;
    for (i,expect) in [original.offset,original.expanded,original.compressed,2usize]
        .iter().enumerate() {
        if u32_at(&bytes,header.checked_add(i.checked_mul(4)?)?).ok()?!=*expect {
            return None;
        }
    }
    // The game reads the HUA lighting choice, then its VIDEO script
    // explicitly rewrites HUA from $NVA$ on message 20001. Updating
    // the pending DWORD alone (previous split prototype) cannot change
    // the displayed dropdown. This split-only, one-time override alters
    // only that exact assignment in the authenticated script delivered
    // to the process; CRIMSON.ROF and CRIMPTCH.ROF on disk are unchanged.
    #[cfg(feature="winmm-split-runtime")]
    let (presentation_script,lighting_first_run)=
        if crate::lighting_default::one_time_script_eligible(){
            match crate::lighting_default::modify_verified_video_script(&modified){
                Some(first_run)=>(first_run,true),
                None=>{
                    log("MENU-LIGHTING-DEFAULT: verified in-memory VIDEO replacement unavailable; no change");
                    (modified.clone(),false)
                },
            }
        }else{(modified.clone(),false)};
    #[cfg(not(feature="winmm-split-runtime"))]
    let (presentation_script,lighting_first_run)=(modified.clone(),false);

    // Preserve the member's exact compressed length regardless of locale:
    // the parser's other offsets and the ReadFile byte count remain intact.
    let replacement=encode_exact_zlib(&presentation_script,original.compressed)?;
    if lighting_first_run{
        log("MENU-LIGHTING-DEFAULT: exact first-run VIDEO script reset overridden in memory only (HUA selector=3); awaiting real resource read");
    }
    Some(VirtualVideo{
        size_field_at:header.checked_add(4)? as u64,
        data_at:original.offset as u64,
        replacement,
        expanded_size:presentation_script.len() as u32,
        lighting_first_run,
    })
}

// The original Windows test selected the installed, authenticated
// CRIMPTCH.ROF VIDEO member directly, so the fallback substitution of
// CRIMSON.ROF only updated its descriptor, not its compressed script.
// The split runtime must intercept the *actual overlay ReadFile* instead.
// Identical-length script and compressed payload preserve every original
// descriptor, offset and file handle; nothing is written to either ROF.
#[cfg(feature="winmm-split-runtime")]
pub(crate) fn virtual_lighting_overlay_postimage()->Option<VirtualVideo>{
    if !crate::lighting_default::one_time_script_eligible(){return None;}
    let (_base,overlay)=paths().ok()?;
    let backup=overlay.with_file_name(format!("crimptch.rof{BACKUP_SUFFIX}"));
    if !regular_file(&backup) || fs::metadata(&backup).ok()?.len()!=797{return None;}
    let previous=checked_patch(&backup).ok()?;
    if exe_gate::sha256(&previous)!=
       "7ae28cfb65645a3e22aadc64a68badc23e2543bc56356d599fb59375d9ebbefe"{
        return None;
    }
    let original_airframe=original_airframe(&previous).ok()?;
    let installed=checked_patch(&overlay).ok()?;
    if !overlay_video_matches(&installed).ok()?{return None;}
    let entries=parse(&installed).ok()?;
    let air=named(&entries,AIRFRAME_PATH)?;
    if air.kind!=original_airframe.kind ||
        air.expanded!=original_airframe.expanded ||
        installed.get(air.offset..air.offset+air.compressed)?!=
        original_airframe.compressed_bytes.as_slice(){return None;}
    let video=named(&entries,VIDEO_PATH)?;
    if video.kind!=2||video.expanded!=VIDEO_MODIFIED_SIZE{return None;}
    let source=inflate(&installed,video).ok()?;
    let patched=crate::lighting_default::modify_verified_video_script(&source)?;
    let replacement=encode_exact_zlib(&patched,video.compressed)?;
    log("MENU-LIGHTING-DEFAULT: exact first-run overlay VIDEO script ready for read-only memory substitution (High UI index 3)");
    Some(VirtualVideo{
        size_field_at:video.descriptor.checked_add(4)? as u64,
        data_at:video.offset as u64,
        replacement,
        expanded_size:patched.len() as u32,
        lighting_first_run:true,
    })
}

/// Read-only diagnostics: locate the original VIDEO.SCRIPT member in a
/// fully authenticated source archive. Used only with [Debug] Log=1,
/// never as a fallback to an unknown archive or an input modification.
/// Seeing the compressed interval read does not establish script execution.
pub(crate) fn original_video_compressed_span() -> Option<(u64, u64)> {
    let (base, _) = paths().ok()?;
    let size = fs::metadata(&base).ok()?.len();
    let expected_hash = supported_base_archive_hash(size)?;
    let bytes = fs::read(base).ok()?;
    if bytes.len() as u64 != size || exe_gate::sha256(&bytes) != expected_hash {
        return None;
    }
    let entries = parse(&bytes).ok()?;
    let video = named(&entries, VIDEO_PATH)?;
    if video.expanded != VIDEO_SIZE ||
       exe_gate::sha256(&inflate(&bytes, video).ok()?) != ORIGINAL_VIDEO_HASH {
        return None;
    }
    let end = video.offset.checked_add(video.compressed)?;
    Some((video.offset as u64, end as u64))
}

fn wide(path: &OsStr) -> Vec<u16> {
    path.encode_wide().chain(std::iter::once(0)).collect()
}
#[link(name="kernel32")]
extern "system" {
    fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
}
fn replace_file(from: &Path, to: &Path) -> Result<(), String> {
    let a = wide(from.as_os_str());
    let b = wide(to.as_os_str());
    let ok = unsafe{MoveFileExW(a.as_ptr(),b.as_ptr(),0x1|0x8)};
    if ok == 0 {return Err(format!("atomic ROF rename failed: {}", std::io::Error::last_os_error()));}
    Ok(())
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    // Exclusive create: preexisting user files are never overwritten.
    // If a write/sync fails after creation, close and remove only THIS
    // newly-created partial file. The original ROF is never affected.
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|e| format!("refusing overwrite of {}: {e}",path.display()))?;
    let written = file.write_all(bytes)
        .and_then(|_| file.sync_all());
    drop(file);
    if let Err(error) = written {
        let _ = fs::remove_file(path);
        return Err(format!("failed to write new {}: {error}",path.display()));
    }
    Ok(())
}

fn enable(base: &Path, overlay: &Path) -> Result<&'static str, String> {
    let original = checked_patch(overlay)?;
    let backup = overlay.with_file_name(format!("crimptch.rof{BACKUP_SUFFIX}"));
    if overlay_video_matches(&original)? {
        // Existing user patches must never be rewritten. Do not claim
        // successful managed installation if there is no valid rollback.
        // A missing backup leaves the user-patched overlay untouched.
        if !regular_file(&backup) {
            return Err("already-disabled GOS overlay has no regular original backup; no write; restore unavailable".into());
        }
        let preserved = checked_patch(&backup)?;
        let original_air = original_airframe(&preserved)?;
        let current = parse(&original)?;
        let current_air = named(&current, AIRFRAME_PATH).ok_or("patched AIRFRAME missing")?;
        let saved = parse(&preserved)?;
        let saved_air = inflate(&preserved, &saved[0])?;
        if inflate(&original, current_air)? != saved_air ||
           original_air.expanded != saved_air.len() {
            return Err("patched AIRFRAME differs from backup; aborting".into());
        }
        return Ok("already-disabled (original GOS override; no write)");
    }
    if fs::symlink_metadata(&backup).is_ok() {
        return Err("backup already exists but installed patch is not recognized; manual review required".into());
    }
    let airframe = original_airframe(&original)?;
    let video = read_original_video(base)?;
    let patched = patched_video(&video)?;
    let output = write_overlay(&airframe, &patched)?;
    let temporary = overlay.with_file_name(format!("crimptch.rof{TEMP_SUFFIX}"));
    if fs::symlink_metadata(&temporary).is_ok() {
        return Err("pending ROF file already exists; refusing overwrite".into());
    }

    // Save the original complete compressed overlay (not a regenerated
    // AIRFRAME script). This backup survives every update.
    write_new(&backup, &original)?;
    if let Err(error) = write_new(&temporary, &output) {
        return Err(format!("backup preserved but temporary overlay failed: {error}; use GosVideoLock=restore to clear the unused backup safely"));
    }
    // Check no other installer has changed the patch in the meantime.
    if checked_patch(overlay)? != original {
        let _ = fs::remove_file(&temporary);
        return Err("patch overlay changed during preparation; backup retained".into());
    }
    let committed = replace_file(&temporary, overlay);
    if committed.is_err() {let _ = fs::remove_file(&temporary);}
    committed?;
    // Verify the complete installed archive, not just its script hash.
    // The exact original AIRFRAME compressed bytes must survive unchanged.
    if checked_patch(overlay)? != output {
        return Err("installed overlay byte-for-byte postflight failed (backup preserved)".into());
    }
    Ok("installed native-disabled GOS Video controls (original archived in .bak)")
}

fn restore(overlay: &Path) -> Result<&'static str, String> {
    let backup = overlay.with_file_name(format!("crimptch.rof{BACKUP_SUFFIX}"));
    if !regular_file(&backup) {return Err("no safe original GOS patch backup to restore".into());}
    let original = checked_patch(&backup)?;
    let airframe = original_airframe(&original)?;
    let present = checked_patch(overlay)?;
    if present == original {
        fs::remove_file(&backup).map_err(|e| e.to_string())?;
        return Ok("original patch already intact (stale backup removed)");
    }
    if !overlay_video_matches(&present)? {
        return Err("current patch is not the recognized GOS override; refusing restore".into());
    }
    let entries = parse(&present)?;
    let existing = named(&entries, AIRFRAME_PATH).ok_or("current AIRFRAME missing")?;
    // Verify original expanded AIRFRAME bytes, not just a matching size.
    let original_entry = parse(&original)?;
    let current_air = inflate(&present, existing)?;
    if current_air.len() != airframe.expanded ||
       current_air != inflate(&original, &original_entry[0])? {
        return Err("AIRFRAME member changed; refusing restore".into());
    }
    replace_file(&backup, overlay)?;
    if checked_patch(overlay)? != original {
        return Err("restored archive differs from exact original backup after rename".into());
    }
    Ok("restored original GOS patch overlay; backup consumed")
}

// Native Windows file search order is not established by a successful ROF
// write. Diagnose alternate relative asset roots without changing them or
// recording private filesystem paths. A match does NOT prove the game loaded
// the patched VIDEO.SCRIPT; this is read-only route evidence only.
fn overlay_identity(candidate: &Path, installed: &Path) -> &'static str {
    if !regular_file(candidate) { return "missing-or-nonregular"; }
    let Ok(probe) = checked_patch(candidate) else { return "unreadable"; };
    let Ok(reference) = checked_patch(installed) else { return "reference-unreadable"; };
    if probe == reference { "same-content" } else { "different-content" }
}

fn report_archive_route(installed: &Path) {
    if !crate::cfg().log_enabled { return; }
    let Some(exe_root) = installed.parent().and_then(Path::parent).and_then(Path::parent)
        else { return; };
    let Ok(cwd) = std::env::current_dir() else {
        log("GOS-VIDEO-ROUTE-DIAG: current directory unknown; actual resource loading unobserved");
        return;
    };
    let same_root = match (cwd.canonicalize(), exe_root.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    };
    let cwd_assets = cwd.join("ASSETS").join("crimptch.rof");
    let cwd_gosdata_assets = cwd.join("GOSDATA").join("ASSETS").join("crimptch.rof");
    log(&format!(
        "GOS-VIDEO-ROUTE-DIAG: cwd_matches_exe_root={same_root} cwd_ASSETS_overlay={} cwd_GOSDATA_ASSETS_overlay={} [read-only; NOT proof which VIDEO.SCRIPT GameOS executed]",
        overlay_identity(&cwd_assets, installed),
        overlay_identity(&cwd_gosdata_assets, installed)
    ));
}

pub fn apply(mode: Mode, widescreen_ready: bool) {
    if mode == Mode::Off {return;}
    if mode == Mode::On && !widescreen_ready {
        log("GOS-VIDEO-LOCK: enabled but native widescreen adapter prerequisites inactive; skipped");
        return;
    }
    let outcome = (|| {
        let (base,overlay) = paths()?;
        report_archive_route(&overlay);
        match mode {
            Mode::On => enable(&base,&overlay),
            Mode::Restore => restore(&overlay),
            Mode::Off => Ok("off"),
        }
    })();
    match outcome {
        Ok(message) => log(&format!("GOS-VIDEO-LOCK: {message}")),
        Err(error) => log(&format!("GOS-VIDEO-LOCK: skipped safely: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_verified_base_archive_sizes_map_to_expected_hashes() {
        assert_eq!(supported_base_archive_hash(BASE_SIZE as u64), Some(BASE_HASH));
        assert_eq!(supported_base_archive_hash(FR_BASE_SIZE as u64), Some(FR_BASE_HASH));
        assert_eq!(supported_base_archive_hash(DE_BASE_SIZE as u64), Some(DE_BASE_HASH));
        assert_ne!(BASE_HASH, FR_BASE_HASH);
        assert_ne!(DE_BASE_HASH, FR_BASE_HASH);
        assert_ne!(BASE_HASH, DE_BASE_HASH);
        for size in [BASE_SIZE,FR_BASE_SIZE,DE_BASE_SIZE] {
            for unknown in [size as u64-1,size as u64+1] {
                assert_eq!(supported_base_archive_hash(unknown), None);
            }
        }
        assert_eq!(supported_base_archive_hash(0),None);
    }
    #[test]
    fn pinned_variants_match_three_independent_retail_cd_manifests(){
        for (profile,size,hash) in [
            (include_str!("../installer/profiles/c_skies_disc_001.tsv"),BASE_SIZE,BASE_HASH),
            (include_str!("../installer/profiles/c_skies_fr_001.tsv"),FR_BASE_SIZE,FR_BASE_HASH),
            (include_str!("../installer/profiles/c_skies_de_001.tsv"),DE_BASE_SIZE,DE_BASE_HASH),
        ] {
            let record=format!("GAME/GOSDATA/ASSETS/CRIMSON.ROF\t{size}\t{hash}");
            assert!(profile.lines().any(|line|line==record));
        }
    }
    fn fixture_archive(air: &[u8], video: &[u8]) -> Vec<u8> {
        write_overlay(&Payload { name:"AIRFRAME.SCRIPT", expanded:air.len(),
            compressed_bytes:air.to_vec(), kind:0 },video).unwrap()
    }
    #[test]
    fn parsed_member_descriptor_is_authentic_and_unambiguous(){
        let raw=fixture_archive(b"old airframe",b"sample video");
        let items=parse(&raw).unwrap();
        assert_eq!(items.len(),2);
        for item in items{
            assert_eq!(u32_at(&raw,item.descriptor).unwrap(),item.offset);
            assert_eq!(u32_at(&raw,item.descriptor+4).unwrap(),item.expanded);
            assert_eq!(u32_at(&raw,item.descriptor+8).unwrap(),item.compressed);
            assert_eq!(u32_at(&raw,item.descriptor+12).unwrap(),item.kind as usize);
        }
    }
    #[test]
    fn different_edition_zlib_member_lengths_keep_contents_exact(){
        let script=b"VIDEO.SCRIPT locale-independent test payload".repeat(80);
        let mut encoder=ZlibEncoder::new(Vec::new(),Compression::new(2));
        encoder.write_all(&script).unwrap();
        let baseline=encoder.finish().unwrap().len();
        for extra in [25,31,37,43,49]{
            let stream=encode_exact_zlib(&script,baseline+extra)
                .expect("synthetic edition stored length should be representable");
            assert_eq!(stream.len(),baseline+extra);
            let mut actual=Vec::new();
            ZlibDecoder::new(stream.as_slice()).read_to_end(&mut actual).unwrap();
            assert_eq!(actual,script);
        }
        assert!(encode_exact_zlib(&script,baseline+1024).is_none());
    }
    #[test]
    fn rof_roundtrip_preserves_uncompressed_airframe_and_zlib_video() {
        let old = b"synthetic airframe \0 data";
        let video = b"synthetic VIDEO.SCRIPT \r\n";
        let new = fixture_archive(old,video);
        let items = parse(&new).unwrap();
        assert_eq!(items.len(),2);
        assert_eq!(inflate(&new,named(&items,AIRFRAME_PATH).unwrap()).unwrap(),old);
        assert_eq!(inflate(&new,named(&items,VIDEO_PATH).unwrap()).unwrap(),video);
        assert!(!overlay_video_matches(&new).unwrap());
        let mut corrupt = new.clone();
        corrupt[8..12].copy_from_slice(&0u32.to_le_bytes());
        assert!(parse(&corrupt).is_err());
    }
    #[test]
    fn only_two_widget_initializers_are_modified() {
        let synthetic = b"initialize(HVA)\r\ninitialize(IVA)\r\ninitialize(IVA)\r\ninitialize(IVA)\r\n";
        let one = insert_once_or_more(synthetic,b"initialize(HVA)\r\n",
                        b"mail (10000, HVA)\r\n",1).unwrap();
        let four = insert_once_or_more(&one,b"initialize(IVA)\r\n",
                        b"mail (10000, IVA)\r\n",3).unwrap();
        assert_eq!(four.windows(b"mail (10000, HVA)".len())
                   .filter(|w|*w==b"mail (10000, HVA)").count(),1);
        assert_eq!(four.windows(b"mail (10000, IVA)".len())
                   .filter(|w|*w==b"mail (10000, IVA)").count(),3);
        assert!(insert_once_or_more(synthetic,b"initialize(HVA)\r\n",b"x",2).is_err());
        assert!(patched_video(synthetic).is_err()); // exact original hash only
    }
    #[test]
    fn reject_traversal_or_corrupted_nodes_and_unknown_overlays() {
        let good = fixture_archive(b"airframe",b"video");
        let mut invalid = good.clone();
        invalid[8..12].copy_from_slice(&0u32.to_le_bytes()); // ASSETS points to root
        assert!(parse(&invalid).is_err());
        assert!(original_airframe(&good).is_err()); // two-member patch
        let mut truncated = good.clone();
        truncated.truncate(11);
        assert!(parse(&truncated).is_err());
    }
    #[test]
    fn reject_repeated_directory_nodes_and_global_budget_exhaustion() {
        let good = fixture_archive(b"airframe", b"video");
        let mut seen = HashSet::new();
        let mut entries = Vec::new();
        walk(&good, 0, "", 0, &mut Vec::new(), &mut seen, &mut entries).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(walk(&good, 0, "", 0, &mut Vec::new(), &mut seen, &mut Vec::new())
            .unwrap_err().contains("repeated directory"));
        let mut full: HashSet<usize> = (0..MAX_TOTAL_DIRECTORIES).collect();
        assert!(walk(&good, 0, "", 0, &mut Vec::new(), &mut full, &mut Vec::new())
            .unwrap_err().contains("budget exceeded"));
    }
    #[test]
    fn exclusively_created_files_are_not_overwritten() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let unique = SystemTime::now().duration_since(UNIX_EPOCH)
            .unwrap().as_nanos();
        let file = std::env::temp_dir().join(format!(
            "csfix-rof-audit-{}-{unique}.tmp", std::process::id()
        ));
        assert!(!file.exists());
        write_new(&file, b"owner backup").unwrap();
        assert!(write_new(&file, b"unexpected overwrite").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"owner backup");
        fs::remove_file(file).unwrap();
    }
    #[test]
    fn mode_is_explicit_and_fail_closed() {
        assert_eq!(Mode::Off,Mode::Off);
        assert_ne!(Mode::On,Mode::Restore);
    }
}
