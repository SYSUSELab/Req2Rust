//! 文件名 / URI 转换模块
//!
//! 在 Unix/Windows 文件名和 file:// URI 之间进行转换。

use crate::types::*;
use crate::escape;

/// 将文件名转换为 file:// URI 字符串。
///
/// `from_unix`: true 表示 Unix 文件名，false 表示 Windows 文件名。
pub fn filename_to_uri_string(filename: &str, from_unix: bool) -> Result<String, UriError> {
    let absolute: bool;
    let is_windows_network: bool;

    if from_unix {
        absolute = filename.starts_with('/');
        is_windows_network = false;
    } else {
        is_windows_network = filename.starts_with("\\\\");
        absolute = (!filename.is_empty() && filename.as_bytes().get(1) == Some(&b':'))
            || is_windows_network;
    }

    let mut result = String::new();

    if absolute {
        let prefix = if from_unix {
            "file://"
        } else if is_windows_network {
            "file:"
        } else {
            "file:///"
        };
        result.push_str(prefix);
    }

    let bytes = filename.as_bytes();
    let len = bytes.len();
    let mut after_last_sep = 0;
    let mut first_segment = true;

    for i in 0..=len {
        let is_end = i == len;
        let is_sep = !is_end && ((from_unix && bytes[i] == b'/') || (!from_unix && bytes[i] == b'\\'));

        if is_end || is_sep {
            // 复制分隔符之后的文本
            if after_last_sep < i {
                let segment = &filename[after_last_sep..i];
                if !from_unix && absolute && first_segment {
                    // Windows 绝对路径的第一个段（盘符 "C:"）不需编码
                    result.push_str(segment);
                } else {
                    result.push_str(&escape::escape(segment, false, false));
                }
            }
            first_segment = false;
        }

        if is_end {
            break;
        } else if is_sep {
            result.push('/');
            after_last_sep = i + 1;
        }
    }

    Ok(result)
}

/// 从 file:// URI 提取文件名。
///
/// `to_unix`: true 表示提取 Unix 文件名，false 表示提取 Windows 文件名。
pub fn uri_string_to_filename(uri_str: &str, to_unix: bool) -> Result<String, UriError> {
    let file_prefix = "file:";
    if !uri_str.starts_with(file_prefix) {
        // 不是 file: URI，原样返回
        return Ok(uri_str.to_string());
    }

    let rest = &uri_str[file_prefix.len()..];

    let (chars_to_skip, is_windows_network) = if rest.starts_with("///") {
        if to_unix {
            // file:///bin/bash → 跳过 "file://"，保留 "/bin/bash"
            (2, false)
        } else {
            // file:///E:/Documents → 跳过 "file:///"，保留 "E:/Documents"
            (3, false)
        }
    } else if rest.starts_with("//") {
        if to_unix {
            (2, false) // file://bin/bash (非标准)
        } else {
            (2, true) // file://Server01/Letter.txt
        }
    } else if rest.starts_with('/') && to_unix {
        (1, false) // file:/bin/bash
    } else {
        (0, false) // file:c:/path or plain path
    };

    let rest_content = &uri_str[file_prefix.len() + chars_to_skip..];
    let mut result = if is_windows_network {
        format!("\\\\{}", rest_content)
    } else {
        rest_content.to_string()
    };

    // 百分号解码
    result = escape::unescape_in_place_ex(&result, false, BreakConversion::DontTouch);

    // 如果目标是 Windows，将 '/' 转为 '\'
    if !to_unix {
        result = result.replace('/', "\\");
    }

    Ok(result)
}
