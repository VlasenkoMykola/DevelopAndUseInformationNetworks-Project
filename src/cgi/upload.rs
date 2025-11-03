use std::fs;
use std::env;
use std::path::Path;
use std::path::PathBuf;
use std::io::Write;
use tide::Server;
use tide::{Body, Request, Response, StatusCode};
//use multer::{Multipart, Field};
use multer::Multipart;
//use async_std::prelude::*;
//use futures_util::stream;
//use futures_util::io::BufReader;
//use futures::io::BufReader;
use futures::stream;
//use futures::stream::Stream;
//use futures::stream::{self, StreamExt};
use std::convert::Infallible;
use multer::bytes::Bytes;
//use multer::futures_util::stream;
//use async_std::stream;

use crate::cgi::AppState;

pub fn init(app: &mut Server<AppState>) {
    app.at("/backend/upload").post(handle_upload);
    app.at("/backend/upload/").post(handle_upload);
    app.at("/backend/upload/*").post(handle_upload);
}

pub fn print_endpoints() {
    println!("  POST   /backend/upload/* - upload file at path");
}

async fn handle_upload(mut req: Request<AppState>) -> tide::Result {
    let path_suffix = req
        .url()
        .path()
        .strip_prefix("/backend/upload/")
        .unwrap_or("");
        //.to_string();

    let mut path = PathBuf::new();
    let storage_root = env::var("STORAGE_ROOT").unwrap_or(".".to_string());
    path.push(storage_root);
    path.push(path_suffix);


    let content_type = req.content_type().ok_or_else(|| {
        tide::Error::from_str(StatusCode::BadRequest, "Missing Content-Type header")
    })?;

    let boundary = content_type.param("boundary").ok_or_else(|| {
        tide::Error::from_str(StatusCode::BadRequest, "Missing boundary in Content-Type")
    })?;

    let body = req.body_bytes().await.unwrap_or_default();
    let stream = stream::once(async move { Result::<Bytes, Infallible>::Ok(Bytes::from(body)) });
    //let stream = stream::iter(body.unwrap_or_default().into_iter().map(Ok));
    let mut multipart = Multipart::new(stream, boundary.to_string());

    while let Some(field) = multipart.next_field().await? {
        let name = field.name().unwrap_or("unknown").to_string();
        let file_name = field.file_name().map(|s| s.to_string());
        let content_type = field.content_type().map(|s| s.to_string());

        println!("Field Name: {}", name);
        if let Some(filename) = &file_name {
            println!("File Name: {}", filename);
        }
        if let Some(ct) = &content_type {
            println!("Content Type: {}", ct);
        }

        // Process the field data
        if let Some(filename) = file_name {
            // This is a file field, save it to disk
	    let bytes = field.bytes().await.unwrap();
	    let result = fs::create_dir_all(&path).map(|()|
		{
		    path.push(Path::new(&filename));
		    //let mut file = std::fs::File::create(filename).unwrap();
		    let mut file = std::fs::File::create(&path).unwrap();
		    let _ = file.write_all(&bytes);
		    /*
		    let mut reader = BufReader::new(field); // Wrap the field in BufReader
		    let mut file = async_std::fs::File::create(filename).await?;
		    futures::io::copy(&mut reader, &mut file).await?;
		     */
		    println!("File {} saved successfully!", path.to_string_lossy());
		});
	    let response =
		if result.is_ok() {
		    Response::builder(StatusCode::Ok)
			.body(format!("Upload to {} successful.", path.to_string_lossy()))
			.build()
		} else {
		    Response::builder(StatusCode::InternalServerError)
			.body(format!("Error 500. fs error: {}: {}.", path.to_string_lossy(), result.unwrap_err()))
			.build()
		};
	    return Ok(response)
        } else {
            // This is a regular text field
            let text_data = field.text().await?;
            println!("Text Data: {}", text_data);
	    if name == "dir" {
		path.push(Path::new(&text_data));
	    }
        }
    }
    /*
     */
    let response =
    Response::builder(StatusCode::Ok)
		.body(Body::from_string("Nothing to upload!".to_string()))
		.build();
    Ok(response)
}

/*
//print_type_of(&var);
#[allow(dead_code)]
fn print_type_of<T>(_: &T) {
    println!("{}", std::any::type_name::<T>())
}
*/
