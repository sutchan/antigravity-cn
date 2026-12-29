// src/zip.rs v2.0.1
// 无第三方压缩封装的确定性 ZIP 打包器（raw deflate + UTF-8 文件名 + 固定时间戳），用于生成可复现的源码分发包。

use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::Write;

const DOS_TIME: u16 = 0;
const DOS_DATE: u16 = ((2026 - 1980) << 9) | (12 << 5) | 26;

pub struct ZipEntry {
    pub name: String,
    pub data: Vec<u8>,
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc = table[((crc ^ (*byte as u32)) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xffff_ffff
}

// 压缩失败时返回 None，由调用方退回 method=0（stored）以免头与方法不一致
fn deflate_raw(data: &[u8]) -> Option<Vec<u8>> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data).ok()?;
    encoder.finish().ok()
}

fn local_header(name_len: usize, method: u16, crc: u32, comp_size: u32, raw_size: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity(30);
    buf.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    buf.extend_from_slice(&20u16.to_le_bytes());
    buf.extend_from_slice(&0x0800u16.to_le_bytes());
    buf.extend_from_slice(&method.to_le_bytes());
    buf.extend_from_slice(&DOS_TIME.to_le_bytes());
    buf.extend_from_slice(&DOS_DATE.to_le_bytes());
    buf.extend_from_slice(&crc.to_le_bytes());
    buf.extend_from_slice(&comp_size.to_le_bytes());
    buf.extend_from_slice(&raw_size.to_le_bytes());
    buf.extend_from_slice(&(name_len as u16).to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf
}

fn central_header(
    name_len: usize,
    method: u16,
    crc: u32,
    comp_size: u32,
    raw_size: u32,
    offset: u32,
) -> Vec<u8> {
    let mut buf = Vec::with_capacity(46);
    buf.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
    buf.extend_from_slice(&20u16.to_le_bytes());
    buf.extend_from_slice(&20u16.to_le_bytes());
    buf.extend_from_slice(&0x0800u16.to_le_bytes());
    buf.extend_from_slice(&method.to_le_bytes());
    buf.extend_from_slice(&DOS_TIME.to_le_bytes());
    buf.extend_from_slice(&DOS_DATE.to_le_bytes());
    buf.extend_from_slice(&crc.to_le_bytes());
    buf.extend_from_slice(&comp_size.to_le_bytes());
    buf.extend_from_slice(&raw_size.to_le_bytes());
    buf.extend_from_slice(&(name_len as u16).to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&offset.to_le_bytes());
    buf
}

pub fn create_zip(entries: &[ZipEntry]) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let mut offset: u32 = 0;
    for entry in entries {
        let name = entry
            .name
            .replace('\\', "/")
            .trim_start_matches('/')
            .to_string();
        let name_bytes = name.as_bytes();
        let raw = &entry.data;
        let deflated = deflate_raw(raw);
        let (method, stored) = match &deflated {
            Some(data) => (8u16, data.as_slice()),
            None => (0u16, raw.as_slice()),
        };
        let crc = crc32(raw);
        let local = local_header(
            name_bytes.len(),
            method,
            crc,
            stored.len() as u32,
            raw.len() as u32,
        );
        body.extend_from_slice(&local);
        body.extend_from_slice(name_bytes);
        body.extend_from_slice(stored);
        central.extend_from_slice(&central_header(
            name_bytes.len(),
            method,
            crc,
            stored.len() as u32,
            raw.len() as u32,
            offset,
        ));
        central.extend_from_slice(name_bytes);
        offset = offset
            .wrapping_add(local.len() as u32)
            .wrapping_add(name_bytes.len() as u32)
            .wrapping_add(stored.len() as u32);
    }
    let mut eocd = Vec::with_capacity(22);
    eocd.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    eocd.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    eocd.extend_from_slice(&(central.len() as u32).to_le_bytes());
    eocd.extend_from_slice(&offset.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    let mut out = Vec::with_capacity(body.len() + central.len() + eocd.len());
    out.extend_from_slice(&body);
    out.extend_from_slice(&central);
    out.extend_from_slice(&eocd);
    out
}
