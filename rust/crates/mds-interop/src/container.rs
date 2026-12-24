//! JSON glTF と GLB の単一バッファを共通化。ネットワーク参照は行わない。
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use gltf::binary::{Glb, Header};
use std::borrow::Cow;

const PREFIX: &str = "data:application/octet-stream;base64,";

/// `bytes` は [`export::encode`] の GLB。
pub fn unpack(bytes: &[u8]) -> Result<Vec<u8>> {
    let glb = Glb::from_slice(bytes)?;
    let mut doc: Value = serde_json::from_slice(&glb.json)?;
    let bin = glb.bin.context("BINなし")?;
    let n = doc["buffers"][0]["byteLength"]
        .as_u64()
        .context("サイズなし")? as usize;
    let bin = bin.get(..n).context("BIN不足")?;
    // BIN を JSON の値にすると、その書出しの途中で止められない。空の uri に後から足す。
    doc["buffers"][0]["uri"] = json!(PREFIX);
    let mut text = doc.to_string();
    let open = format!("\"uri\":\"{PREFIX}");
    let rest = text.split_off(text.find(&open).context("uriなし")? + open.len());
    text.reserve_exact(bin.len().div_ceil(3) * 4 + rest.len());
    for (i, piece) in bin.chunks(PIECE).enumerate() {
        step(i * PIECE, n)?;
        STANDARD.encode_string(piece, &mut text);
    }
    text += &rest;
    Ok(text.into_bytes())
}

/// 結果もエラーも、全体を一度に復号したときと同じ。
fn decode(payload: &str) -> Result<Vec<u8>> {
    let mut bin = Vec::with_capacity(payload.len() / 4 * 3);
    for (i, piece) in payload.as_bytes().chunks(PIECE / 3 * 4).enumerate() {
        check()?;
        // 途中に詰め物があると、ここまでの長さが足りない。
        if bin.len() != i * PIECE || STANDARD.decode_vec(piece, &mut bin).is_err() {
            return Ok(STANDARD.decode(payload)?);
        }
    }
    Ok(bin)
}

pub fn pack(src: &Path, data: &[u8]) -> Result<Vec<u8>> {
    let mut doc: Value = serde_json::from_slice(data)?;
    let buffers = doc["buffers"].as_array_mut().context("buffersなし")?;
    ensure!(buffers.len() == 1, "単一バッファのglTFが必要です");
    let buffer = buffers[0].as_object_mut().context("不正なバッファ")?;
    let uri = buffer.remove("uri").context("uriなし")?;
    let uri = uri.as_str().context("不正なuri")?;
    let bin = if let Some(payload) = uri
        .strip_prefix(PREFIX)
        .or_else(|| uri.strip_prefix("data:application/gltf-buffer;base64,"))
    {
        decode(payload)?
    } else {
        let base = src.canonicalize()?;
        let base = base.parent().context("親ディレクトリなし")?;
        ensure!(
            !uri.contains([':', '\\']) && Path::new(uri).is_relative(),
            "相対パスのBINのみ対応"
        );
        let path = real(&base.join(uri))?;
        ensure!(
            path.starts_with(base) && suffix(&path) == "bin",
            "読み込み範囲外のバッファ"
        );
        load(&path)?
    };
    ensure!(
        buffer.get("byteLength").and_then(Value::as_u64) == Some(bin.len() as u64),
        "BINサイズ不一致"
    );
    Ok(Glb {
        header: Header {
            magic: *b"glTF",
            version: 2,
            length: 0,
        },
        json: Cow::Owned(serde_json::to_vec(&doc)?),
        bin: Some(Cow::Owned(bin)),
    }
    .to_vec()?)
}
