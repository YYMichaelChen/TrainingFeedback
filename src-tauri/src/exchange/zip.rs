use super::{MAX_BUNDLE_BYTES, MAX_ZIP_ENTRIES};

// ---------------------------------------------------------------------------
// Stored (uncompressed) ZIP writer: deterministic, path-checked, bounded
// ---------------------------------------------------------------------------

pub struct ZipEntry {
    pub path: String,
    pub bytes: Vec<u8>,
}

fn valid_zip_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// Stored ZIP: two names, local and central headers per entry, plus end record.
pub fn zip_size(entries: &[ZipEntry]) -> Result<usize, &'static str> {
    if entries.len() > MAX_ZIP_ENTRIES {
        return Err("导出文件数量超过上限。");
    }
    let mut seen = std::collections::HashSet::new();
    for entry in entries {
        if !valid_zip_path(&entry.path) || !seen.insert(entry.path.as_str()) {
            return Err("导出包内文件路径无效或重复。");
        }
        if entry.path.len() > u16::MAX as usize {
            return Err("导出包内文件路径过长。");
        }
    }
    entries.iter().try_fold(22usize, |total, entry| {
        total
            .checked_add(76 + 2 * entry.path.len())
            .and_then(|n| n.checked_add(entry.bytes.len()))
            .filter(|size| *size <= MAX_BUNDLE_BYTES)
            .ok_or("导出包超过 128 MiB 上限，请减少训练场次或图片数量。")
    })
}

pub fn write_zip(
    writer: &mut impl std::io::Write,
    entries: &[ZipEntry],
    modified: chrono::DateTime<chrono::Utc>,
) -> std::io::Result<()> {
    zip_size(entries).map_err(std::io::Error::other)?;
    let year = chrono::Datelike::year(&modified).max(1980) as u32;
    let month = chrono::Datelike::month(&modified);
    let day_of_month = chrono::Datelike::day(&modified);
    let dos_date = (((year.clamp(1980, 2107) - 1980) << 9) | (month << 5) | day_of_month) as u16;
    let dos_time = ((chrono::Timelike::hour(&modified) << 11)
        | (chrono::Timelike::minute(&modified) << 5)
        | (chrono::Timelike::second(&modified) / 2)) as u16;

    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut offset = 0u32;
    for entry in entries {
        out.clear();
        let size = entry.bytes.len() as u32;
        let crc = crc32(&entry.bytes);
        let name = entry.path.as_bytes();

        push_u32(&mut out, 0x0403_4b50);
        push_u16(&mut out, 20);
        push_u16(&mut out, 0x0800);
        push_u16(&mut out, 0);
        push_u16(&mut out, dos_time);
        push_u16(&mut out, dos_date);
        push_u32(&mut out, crc);
        push_u32(&mut out, size);
        push_u32(&mut out, size);
        push_u16(&mut out, name.len() as u16);
        push_u16(&mut out, 0);
        out.extend_from_slice(name);
        writer.write_all(&out)?;
        writer.write_all(&entry.bytes)?;

        push_u32(&mut central, 0x0201_4b50);
        push_u16(&mut central, 20);
        push_u16(&mut central, 20);
        push_u16(&mut central, 0x0800);
        push_u16(&mut central, 0);
        push_u16(&mut central, dos_time);
        push_u16(&mut central, dos_date);
        push_u32(&mut central, crc);
        push_u32(&mut central, size);
        push_u32(&mut central, size);
        push_u16(&mut central, name.len() as u16);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u16(&mut central, 0);
        push_u32(&mut central, 0);
        push_u32(&mut central, offset);
        central.extend_from_slice(name);
        offset += out.len() as u32 + size;
    }
    let central_offset = offset;
    let central_size = central.len() as u32;
    writer.write_all(&central)?;
    out.clear();
    push_u32(&mut out, 0x0605_4b50);
    push_u16(&mut out, 0);
    push_u16(&mut out, 0);
    push_u16(&mut out, entries.len() as u16);
    push_u16(&mut out, entries.len() as u16);
    push_u32(&mut out, central_size);
    push_u32(&mut out, central_offset);
    push_u16(&mut out, 0);
    writer.write_all(&out)
}
