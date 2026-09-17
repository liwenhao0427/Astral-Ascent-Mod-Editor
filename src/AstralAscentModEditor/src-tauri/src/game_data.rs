//! 游戏数据文件（Construct c2array / c2dictionary）的读写。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Number, Value};

use crate::params::Loc;

pub fn data_path(game_dir: &Path, file: &str) -> PathBuf {
    game_dir.join(file)
}

pub fn load(game_dir: &Path, file: &str) -> Result<Value, String> {
    let path = data_path(game_dir, file);
    let text =
        fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败：{e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("解析 {} 失败：{e}", path.display()))
}

pub fn save(game_dir: &Path, file: &str, root: &Value) -> Result<(), String> {
    let path = data_path(game_dir, file);
    let text = serde_json::to_string_pretty(root).map_err(|e| format!("序列化失败：{e}"))?;
    fs::write(&path, text).map_err(|e| format!("写入 {} 失败：{e}", path.display()))
}

/// 把 f64 写成整数或浮点，保持与游戏原始数据一致的 JSON 类型。
pub fn number_of(value: f64, is_int: bool) -> Number {
    if is_int {
        Number::from(value.round() as i64)
    } else {
        Number::from_f64(value).unwrap_or_else(|| Number::from(0))
    }
}

pub fn value_of(value: f64, is_int: bool) -> Value {
    Value::Number(number_of(value, is_int))
}

pub fn read(root: &Value, loc: Loc) -> Option<f64> {
    match loc {
        Loc::Dict(key) => root.get("data")?.get(key)?.as_f64(),
        // c2array 列优先：data[列][行][单元格]。
        Loc::Cell(col, row) => {
            let cell = root.get("data")?.get(col)?.get(row)?;
            match cell {
                Value::Array(items) => items.first()?.as_f64(),
                other => other.as_f64(),
            }
        }
    }
}

pub fn write(root: &mut Value, loc: Loc, value: f64, is_int: bool) -> Result<(), String> {
    let data = root
        .get_mut("data")
        .ok_or_else(|| "数据文件缺少 data 字段".to_string())?;
    match loc {
        Loc::Dict(key) => {
            let map = data
                .as_object_mut()
                .ok_or_else(|| "data 不是对象（c2dictionary 预期）".to_string())?;
            map.insert(key.to_string(), value_of(value, is_int));
            Ok(())
        }
        Loc::Cell(col, row) => {
            let rows = data
                .as_array_mut()
                .ok_or_else(|| "data 不是数组（c2array 预期）".to_string())?;
            let row_values = rows
                .get_mut(col)
                .and_then(|r| r.as_array_mut())
                .ok_or_else(|| format!("缺少第 {col} 列"))?;
            let cell = row_values
                .get_mut(row)
                .ok_or_else(|| format!("缺少第 {col} 列第 {row} 行"))?;
            match cell {
                Value::Array(items) => {
                    if items.is_empty() {
                        items.push(value_of(value, is_int));
                    } else {
                        items[0] = value_of(value, is_int);
                    }
                    Ok(())
                }
                other => {
                    *other = value_of(value, is_int);
                    Ok(())
                }
            }
        }
    }
}

/// 结构签名：c2array 记录 size，c2dictionary 记录键数量。用于版本校验时快速比对。
pub fn signature(root: &Value) -> String {
    if let Some(size) = root.get("size").and_then(|s| s.as_array()) {
        let dims: Vec<String> = size.iter().map(|v| v.to_string()).collect();
        return format!("c2array size=[{}]", dims.join(","));
    }
    if let Some(map) = root.get("data").and_then(|d| d.as_object()) {
        return format!("c2dictionary keys={}", map.len());
    }
    "unknown".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Loc;
    use serde_json::json;

    /// 本机真实游戏目录：存在时才跑依赖它的用例。
    const REAL_GAME: &str = r"E:\project\Astral.Ascent.Build.25134351";

    #[test]
    fn dict_roundtrip() {
        let mut root = json!({"c2dictionary": true, "data": {"a": 10, "b": 0.5}});
        assert_eq!(read(&root, Loc::Dict("a")), Some(10.0));
        write(&mut root, Loc::Dict("a"), 999.0, true).unwrap();
        assert_eq!(read(&root, Loc::Dict("a")), Some(999.0));
        assert_eq!(root["data"]["a"], json!(999));
        write(&mut root, Loc::Dict("b"), 0.75, false).unwrap();
        assert_eq!(read(&root, Loc::Dict("b")), Some(0.75));
        assert!(root["data"]["b"].is_f64());
    }

    #[test]
    fn cell_roundtrip() {
        let mut root = json!({"c2array": true, "size": [1, 2, 1], "data": [[[1], [2.5]]]});
        assert_eq!(read(&root, Loc::Cell(0, 1)), Some(2.5));
        write(&mut root, Loc::Cell(0, 1), 7.0, false).unwrap();
        assert_eq!(read(&root, Loc::Cell(0, 1)), Some(7.0));
    }

    #[test]
    fn real_game_values() {
        let dir = Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        let array = load(dir, "array_playerstartingvalues.json").unwrap();
        assert!(read(&array, Loc::Cell(2, 4)).is_some(), "lifeMax 应存在");
        assert!(read(&array, Loc::Cell(2, 5)).is_some(), "manaMax 应存在");

        let dict = load(dir, "dictionary_globalvalues.json").unwrap();
        assert!(
            read(&dict, Loc::Dict("littleChest_crystalAmount")).is_some(),
            "小宝箱水晶应存在"
        );
        assert!(
            read(&dict, Loc::Dict("merchant_spellCost_level")).is_some(),
            "法术每级加价应存在"
        );
    }

    #[test]
    fn write_to_temp_copy() {
        let dir = Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        let temp = std::env::temp_dir().join("aamod_editor_test");
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(&temp).unwrap();
        for file in crate::params::managed_files() {
            fs::copy(dir.join(file), temp.join(file)).unwrap();
        }
        let mut root = load(&temp, "array_playerstartingvalues.json").unwrap();
        write(&mut root, Loc::Cell(2, 4), 999.0, true).unwrap();
        save(&temp, "array_playerstartingvalues.json", &root).unwrap();
        let again = load(&temp, "array_playerstartingvalues.json").unwrap();
        assert_eq!(read(&again, Loc::Cell(2, 4)), Some(999.0));
        let _ = fs::remove_dir_all(&temp);
    }
}
