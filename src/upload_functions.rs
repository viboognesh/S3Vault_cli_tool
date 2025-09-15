use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{self, Aes256Gcm, Key, Nonce}; // AES-GCM with 256-bit key
use argon2::Argon2;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use rand::{RngCore, rng};
use reqwest::blocking::{Body, Client};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;
use std::{fs, process};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EncryptionError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Cryptographic error: {0}")]
    Crypto(String),
    #[error("Password hashing error: {0}")]
    PasswordHash(String),
}

impl From<aes_gcm::Error> for EncryptionError {
    fn from(err: aes_gcm::Error) -> Self {
        EncryptionError::Crypto(err.to_string())
    }
}

impl From<argon2::password_hash::Error> for EncryptionError {
    fn from(err: argon2::password_hash::Error) -> Self {
        EncryptionError::PasswordHash(err.to_string())
    }
}

pub fn encrypt_file_with_password<P: AsRef<Path>>(
    file_path: P,
    password: &str,
) -> Result<String, EncryptionError> {
    let file_bytes = fs::read(&file_path)?;

    let mut salt_bytes = [0u8; 16];
    rng().fill_bytes(&mut salt_bytes);

    let mut key = [0u8; 32]; // Can be any desired size
    Argon2::default()
        .hash_password_into(password.as_bytes(), &salt_bytes, &mut key)
        .map_err(|e| EncryptionError::PasswordHash(e.to_string()))?;
    let key: &Key<Aes256Gcm> = &key.into();

    let mut nonce_bytes = [0u8; 12];
    rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let cipher = Aes256Gcm::new(key);
    let ciphertext = cipher.encrypt(nonce, file_bytes.as_ref())?;

    let mut result = Vec::new();
    result.extend_from_slice(&salt_bytes); // 16 bytes
    result.extend_from_slice(&nonce_bytes); // 12 bytes
    result.extend_from_slice(&ciphertext); // remaining bytes

    Ok(STANDARD.encode(result))
}

fn default_s3_key() -> String {
    String::new()
}

#[derive(Deserialize)]
struct LambdaResponse {
    success: bool,
    #[serde(default = "default_s3_key")]
    s3_key: String,
    message: String,
}

pub fn upload_file(file_path: String, password: String) {
    let file_path = Path::new(&file_path);
    if !file_path.is_file() {
        eprintln!(
            "Error: The given file path is not valid. It's either not a file or does not exist."
        );
        process::exit(1);
    }
    let encrypted_string = encrypt_file_with_password(&file_path, &password)
        .map_err(|e| {
            eprintln!("Failed to encrypt file because of error: {}", e.to_string());
            process::exit(1)
        })
        .unwrap();

    let file_name = file_path
        .file_name()
        .expect("The given file path doesn't have a valid file name")
        .to_string_lossy()
        .to_string();

    let payload = json!({"file_content_bytes":encrypted_string,"file_name":file_name});
    let upload_url = env::var("UPLOAD_URL").expect("UPLOAD_URL not set");
    let client = Client::new();
    let response = client
        .post(upload_url)
        .header("Content-Type", "application/json")
        .body(Body::from(payload.to_string()))
        .send()
        .map_err(|e| {
            eprintln!(
                "Error while making request to lambda function {}",
                e.to_string()
            );
            process::exit(1)
        })
        .unwrap();

    let response_json: LambdaResponse = response
        .json()
        .map_err(|e| {
            eprintln!("Failed to parse response json: {}", e.to_string());
            process::exit(1)
        })
        .unwrap();

    if response_json.success {
        eprintln!(
            "Please store the given file path uuid safely to retrieve the file later. \nFile Path UUID: {}",
            response_json.s3_key
        );
    } else {
        eprintln!("{}", response_json.message);
    }
}
