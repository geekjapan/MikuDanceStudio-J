//! D3DX9 が拡張子に依存せず読み込む画像。MME の計画だけならヘッダーを読む。

mod radiance;
pub use radiance::Radiance;
mod size;
pub use size::decoded_size;

/// 画像ファイルを読む。エージェントが加えた素材では、展開後の大きさも復号の前に調べる。
pub fn read(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    let bytes = mds_formats::path::read(path)?;
    mds_formats::path::check_image(path, || decoded_size(&bytes))?;
    Ok(bytes)
}

#[cfg(feature = "pixels")]
mod dds;
#[cfg(feature = "pixels")]
mod picture;
#[cfg(feature = "pixels")]
pub use picture::{decode, Error};
#[cfg(feature = "pixels")]
pub use radiance::decode_hdr;
