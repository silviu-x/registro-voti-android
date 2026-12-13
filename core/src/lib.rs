#[cfg(target_os = "android")]
mod android;
mod badges;
mod book;
mod report;
mod scan;
#[cfg(test)]
mod tests;
pub mod ui;

use book::{Book, Change};
use jni::{
    errors::{Error, ThrowRuntimeExAndDefault},
    objects::{JIntArray, JObject, JString},
    EnvUnowned,
};
use serde::Deserialize;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Request {
    Empty { today: String },
    Backup { text: String, strict: bool },
    Change { book: Book, change: Box<Change> },
    Scan { image: scan::Image },
    Update { release: Value, installed: String },
}

fn execute(request: &str, pixels: &[i32]) -> Result<Value> {
    let request = serde_json::from_str(request).map_err(|_| "Dati del registro non validi.")?;
    match request {
        Request::Empty { today } => Ok(json!(Book::empty(&today)?)),
        Request::Backup { text, strict } => Ok(json!(Book::read(&text, strict)?)),
        Request::Change { mut book, change } => book.apply(*change),
        Request::Scan { image } => Ok(json!({ "rows": image.recognize(pixels)? })),
        Request::Update { release, installed } => {
            Ok(json!({ "version": newer_release(&release, &installed) }))
        }
    }
}

fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.split('.');
    let mut numbers = [0; 3];
    for number in &mut numbers {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

fn newer_release<'a>(release: &'a Value, installed: &str) -> Option<&'a str> {
    let tag = release["tag_name"].as_str()?.strip_prefix('v')?;
    let installed = installed.strip_suffix("-rust-preview").unwrap_or(installed);
    if release["draft"] != false
        || release["prerelease"] != false
        || version(tag)? <= version(installed)?
    {
        return None;
    }
    let apk = format!("registro-{tag}.apk");
    release["assets"]
        .as_array()?
        .iter()
        .any(|asset| asset["name"] == apk && asset["state"] == "uploaded")
        .then_some(tag)
}

#[no_mangle]
pub extern "system" fn Java_it_registrovoti_mobile_Rust_execute<'local>(
    mut unowned: EnvUnowned<'local>,
    _object: JObject<'local>,
    request: JString<'local>,
    pixels: JIntArray<'local>,
) -> JString<'local> {
    unowned
        .with_env(|env| -> std::result::Result<_, Error> {
            let request = request.try_to_string(env)?;
            let mut data = Vec::new();
            if !pixels.is_null() {
                let count = pixels.len(env)?;
                if count > 4096 * 4096 {
                    return env.new_string(r#"{"error":"Immagine troppo grande."}"#);
                }
                data.resize(count, 0);
                pixels.get_region(env, 0, &mut data)?;
            }
            let response =
                execute(&request, &data).unwrap_or_else(|error| json!({ "error": error }));
            env.new_string(response.to_string())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}
