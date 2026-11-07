use std::io::Read;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let value: serde_json::Value = serde_json::from_str(&input)?;
    let now: isize = serde_json::from_value(value["now"].clone())?;
    let times: Vec<isize> = serde_json::from_value(value["timestamps"].clone())?;
    let result = rust_vim::format_history_times(now, &times)
        .map_err(|error| std::io::Error::other(error.0))?;
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
