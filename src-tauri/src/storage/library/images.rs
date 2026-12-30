use super::*;

/// Returns the original PNG bytes of an image frozen for at least one plan/session pin,
/// re-checking its SHA-256 fingerprint.
pub fn frozen_image(conn: &Connection, hash: &str) -> StoreResult<Vec<u8>> {
    if !is_sha256(hash) {
        return Err(StoreError::Domain("图片指纹格式不正确。"));
    }
    let bytes: Vec<u8> = conn
        .query_row(
            "SELECT a.bytes FROM library_frozen_asset fa \
             JOIN library_asset a ON a.sha256 = fa.asset_sha256 WHERE fa.asset_sha256 = ?1",
            [hash],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(StoreError::NotFound(
            "找不到冻结的示意图，请检查动作库或历史记录。",
        ))?;
    if sha256_hex(&bytes) != hash {
        return Err(StoreError::Domain("冻结示意图指纹校验失败，原数据已保留。"));
    }
    Ok(bytes)
}

pub fn library_image(store: &Store, kind: &str, handle: &str, size: Size) -> StoreResult<Vec<u8>> {
    match kind {
        "frozen" if size == Size::Original => frozen_image(&store.conn, handle),
        "frozen" => {
            store.conn.query_row(
                "SELECT a.thumbnail FROM library_asset a JOIN library_frozen_asset f ON f.asset_sha256=a.sha256 WHERE a.sha256=?1",
                [handle], |row| row.get(0),
            ).map_err(StoreError::from)
        }
        "custom" => {
            if !is_sha256(handle) {
                return Err(StoreError::Domain("图片指纹格式不正确。"));
            }
            let exists: bool = store.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM library_version_asset WHERE asset_sha256 = ?1)",
                [handle],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(StoreError::NotFound("找不到自定义示意图，请刷新动作库。"));
            }
            match size {
                Size::Original => {
                    let (bytes, sha256): (Vec<u8>, String) = store.conn.query_row(
                        "SELECT bytes, sha256 FROM library_asset WHERE sha256 = ?1",
                        [handle],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )?;
                    if sha256_hex(&bytes) != sha256 {
                        return Err(StoreError::Domain(
                            "自定义示意图指纹校验失败，原数据已保留。",
                        ));
                    }
                    Ok(bytes)
                }
                Size::Thumbnail => store
                    .conn
                    .query_row(
                        "SELECT thumbnail FROM library_asset WHERE sha256 = ?1",
                        [handle],
                        |row| row.get(0),
                    )
                    .map_err(StoreError::from),
            }
        }
        _ => Err(StoreError::Domain("不支持的图片类型。")),
    }
}
