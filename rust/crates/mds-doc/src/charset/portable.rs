use encoding_rs::SHIFT_JIS;

/// WideCharToMultiByte(932, 0) で既定文字にならず、WHATWG の Shift_JIS
/// エンコーダーと異なる箇所。外字以外は対応する CP932 の文字に寄せる。
fn best_fit(c: char) -> char {
    match c {
        '¡' => '!',
        '¢' => '￠',
        '£' => '￡',
        '¥' => '\\',
        '¦' => '|',
        '©' => 'c',
        'ª' => 'a',
        '«' => '≪',
        '¬' => '￢',
        '\u{ad}' => '-',
        '®' => 'R',
        '¯' => '￣',
        '²' => '2',
        '³' => '3',
        'µ' => 'μ',
        '·' => '・',
        '¸' => '，',
        '¹' => '1',
        'º' => 'o',
        '»' => '≫',
        'À'..='Æ' => 'A',
        'Ç' => 'C',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ð' => 'D',
        'Ñ' => 'N',
        'Ò'..='Ö' | 'Ø' => 'O',
        'Ù'..='Ü' => 'U',
        'Ý' => 'Y',
        'Þ' => 'T',
        'ß' => 's',
        'à'..='æ' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ð' => 'd',
        'ñ' => 'n',
        'ò'..='ö' | 'ø' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        'þ' => 't',
        'ゔ' => 'ヴ',
        _ => c,
    }
}

pub(super) fn encode(text: &str, dest: &mut [u8]) {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4];
    let mut failed = false;
    let mut first_best_fit = None;
    for c in text.chars() {
        match c {
            // Windows の外字。先頭バイト F0..F9、後続は 7F を飛ばす 188 通り。
            '\u{e000}'..='\u{e757}' => {
                let offset = c as u32 - 0xe000;
                let trail = 0x40 + (offset % 188) as u8;
                raw.extend([0xf0 + (offset / 188) as u8, trail + u8::from(trail >= 0x7f)]);
            }
            '\u{f8f0}' => raw.push(0xa0),
            '\u{f8f1}'..='\u{f8f3}' => raw.push(0xfd + (c as u32 - 0xf8f1) as u8),
            // WHATWG のみが暗黙に別の文字に写す 2 例。
            '‾' | '−' => {
                failed = true;
                break;
            }
            _ => {
                let mapped = best_fit(c);
                if mapped != c {
                    first_best_fit.get_or_insert(raw.len());
                }
                let (bytes, _, bad) = SHIFT_JIS.encode(mapped.encode_utf8(&mut buf));
                if bad {
                    failed = true;
                    break;
                }
                raw.extend_from_slice(&bytes);
            }
        }
    }
    // Windows の ACP/OEM は存在しない。代替変換の最後の候補 JPN は
    // 一次変換で使った近似を認めず、最初の近似文字でも失敗する。
    if let (true, Some(at)) = (failed, first_best_fit) {
        raw.truncate(at);
    }
    // 失敗時は接頭辞の書き込み後に先頭が NUL に戻る。幅が先に尽きれば切り詰める。
    if failed && raw.len() <= dest.len() {
        dest[..raw.len()].copy_from_slice(&raw);
        dest[0] = 0;
    } else {
        super::put(dest, &raw);
    }
}
