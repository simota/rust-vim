use rv_core::IoError;
use std::mem::MaybeUninit;

unsafe extern "C" {
    fn tzset();
}

/// 現在時刻もtimestampも呼出元が渡す。local timeの取得はRootのI/O境界へ限定する。
pub fn format_history_times(now: isize, timestamps: &[isize]) -> Result<Vec<String>, IoError> {
    if timestamps
        .iter()
        .any(|&timestamp| now.wrapping_sub(timestamp) >= 100)
    {
        // SAFETY: 引数はなく、環境変数はこの処理で変更しない。libcがtimezone状態を同期する。
        unsafe { tzset() };
    }
    timestamps
        .iter()
        .map(|&timestamp| {
            let age = now.wrapping_sub(timestamp);
            if age < 100 {
                let unit = if age == 1 { "second" } else { "seconds" };
                return Ok(format!("{age} {unit} ago"));
            }
            let raw_time = timestamp as libc::time_t;
            let mut date_storage = MaybeUninit::<libc::tm>::uninit();
            // SAFETY: dateはtmの十分な領域を持ち、両ポインタは呼出中有効である。
            let date = unsafe { libc::localtime_r(&raw_time, date_storage.as_mut_ptr()) };
            if date.is_null() {
                return Err(IoError("履歴時刻をlocal timeへ変換できません".into()));
            }
            let format = if age < 12 * 60 * 60 {
                c"%H:%M:%S"
            } else {
                c"%Y/%m/%d %H:%M:%S"
            };
            let mut bytes = [0u8; 64];
            // SAFETY: dateは成功したlocaltime_rの領域、formatはNUL終端、出力は指定長である。
            let length = unsafe {
                libc::strftime(
                    bytes.as_mut_ptr().cast(),
                    bytes.len(),
                    format.as_ptr(),
                    date,
                )
            };
            if length == 0 {
                return Err(IoError("履歴時刻を書式化できません".into()));
            }
            String::from_utf8(bytes[..length].to_vec())
                .map_err(|_| IoError("履歴時刻の書式がUTF8ではありません".into()))
        })
        .collect()
}
