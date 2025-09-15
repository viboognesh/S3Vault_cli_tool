use base64::{Engine as _, engine::general_purpose::STANDARD};
use reqwest::blocking::{Body, Client};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::{fs, process};

#[derive(Serialize)]
struct LambdaDownloadRequest {
    s3_key: String,
    password: String,
}

#[derive(Deserialize)]
struct LambdaDownloadResponse {
    base64_string: String,
    file_path: String,
}

pub fn download_file(file_uuid: String, password: String) {
    let payload = LambdaDownloadRequest {
        s3_key: file_uuid,
        password,
    };
    let payload = serde_json::to_value(&payload).unwrap();
    let download_url = env::var("DOWNLOAD_URL").expect("DOWNLOAD_URL not set");

    let client = Client::new();
    let response = client
        .post(download_url)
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

    let response_json: LambdaDownloadResponse = response
        .json()
        .map_err(|e| {
            eprintln!("Failed to parse response json: {}", e.to_string());
            process::exit(1)
        })
        .unwrap();

    let path = Path::new(&response_json.file_path);
    let file_content_bytes = STANDARD
        .decode(response_json.base64_string)
        .map_err(|e| {
            eprintln!(
                "Failed to decode base64 received from lambda function: {}",
                e.to_string()
            );
            process::exit(1)
        })
        .unwrap();

    let _ = fs::write(path, file_content_bytes)
        .map_err(|e| {
            eprintln!("Failed to write the data on to the file: {}", e.to_string());
            process::exit(1)
        })
        .unwrap();

    eprintln!(
        "Successfully saved the file content on {:?}",
        path.file_name().unwrap()
    );
}
