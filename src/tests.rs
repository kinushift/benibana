// --------------------------------テスト---------------------------------

use crate::{
    sanitize_line, sanitize_nfkc_jp_line, sanitize_nfkc_jp_text, sanitize_nfkc_line,
    sanitize_nfkc_text, sanitize_text,
};

#[test]
fn normal_test() {
    let true_text = "葛\u{E0100}";
    let flag_text = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}";
    let line_break = "a\u{2028}b";
    let normal_znj = "❤\u{FE0F}\u{200D}🔥";

    // 正規処理
    assert_eq!(
        sanitize_line(true_text.to_string(), 32),
        Ok(true_text.to_string())
    );

    // 旗正規処理
    assert_eq!(
        sanitize_line(flag_text.to_string(), 32),
        Ok(flag_text.to_string())
    );

    assert_eq!(
        sanitize_text(line_break.to_string(), 32),
        Ok("a\nb".to_string())
    );

    assert_eq!(
        sanitize_text(normal_znj.to_string(), 32),
        Ok(normal_znj.to_string())
    );
}

#[test]
fn too_long() {
    let long_text = "a".repeat(33);
    let long_text2 = format!("あ{}い", " ".repeat(64));
    // エラー処理
    assert_eq!(
        sanitize_text(long_text, 32),
        Err(crate::BenibanaError::TooLong)
    );

    assert_eq!(
        sanitize_text(long_text2, 32),
        Err(crate::BenibanaError::TooLong)
    );
}

#[test]
fn empty() {
    let empty_text = "\u{3164}";

    assert_eq!(
        sanitize_text(empty_text.to_string(), 32),
        Err(crate::BenibanaError::Empty)
    );
}

#[test]
fn invalid_tag() {
    let malicious_text = "\u{E0061}a\u{E0061}";
    let malicious_text2 = "a\u{E0100}b";
    let malicious_text3 = "葛\u{E0100}\u{E0100}";
    let malicious_text4 = "\u{200C}a";
    let malicious_text5 = "a\u{200C}\u{200D}";
    let malicious_text6 = "a\u{FE0F}\u{200C}\u{FE0F}";

    // 悪意ある文字列(正常であればInvalidCharacterとなる)
    assert_eq!(
        sanitize_text(malicious_text.to_string(), 32),
        Err(crate::BenibanaError::InvalidCharacter)
    );

    assert_eq!(
        sanitize_text(malicious_text2.to_string(), 32),
        Err(crate::BenibanaError::InvalidCharacter)
    );

    assert_eq!(
        sanitize_text(malicious_text3.to_string(), 32),
        Err(crate::BenibanaError::InvalidCharacter)
    );

    assert_eq!(
        sanitize_text(malicious_text4.to_string(), 32),
        Err(crate::BenibanaError::InvalidCharacter)
    );

    assert_eq!(
        sanitize_text(malicious_text5.to_string(), 32),
        Err(crate::BenibanaError::InvalidCharacter)
    );

    assert_eq!(
        sanitize_text(malicious_text6.to_string(), 32),
        Err(crate::BenibanaError::InvalidCharacter)
    );
}

#[test]
fn normalize_test() {
    let katakana_new_line = "スシ\n";
    let katakana = "スシ";
    let kumimozi = "㍿";
    let kiteimozi = "株式会社";

    assert_eq!(
        sanitize_nfkc_text(katakana_new_line.to_string(), 32),
        Ok(katakana.to_string())
    );

    assert_eq!(
        sanitize_nfkc_line(kumimozi.to_string(), 32),
        Ok(kiteimozi.to_string())
    );
}

#[test]
fn normalize_jp_test() {
    let katakana_1 = "ｽｼ\n";
    let hiragana_1 = "すし";
    let katakana_2 = "テンプラ";
    let hiragana_2 = "てんぷら";

    assert_eq!(
        sanitize_nfkc_jp_text(katakana_1.to_string(), 32),
        Ok(hiragana_1.to_string())
    );

    assert_eq!(
        sanitize_nfkc_jp_line(katakana_2.to_string(), 32),
        Ok(hiragana_2.to_string())
    );
}
