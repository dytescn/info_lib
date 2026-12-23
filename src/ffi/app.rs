use crate::service;
use crate::utils::cjson;
use serde_json::Value;
use std::ffi::{c_char, c_int};

/// 读取当前工作目录 `dytes.json` 的应用元信息。
///
/// FFI-Symbol：`app_info`
/// 入参：`{}`（可省略 / null）
/// 出参：`{ author, name, version, description, license, type, uuid, keywords }`
#[no_mangle]
pub extern "C" fn post_app_info(json_in: *const c_char, json_out: *mut c_char) -> c_int {
    cjson::handle(json_out, || {
        if !json_in.is_null() {
            let _: Value = cjson::parse_json(json_in)?;
        }
        service::app_info()
    })
}
