//! 功能补丁：前端把 `presets/<id>.json` 取来后交给这里应用。
//!
//! 每条改动是 `[JSON Pointer, 新值, 期望原值]`：
//! - 应用前先用「期望原值」校验，不符就记入 mismatched（说明游戏版本与补丁来源不同）；
//! - 写入失败（路径不存在等）记入 failed 并跳过，不会让整次应用失败。

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Deserialize)]
pub struct PatchPayload {
    pub id: String,
    pub target: String,
    pub changes: Vec<(String, Value, Value)>,
}

#[derive(Serialize, Default, Clone)]
pub struct PatchReport {
    pub id: String,
    pub target: String,
    pub applied: usize,
    pub mismatched: Vec<String>,
    pub failed: Vec<String>,
}

fn unescape(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

pub fn get_pointer<'a>(root: &'a Value, pointer: &str) -> Option<&'a Value> {
    let mut current = root;
    for raw in pointer.split('/').skip(1) {
        let token = unescape(raw);
        current = match current {
            Value::Object(map) => map.get(&token)?,
            Value::Array(items) => items.get(token.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

pub fn set_pointer(root: &mut Value, pointer: &str, value: Value) -> Result<(), String> {
    let mut tokens: Vec<String> = pointer.split('/').skip(1).map(unescape).collect();
    let last = match tokens.pop() {
        Some(token) if !token.is_empty() => token,
        _ => return Err("空路径".to_string()),
    };

    let mut current = root;
    for token in &tokens {
        current = match current {
            Value::Object(map) => map
                .get_mut(token)
                .ok_or_else(|| format!("路径不存在：{pointer}"))?,
            Value::Array(items) => items
                .get_mut(
                    token
                        .parse::<usize>()
                        .map_err(|_| format!("索引无效：{token}"))?,
                )
                .ok_or_else(|| format!("路径越界：{pointer}"))?,
            _ => return Err(format!("路径不可达：{pointer}")),
        };
    }

    match current {
        Value::Object(map) => {
            map.insert(last, value);
            Ok(())
        }
        Value::Array(items) => {
            let index = last
                .parse::<usize>()
                .map_err(|_| format!("索引无效：{last}"))?;
            let slot = items
                .get_mut(index)
                .ok_or_else(|| format!("索引越界：{pointer}"))?;
            *slot = value;
            Ok(())
        }
        _ => Err(format!("无法写入：{pointer}")),
    }
}

pub fn apply_patch(root: &mut Value, payload: &PatchPayload) -> PatchReport {
    let mut report = PatchReport {
        id: payload.id.clone(),
        target: payload.target.clone(),
        ..Default::default()
    };

    for (path, new_value, expected) in &payload.changes {
        let current = get_pointer(root, path);
        let matches = match (current, expected) {
            (Some(existing), want) => existing == want,
            (None, Value::Null) => true,
            (None, _) => false,
        };
        if !matches {
            report.mismatched.push(path.clone());
        }

        match set_pointer(root, path, new_value.clone()) {
            Ok(()) => report.applied += 1,
            Err(err) => report.failed.push(err),
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pointer_get_set() {
        let mut root = json!({"a": {"b": [10, 20, 30]}});
        assert_eq!(get_pointer(&root, "/a/b/1"), Some(&json!(20)));
        set_pointer(&mut root, "/a/b/1", json!(99)).unwrap();
        assert_eq!(get_pointer(&root, "/a/b/1"), Some(&json!(99)));
        set_pointer(&mut root, "/a/c", json!("new")).unwrap();
        assert_eq!(get_pointer(&root, "/a/c"), Some(&json!("new")));
        assert!(set_pointer(&mut root, "/a/b/9", json!(1)).is_err());
    }

    #[test]
    fn patch_reports_mismatch() {
        let mut root = json!({"data": {"x": 1}});
        let payload: PatchPayload = serde_json::from_value(json!({
            "id": "t",
            "target": "f.json",
            "changes": [["/data/x", 5, 1], ["/data/y", 7, 0]]
        }))
        .unwrap();
        let report = apply_patch(&mut root, &payload);
        assert_eq!(report.applied, 2);
        assert_eq!(report.mismatched.len(), 1); // /data/y 原值不存在
        assert_eq!(get_pointer(&root, "/data/x"), Some(&json!(5)));
    }

    /// 用真实补丁文件验证：前端 fetch 的 JSON 能被后端解析，且改动落到正确路径。
    #[test]
    fn apply_real_preset() {
        const REAL_GAME: &str = r"E:\project\Astral.Ascent.Build.25134351";
        let dir = std::path::Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        for id in [
            "voidcatalyst_echo16",
            "botanist_halo8",
            "modificatorsbook_curse_venom",
        ] {
            let path = std::path::Path::new("..")
                .join("ui")
                .join("presets")
                .join(id.to_string() + ".json");
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let payload: PatchPayload = serde_json::from_str(&text).expect("补丁 JSON 应可解析");
            let mut root = crate::game_data::load(dir, &payload.target).expect("应能读取目标数据");
            let report = apply_patch(&mut root, &payload);
            assert!(report.applied > 0, "{id} 应至少应用一处改动");
            println!(
                "{id}: applied={} mismatched={} failed={}",
                report.applied,
                report.mismatched.len(),
                report.failed.len()
            );
        }
    }
}
