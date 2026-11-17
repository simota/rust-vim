//! 固定Vimと復号結果を比較するバッチ用の入口。
use rust_vim::fileio::{decode, encode, load_file};
use rv_engine::{Editor, Effect, Event};
use std::{env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let path = args.get(1).ok_or("input JSON path")?;
    let inputs: Vec<Vec<u8>> = serde_json::from_slice(&fs::read(path)?)?;
    let encoding = args
        .windows(2)
        .find(|pair| pair[0] == "--encoding")
        .map(|pair| match pair[1].as_str() {
            "utf-8" => Ok::<_, &'static str>(rv_core::Encoding::Utf8),
            "cp932" => Ok(rv_core::Encoding::Cp932),
            "sjis" => Ok(rv_core::Encoding::Sjis),
            "ms932" => Ok(rv_core::Encoding::Ms932(rv_core::EncodingPrefix::None)),
            "windows-31j" => Ok(rv_core::Encoding::Windows31j(rv_core::EncodingPrefix::None)),
            "8bit-ms932" => Ok(rv_core::Encoding::Ms932(rv_core::EncodingPrefix::Bit8)),
            "2byte-ms932" => Ok(rv_core::Encoding::Ms932(rv_core::EncodingPrefix::Byte2)),
            "8bit-windows-31j" => Ok(rv_core::Encoding::Windows31j(rv_core::EncodingPrefix::Bit8)),
            "2byte-windows-31j" => Ok(rv_core::Encoding::Windows31j(
                rv_core::EncodingPrefix::Byte2,
            )),
            "euc-jp" => Ok(rv_core::Encoding::EucJp),
            "latin1" => Ok(rv_core::Encoding::Latin1),
            name => Ok(rv_core::Encoding::Named(name.into())),
        })
        .transpose()?;
    let format = args
        .windows(2)
        .find(|pair| pair[0] == "--format")
        .map(|pair| match pair[1].as_str() {
            "unix" => Ok(rv_core::FileFormat::Unix),
            "dos" => Ok(rv_core::FileFormat::Dos),
            "mac" => Ok(rv_core::FileFormat::Mac),
            _ => Err("unknown file format"),
        })
        .transpose()?;
    let bad_char = args
        .windows(2)
        .find(|pair| pair[0] == "--bad")
        .map(|pair| match pair[1].as_str() {
            "keep" => Ok(rv_engine::BadCharBehavior::Keep),
            "drop" => Ok(rv_engine::BadCharBehavior::Drop),
            value if value.len() == 1 && value.is_ascii() => {
                Ok(rv_engine::BadCharBehavior::Replace(value.as_bytes()[0]))
            }
            _ => Err("unknown bad character policy"),
        })
        .transpose()?;
    let overrides = rv_engine::FileIoOptions {
        encoding: encoding.clone(),
        bad_char,
        format,
        ..Default::default()
    };
    let configured = encoding.is_some() || bad_char.is_some() || format.is_some();
    let roundtrip = args.iter().any(|arg| arg == "--roundtrip");
    let loaded = args.iter().any(|arg| arg == "--loaded");
    let read_state = args.iter().any(|arg| arg == "--read-state");
    if args.iter().any(|arg| arg == "--encode") {
        let options = rv_core::FileOptions {
            encoding: encoding.ok_or("--encode needs --encoding")?,
            format: format.unwrap_or(rv_core::FileFormat::Unix),
            endofline: false,
            bom: false,
        };
        let results: Vec<_> = inputs.iter().map(|input| {
            serde_json::json!({"bytes": encode(rv_core::ByteText::from_bytes(input), options.clone()).ok()})
        }).collect();
        println!("{}", serde_json::to_string(&results)?);
        return Ok(());
    }
    let mut results = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
        let (text, options, warning, empty) = if loaded {
            let source = Path::new(path).parent().unwrap().join(index.to_string());
            let (value, empty_buffer) = if configured {
                rust_vim::fileio::load_file_configured_state(&source, overrides.clone())
                    .map(|(loaded, empty)| (loaded, Some(empty)))
            } else {
                load_file(&source).map(|loaded| (loaded, None))
            }
            .map_err(|error| std::io::Error::other(error.0))?;
            let mut editor = Editor::default();
            let Effect::LoadFile { request, .. } = editor.open_file(source)[0] else {
                unreachable!()
            };
            editor.handle(if let Some(empty_buffer) = empty_buffer {
                Event::FileLoadedConfigured {
                    request,
                    result: Ok(value),
                    empty_buffer,
                }
            } else {
                Event::FileLoaded {
                    request,
                    result: Ok(value),
                }
            });
            let state = editor.file_state().unwrap();
            (
                editor.buffer().snapshot().byte_text(),
                state.options.clone(),
                state.roundtrip_warning,
                editor.buffer().is_empty_buffer(),
            )
        } else {
            let value = if configured {
                rust_vim::fileio::decode_configured(input, overrides.clone())
            } else {
                decode(input)
            };
            (
                value.text,
                value.options,
                value.roundtrip_warning,
                encoding.is_some() && value.empty_buffer,
            )
        };
        let mut result = serde_json::json!({
            "text": text.buffer_text(), "bytes": text.to_bytes(),
            "encoding": match &options.encoding {
                rv_core::Encoding::Named(name) => format!("Named({:?})", name.as_str()),
                encoding => format!("{encoding:?}"),
            },
            "format": format!("{:?}", options.format),
            "endofline": options.endofline, "bom": options.bom,
        });
        if args.iter().any(|arg| arg == "--native-codepoints") {
            let mut values = Vec::new();
            let mut at = 0;
            while at < text.len() {
                if let Some((value, length)) = text.raw_utf8_at(at) {
                    values.push(if value == 10 { 0 } else { value });
                    at += length;
                } else {
                    let c = text.as_str()[at..].chars().next().unwrap();
                    values.push(c as u32);
                    at += c.len_utf8();
                }
            }
            result["text"] = serde_json::json!(values);
        }
        if roundtrip {
            let mut saving = options;
            if empty {
                saving.endofline = false;
            }
            result["encoded"] = serde_json::json!(encode(&text, saving).ok());
        }
        if read_state {
            result["warning"] = serde_json::json!(warning);
            result["empty_buffer"] = serde_json::json!(empty);
        }
        results.push(result);
    }
    println!("{}", serde_json::to_string(&results)?);
    Ok(())
}
