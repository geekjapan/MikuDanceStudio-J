//! D3DX9 が拡張子に依存せず読み込む画像。MME の計画だけならヘッダーを読む。

mod radiance;
pub use radiance::Radiance;

#[cfg(feature = "pixels")]
mod dds;
#[cfg(feature = "pixels")]
mod picture;
#[cfg(feature = "pixels")]
pub use picture::{decode, Error};
#[cfg(feature = "pixels")]
pub use radiance::decode_hdr;
