use yubisha::{InputError, derive_salt};

const LIMIT: usize = 256;

#[test]
fn derives_the_versioned_domain_separated_salt() {
    assert_eq!(
        derive_salt("abc", LIMIT).unwrap(),
        [
            0xbf, 0xed, 0x55, 0x0c, 0x3d, 0xb4, 0xce, 0xad, 0x9f, 0x05, 0x23, 0x93, 0x38, 0x75,
            0x03, 0xf0, 0xfb, 0xdc, 0x4d, 0x07, 0x9c, 0xba, 0xac, 0xaf, 0xde, 0xc2, 0x2d, 0xcb,
            0x5b, 0xe7, 0x50, 0x72,
        ]
    );
}

#[test]
fn canonically_equivalent_text_produces_the_same_salt() {
    assert_eq!(derive_salt("é", LIMIT), derive_salt("e\u{301}", LIMIT));
}

#[test]
fn enforces_the_limit_after_nfc_normalization() {
    assert!(derive_salt("é", 1).is_ok());
    assert!(derive_salt("e\u{301}", 1).is_ok());
    assert_eq!(derive_salt("ab", 1), Err(InputError::TooLong { limit: 1 }));
}

#[test]
fn preserves_case_and_whitespace() {
    let expected = derive_salt("abc", LIMIT).unwrap();

    assert_ne!(derive_salt("ABC", LIMIT).unwrap(), expected);
    assert_ne!(derive_salt(" abc", LIMIT).unwrap(), expected);
    assert_ne!(derive_salt("abc ", LIMIT).unwrap(), expected);
}

#[test]
fn accepts_exactly_the_configured_maximum() {
    assert!(derive_salt(&"a".repeat(LIMIT), LIMIT).is_ok());
    assert_eq!(
        derive_salt(&"a".repeat(LIMIT + 1), LIMIT),
        Err(InputError::TooLong { limit: LIMIT })
    );
}
