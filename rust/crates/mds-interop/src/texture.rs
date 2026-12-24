//! PMX 向けの画像を保存する。16 bit PNG の互換コピーは明示的な指定時のみ作る。
use super::*;
use image::{codecs::png::PngDecoder, ColorType, DynamicImage, ImageDecoder, ImageFormat};
use std::{collections::BTreeSet, io::Cursor};

fn reduce_png(data: &[u8]) -> Result<Option<Vec<u8>>> {
    let decoder = PngDecoder::new(Cursor::new(data))?;
    let color = decoder.color_type();
    if color.bits_per_pixel() <= u16::from(color.channel_count()) * 8 {
        return Ok(None);
    }
    ensure!(!decoder.is_apng()?, "アニメーション PNG は変換できません");
    ensure!(
        decoder.total_bytes() <= 256 << 20,
        excess("展開後の PNG が 256 MiB を超えます")
    );
    let src = DynamicImage::from_decoder(decoder)?;
    // ガンマ変換せず各成分を 0～255 に丸める。アルファも独立に変換する。
    let img = match color {
        ColorType::L16 => DynamicImage::ImageLuma8(src.into_luma8()),
        ColorType::La16 => DynamicImage::ImageLumaA8(src.into_luma_alpha8()),
        ColorType::Rgb16 => DynamicImage::ImageRgb8(src.into_rgb8()),
        ColorType::Rgba16 => DynamicImage::ImageRgba8(src.into_rgba8()),
        _ => bail!("未対応の PNG 色形式"),
    };
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png)?;
    Ok(Some(out.into_inner()))
}

/// 既存モデルでは変換した画像のパスだけを更新する。新規 PMX では埋め込み画像をすべて展開する。
/// 返すのは PMX と、先に書く画像と、同じ内容で既にあった画像。
pub(super) fn pmx(
    mut model: Pmx,
    dst: &Path,
    images: Option<Vec<(String, Vec<u8>)>>,
    png8: bool,
) -> Result<(Vec<u8>, Files, Vec<PathBuf>)> {
    let dir = directory(dst).canonicalize()?;
    let mut pending = BTreeMap::new();
    let mut reused = BTreeSet::new();
    let mut bytes = 0_usize;
    let mut queue = |name: &mut PmxText, data: Vec<u8>, embedded: bool| -> Result<()> {
        check()?;
        let (data, converted) = if png8 && suffix(Path::new(&name.text)) == "png" {
            let (data, reduced) = aside(move || {
                let reduced = reduce_png(&data);
                (data, reduced)
            })?;
            (data, reduced.with_context(|| name.text.clone())?)
        } else {
            (data, None)
        };
        let buf = if let Some(buf) = converted {
            let file = format!("mds-{}.png", fingerprint(&buf)?);
            tell(Note::PngReduced {
                name: name.text.clone(),
                file: file.clone(),
            });
            *name = text(&file);
            if model.globals[0] == 1 {
                name.raw = file.into_bytes();
            }
            buf
        } else if embedded {
            data
        } else {
            return Ok(());
        };
        // 書き出す名前は自分で生成したハッシュ名だけに制限する。
        let ext = suffix(Path::new(&name.text));
        ensure!(
            matches!(ext.as_str(), "jpg" | "png")
                && name.text == format!("mds-{}.{ext}", fingerprint(&buf)?),
            "テクスチャ名が内容と一致しません"
        );
        let target = dir.join(&name.text);
        if target.exists() {
            ensure!(load(&target)? == buf, "テクスチャ名が衝突しました");
            reused.insert(target);
        } else if let std::collections::btree_map::Entry::Vacant(slot) = pending.entry(target) {
            bytes += buf.len();
            ensure!(
                bytes <= 512 << 20,
                excess("テクスチャの合計が 512 MiB を超えます")
            );
            slot.insert(buf);
        }
        Ok(())
    };
    if let Some(images) = images {
        ensure!(
            images.len() == model.textures.len(),
            "埋め込み画像の数が一致しません"
        );
        for (name, (file, buf)) in model.textures.iter_mut().zip(images) {
            ensure!(name.text == file, "埋め込み画像の名前が一致しません");
            queue(name, buf, true)?;
        }
    } else if png8 {
        for name in &mut model.textures {
            if suffix(Path::new(&name.text)) != "png" {
                continue;
            }
            let path = real(&dir.join(name.text.replace('\\', "/")))?;
            ensure!(
                path.starts_with(&dir) && path.is_file(),
                "許可されない PNG 参照"
            );
            queue(name, load(&path)?, false)?;
        }
    }
    Ok((
        aside(move || model.write())??,
        pending.into_iter().collect(),
        reused.into_iter().collect(),
    ))
}
