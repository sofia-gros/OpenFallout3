use crate::wv_b35::m17::*;

#[test]
fn token_extraction() {
    let mut stream = TokenStream::new(b"   hello world".to_vec());
    let token = read_token(&mut stream);
    assert_eq!(token, b"hello\0".to_vec());
    let token2 = read_token(&mut stream);
    assert_eq!(token2, b"world\0".to_vec());
    let mut empty = TokenStream::new(b"   ".to_vec());
    assert_eq!(read_token(&mut empty), vec![0]);
}
