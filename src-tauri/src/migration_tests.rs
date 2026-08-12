use super::*;
use aes::cipher::BlockEncryptMut;
use cbc::cipher::block_padding::Pkcs7;

#[test]
fn decrypts_the_current_electron_format() {
    let key = [7_u8; 32];
    let iv = [9_u8; 16];
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch("CREATE TABLE library(key TEXT PRIMARY KEY,value TEXT NOT NULL); INSERT INTO library VALUES('games','[]');").unwrap();
    let data = connection.serialize(MAIN_DB).unwrap().to_vec();
    let mut buffer = vec![0; data.len() + 16];
    buffer[..data.len()].copy_from_slice(&data);
    let encrypted = cbc::Encryptor::<Aes256>::new_from_slices(&key, &iv)
        .unwrap()
        .encrypt_padded_mut::<Pkcs7>(&mut buffer, data.len())
        .unwrap();
    let mut file = iv.to_vec();
    file.extend_from_slice(encrypted);
    let store = decode_store(&file, hex::encode(key).as_bytes(), "library").unwrap();
    assert_eq!(store.get("games"), Some(&Value::Array(vec![])));
}

#[test]
fn normalizes_electron_rating_scale() {
    assert_eq!(legacy_rating(84.7), Some(8.47));
    assert_eq!(legacy_rating(8.2), Some(8.2));
    assert_eq!(legacy_rating(101.0), None);
}
