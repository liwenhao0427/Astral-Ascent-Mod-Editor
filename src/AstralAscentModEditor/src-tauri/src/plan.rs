//! 改动计划：把「参数值 + 功能补丁 + 页面编辑 + 还原文件」合成每个数据文件的目标内容，
//! 供两个命令共用：
//!
//! - `preview_changes`：只算不写，产出 git diff 风格的改动列表（设置页查看）。
//! - `apply_all`：先算再写，并跳过「算出来和当前磁盘内容完全一致」的文件，
//!   这样没实际改动时既不备份也不写盘。
//!
//! 冲突优先级（需求 3）：Mod 预设补丁 > 手动编辑。
//! 实现方式是把顺序倒过来——**先写手动编辑，再写预设补丁**，同一格被两边同时写时后者覆盖前者。
//! 参数值（基础参数页）排在两者之前，因为它针对的是完全不同的单元格。

use std::collections::BTreeSet;

use serde::Serialize;
use serde_json::Value;
use similar::{ChangeTag, TextDiff};

use crate::backup;
use crate::catalog::{self, Edits};
use crate::features::{self, PatchPayload, PatchReport};
use crate::game_data;
use crate::params;

/// 一条单元格级改动（git diff 风格）。
#[derive(Serialize, Clone)]
pub struct DiffEntry {
    /// JSON Pointer，例如 `/data/7/12/0`（c2array，列优先）或 `/data/life_max`（c2dictionary）。
    pub path: String,
    /// 该路径的人类可读描述（能对上就写「武器 xxx 的解锁状态」之类）。
    pub label: String,
    /// 改动来源：`param` / `preset:<id>` / `edit:<模块>`。
    pub source: String,
    pub before: Value,
    pub after: Value,
}

/// 一行文本差异，用于左右对比和上下文展开。
#[derive(Serialize, Clone)]
pub struct TextDiffLine {
    pub tag: String,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

/// 单个文件的改动汇总。
#[derive(Serialize, Clone)]
pub struct FileDiff {
    pub file: String,
    /// 当前磁盘内容是否与「原始版本」不同（说明已有改动生效中）。
    pub modified: bool,
    /// 本次计划是否会真正改动这个文件。
    pub will_write: bool,
    /// 被预设覆盖而丢弃的手动编辑条数（需求 3：冲突以预设优先）。
    pub preset_overridden: usize,
    /// 初始化原版 JSON 到当前界面最终 JSON 的统一文本差异。
    pub text_diff: String,
    pub text_lines: Vec<TextDiffLine>,
    pub changes: Vec<DiffEntry>,
}

/// 整体预览结果。
#[derive(Serialize)]
pub struct DiffReport {
    pub files: Vec<FileDiff>,
    /// 改动总数（单元格级）。
    pub total: usize,
    /// 会真正落盘的文件数。
    pub writing_files: usize,
    /// 完全无实际改动（需求 6：直接跳过保存）。
    pub no_change: bool,
    pub message: String,
}

/// 一次改动计划：每个目标文件算好的最终内容。
pub struct Plan {
    /// file -> (目标内容, 相对当前磁盘的差异清单, 是否有必要写盘)
    pub files: Vec<PlannedFile>,
    pub patches: Vec<PatchReport>,
    pub warnings: Vec<String>,
    pub skipped: Vec<String>,
    /// 计划里实际生效的改动条数。
    pub total_changes: usize,
}

pub struct PlannedFile {
    pub file: String,
    pub root: Value,
    pub changes: Vec<DiffEntry>,
    pub text_diff: String,
    pub text_lines: Vec<TextDiffLine>,
    /// 目标内容与磁盘当前内容是否不同。
    pub changed: bool,
    /// 磁盘当前内容是否已偏离「原始版本」（说明有改动生效中）。
    pub modified: bool,
    pub preset_overridden: usize,
}

/// 汇总本次要触碰的文件集合（不需要读取任何内容）。
pub fn target_files(
    values: &std::collections::HashMap<String, f64>,
    patches: &[PatchPayload],
    reset_files: &[String],
    edits: Option<&Edits>,
) -> BTreeSet<String> {
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for id in values.keys() {
        if let Some(def) = params::find(id) {
            targets.insert(def.file.to_string());
        }
    }
    for payload in patches {
        targets.insert(payload.target.clone());
    }
    if let Some(edits) = edits {
        for file in edits.touched_files() {
            targets.insert(file);
        }
    }
    for file in reset_files {
        targets.insert(file.clone());
    }
    targets
}

/// 计算改动计划（不写盘）。
///
/// 计算过程只读游戏文件。`mods/backup/initial/` 副本由真正执行应用的命令
/// 预先补齐，避免设置页刷新预览时产生写入副作用。
pub fn build_plan(
    game_dir: &std::path::Path,
    values: &std::collections::HashMap<String, f64>,
    patches: &[PatchPayload],
    reset_files: &[String],
    edits: Option<&Edits>,
) -> Result<Plan, String> {
    let targets = target_files(values, patches, reset_files, edits);

    let mut planned = Vec::new();
    let mut warnings = Vec::new();
    let mut skipped = Vec::new();
    let mut reports = Vec::new();
    let mut total_changes = 0usize;

    for file in targets {
        // 从「原始版本」重建：取消勾选任何一项都能干净回到原版。
        let source = backup::load_source(game_dir, &file)?;
        let mut root = source.clone();
        let mut entry = FilePlanner::new();

        // 1) 基础参数（角色初始属性 / 资源奖励 / 商店价格）。
        for (id, value) in values {
            let Some(def) = params::find(id) else {
                continue;
            };
            if def.file != file {
                continue;
            }
            let before = game_data::read(&root, def.loc);
            if before.is_none() {
                skipped.push(def.label.to_string());
                continue;
            }
            let pointer = params::pointer_of(def);
            if game_data::write(&mut root, def.loc, *value, def.is_int).is_err() {
                skipped.push(def.label.to_string());
                continue;
            }
            let after = game_data::read(&root, def.loc);
            entry.track(
                &pointer,
                def.label,
                "param",
                before.map(|v| game_data::value_of(v, def.is_int)),
                after.map(|v| game_data::value_of(v, def.is_int)),
            );
        }

        // 2) 页面手动编辑先写，稍后被预设覆盖（需求 3：预设优先）。
        let mut manual_pointers: BTreeSet<String> = BTreeSet::new();
        if let Some(edits) = edits {
            let mut edit_report = catalog::EditReport::default();
            let collected = catalog::collect_edit_pointers(&root, &file, edits);
            // 先记下每个格子的原值，再应用编辑。
            let before_map: std::collections::HashMap<String, Value> = collected
                .iter()
                .map(|(pointer, _, _)| {
                    (
                        pointer.clone(),
                        features::get_pointer(&root, pointer)
                            .cloned()
                            .unwrap_or(Value::Null),
                    )
                })
                .collect();
            catalog::apply_edits_for_file(&mut root, &file, edits, &mut edit_report);
            for item in edit_report.skipped {
                skipped.push(item);
            }
            for (pointer, label, module) in collected {
                manual_pointers.insert(pointer.clone());
                let after = features::get_pointer(&root, &pointer).cloned();
                entry.track(
                    &pointer,
                    &label,
                    &format!("edit:{module}"),
                    before_map.get(&pointer).cloned(),
                    after,
                );
            }
        }

        // 2.5) 通用模块编辑：与手动编辑同属「用户意图」，同样排在预设之前。
        if let Some(edits) = edits {
            for me in edits.module_edits.iter().filter(|e| e.file == file) {
                let before = features::get_pointer(&root, &me.pointer).cloned();
                if features::set_pointer(&mut root, &me.pointer, me.value.clone()).is_err() {
                    skipped.push(me.label.clone());
                    continue;
                }
                let after = features::get_pointer(&root, &me.pointer).cloned();
                manual_pointers.insert(me.pointer.clone());
                entry.track(
                    &me.pointer,
                    &me.label,
                    &format!("module:{}", me.module),
                    before,
                    after,
                );
            }
        }

        // 3) 预设补丁后写，冲突时覆盖手动编辑。
        for payload in patches.iter().filter(|p| p.target == file) {
            let before_root = root.clone();
            let report = features::apply_patch(&mut root, payload);
            for (pointer, _new, _old) in &payload.changes {
                let before = features::get_pointer(&before_root, pointer).cloned();
                let after = features::get_pointer(&root, pointer).cloned();
                entry.track(
                    pointer,
                    &payload.id,
                    &format!("preset:{}", payload.id),
                    before,
                    after,
                );
                if manual_pointers.contains(pointer) {
                    entry.preset_overridden += 1;
                }
            }
            if !report.mismatched.is_empty() {
                warnings.push(format!(
                    "{}：{} 处数据与补丁来源不一致（游戏版本可能不同），已按补丁写入",
                    report.id,
                    report.mismatched.len()
                ));
            }
            if !report.failed.is_empty() {
                warnings.push(format!(
                    "{}：{} 处写入失败（路径在当前版本不存在）",
                    report.id,
                    report.failed.len()
                ));
            }
            reports.push(report);
        }

        // 4) 判断是否需要真的写盘：目标内容 == 磁盘当前内容就跳过（需求 6）。
        let current = game_data::load(game_dir, &file).ok();
        let changed = current.as_ref() != Some(&root);
        let modified = current.as_ref() != Some(&source);

        total_changes += entry.changes.len();

        // 差异窗口展示的是「初始化原版 -> 最终当前版本」，而不是「磁盘现状 -> 目标」。
        // 使用稳定的 pretty JSON 后再按行比较，效果接近 git diff，也能显示字符串的具体内容。
        let source_text = serde_json::to_string_pretty(&source)
            .map_err(|e| format!("序列化 {file} 原版失败：{e}"))?;
        let target_text = serde_json::to_string_pretty(&root)
            .map_err(|e| format!("序列化 {file} 最终版本失败：{e}"))?;
        let text_diff =
            TextDiff::from_lines(&format!("{source_text}\n"), &format!("{target_text}\n"))
                .unified_diff()
                .header(
                    &format!("a/{file}（初始化原版）"),
                    &format!("b/{file}（最终当前版本）"),
                )
                .to_string();
        let text_lines = build_text_lines(&source_text, &target_text);

        planned.push(PlannedFile {
            file,
            root,
            changes: entry.changes,
            changed,
            modified,
            preset_overridden: entry.preset_overridden,
            text_diff,
            text_lines,
        });
    }

    Ok(Plan {
        files: planned,
        patches: reports,
        warnings,
        skipped,
        total_changes,
    })
}

/// 逐文件收集 diff 的小工具。
struct FilePlanner {
    changes: Vec<DiffEntry>,
    preset_overridden: usize,
}

impl FilePlanner {
    fn new() -> Self {
        Self {
            changes: Vec::new(),
            preset_overridden: 0,
        }
    }

    /// 记一条改动；同一路径重复写只保留最后一次（后写的优先级更高）。
    fn track(
        &mut self,
        pointer: &str,
        label: &str,
        source: &str,
        before: Option<Value>,
        after: Option<Value>,
    ) {
        let (Some(before), Some(after)) = (before, after) else {
            return;
        };
        if before == after {
            return;
        }
        if let Some(existing) = self.changes.iter_mut().find(|c| c.path == pointer) {
            // 保留最初的 before（相对原版），更新 after 与来源。
            existing.after = after;
            existing.source = source.to_string();
            existing.label = label.to_string();
            return;
        }
        self.changes.push(DiffEntry {
            path: pointer.to_string(),
            label: label.to_string(),
            source: source.to_string(),
            before,
            after,
        });
    }
}

/// 把计划渲染成 `DiffReport`（供设置页面展示）。
pub fn to_report(plan: &Plan) -> DiffReport {
    let mut files = Vec::new();
    let mut total = 0usize;
    let mut writing_files = 0usize;

    for planned in &plan.files {
        if planned.changed {
            writing_files += 1;
        }
        total += planned.changes.len();
        files.push(FileDiff {
            file: planned.file.clone(),
            modified: planned.modified,
            will_write: planned.changed,
            preset_overridden: planned.preset_overridden,
            text_diff: planned.text_diff.clone(),
            text_lines: planned.text_lines.clone(),
            changes: planned.changes.clone(),
        });
    }

    files.sort_by(|a, b| a.file.cmp(&b.file));
    let no_change = writing_files == 0;
    let message = if total == 0 {
        "当前编辑与游戏数据完全一致，没有需要写入的改动".to_string()
    } else if no_change {
        format!("识别到 {total} 处编辑，但都已经写在游戏数据里了，无需重复保存")
    } else {
        format!("共 {total} 处改动，涉及 {writing_files} 个数据文件")
    };

    DiffReport {
        files,
        total,
        writing_files,
        no_change,
        message,
    }
}

fn build_text_lines(source: &str, target: &str) -> Vec<TextDiffLine> {
    let source_with_newline = format!("{source}\n");
    let target_with_newline = format!("{target}\n");
    let diff = TextDiff::from_lines(&source_with_newline, &target_with_newline);
    let mut old_line = 1;
    let mut new_line = 1;
    let mut lines = Vec::new();
    for change in diff.iter_all_changes() {
        let tag = change.tag();
        let text = change
            .value()
            .trim_end_matches(&['\r', '\n'][..])
            .to_string();
        let (old, new, name) = match tag {
            ChangeTag::Equal => {
                let result = (Some(old_line), Some(new_line), "equal");
                old_line += 1;
                new_line += 1;
                result
            }
            ChangeTag::Delete => {
                let result = (Some(old_line), None, "delete");
                old_line += 1;
                result
            }
            ChangeTag::Insert => {
                let result = (None, Some(new_line), "insert");
                new_line += 1;
                result
            }
        };
        lines.push(TextDiffLine {
            tag: name.to_string(),
            old_line: old,
            new_line: new,
            text,
        });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// 用最小的假数据目录，验证「预设优先于手动编辑」与「无改动则不需要写盘」。
    ///
    /// 目录布局按真实游戏来：<game>/mods/backup/initial/<file> 是原版基准。
    fn fake_game() -> std::path::PathBuf {
        // 测试默认并行运行，不能让多个用例共用同一个临时目录。
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("aamod_plan_test_{}_{}", std::process::id(), id));
        std::fs::create_dir_all(dir.join("mods").join("backup").join("initial")).unwrap();
        dir
    }

    fn write_json(path: &std::path::Path, value: &Value) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
    }

    /// 造一个 c2array 文件：data[col][row][cell]，列优先。
    fn make_array(values: &[(usize, usize, Value)]) -> Value {
        // 足够大的容量，避免越界。
        let mut root = json!({"c2array": true, "size": [20, 20, 3], "data": [[[0]]]});
        // 补齐成 20x20 的零矩阵。
        let mut grid: Vec<Vec<Value>> = vec![vec![Value::Array(vec![json!(0)]); 20]; 20];
        for (row, col, v) in values {
            grid[*col][*row] = Value::Array(vec![v.clone()]);
        }
        root["data"] = serde_json::to_value(grid).unwrap();
        root
    }

    /// 模块编辑（`module_edits`）必须真的产生改动。
    ///
    /// 这一条守的是「应用修改漏带 module_edits」那类回归：只要载荷里带了模块编辑，
    /// 目标内容就必须与磁盘不同、`changed` 为真，否则后端会提示「无需重复保存」而什么都不写。
    /// 特意选一个**没有 initial 备份**的文件（`array_levelcurve.json`），
    /// 顺带覆盖 `load_source()` 退回读磁盘现状的那条分支。
    #[test]
    fn module_edits_make_a_change_without_initial_backup() {
        let dir = fake_game();
        let file = "array_levelcurve.json";
        // 原版：第 1 行第 1 列（升级所需经验）= 12。
        let original = make_array(&[(1, 1, json!(12))]);
        write_json(&dir.join(file), &original);
        // 注意：故意不写 mods/backup/initial/<file>。

        let mut edits = Edits::default();
        edits.module_edits.push(crate::modules::ModuleEdit {
            module: "level_curve".to_string(),
            label: "等级 1 · 升级所需经验".to_string(),
            file: file.to_string(),
            pointer: "/data/1/1/0".to_string(),
            value: json!(1),
        });

        let plan = build_plan(
            &dir,
            &std::collections::HashMap::new(),
            &[],
            &[],
            Some(&edits),
        )
        .unwrap();
        let planned = plan.files.iter().find(|f| f.file == file).unwrap();
        assert_eq!(
            features::get_pointer(&planned.root, "/data/1/1/0"),
            Some(&json!(1)),
            "模块编辑应写进目标内容"
        );
        assert!(
            planned.changed,
            "模块编辑必须让 changed 为真，否则界面会提示「无需保存」"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 冲突时预设覆盖手动编辑（需求 3）。
    #[test]
    fn preset_beats_manual_edit() {
        let dir = fake_game();
        let file = "array_hithandler.json";
        // 原版：第 12 行第 7 列 = 4。
        let original = make_array(&[
            (12, 0, json!("effect_poison")),
            (12, 7, json!(4)),
            (12, 8, json!(4)),
        ]);
        write_json(&dir.join("mods/backup/initial").join(file), &original);
        write_json(&dir.join(file), &original);

        // 手动编辑把毒液伤害改成 99。
        let mut edits = Edits::default();
        edits.venom_damage = Some(99.0);

        // 预设补丁想把同一格改成 32。
        let patches = vec![PatchPayload {
            id: "hithandler_venom8x".to_string(),
            target: file.to_string(),
            changes: vec![("/data/7/12/0".to_string(), json!(32), json!(4))],
        }];

        let plan = build_plan(
            &dir,
            &std::collections::HashMap::new(),
            &patches,
            &[],
            Some(&edits),
        )
        .unwrap();
        let planned = plan.files.iter().find(|f| f.file == file).unwrap();
        // 最终值必须是预设的 32，而不是手动的 99。
        assert_eq!(
            features::get_pointer(&planned.root, "/data/7/12/0"),
            Some(&json!(32)),
            "冲突时应以 Mod 预设为准"
        );
        assert!(planned.preset_overridden >= 1, "应记录被预设覆盖的手动编辑");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 目标内容与磁盘一致时不需要写盘（需求 6）。
    #[test]
    fn identical_state_needs_no_write() {
        let dir = fake_game();
        let file = "array_hithandler.json";
        // 原版值和目标值相同（都是 4）。
        let original = make_array(&[(12, 7, json!(4))]);
        write_json(&dir.join("mods/backup/initial").join(file), &original);
        write_json(&dir.join(file), &original);

        let patches = vec![PatchPayload {
            id: "venom_same".to_string(),
            target: file.to_string(),
            changes: vec![("/data/7/12/0".to_string(), json!(4), json!(4))],
        }];

        let plan =
            build_plan(&dir, &std::collections::HashMap::new(), &patches, &[], None).unwrap();
        let planned = plan.files.iter().find(|f| f.file == file).unwrap();
        assert!(!planned.changed, "值没变就不该判定为需要写盘");
        let report = to_report(&plan);
        assert_eq!(report.writing_files, 0, "无需写入任何文件");
        assert!(report.no_change, "整体应判定为 no_change");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 真要改动时会被识别为需要写盘，并产出 diff 明细。
    #[test]
    fn real_change_is_detected() {
        let dir = fake_game();
        let file = "array_hithandler.json";
        let original = make_array(&[(12, 7, json!(4))]);
        write_json(&dir.join("mods/backup/initial").join(file), &original);
        write_json(&dir.join(file), &original);

        let patches = vec![PatchPayload {
            id: "hithandler_venom8x".to_string(),
            target: file.to_string(),
            changes: vec![("/data/7/12/0".to_string(), json!(32), json!(4))],
        }];

        let plan =
            build_plan(&dir, &std::collections::HashMap::new(), &patches, &[], None).unwrap();
        let report = to_report(&plan);
        assert_eq!(report.writing_files, 1);
        assert!(!report.no_change);
        let diff = &report.files[0];
        assert_eq!(diff.changes.len(), 1);
        assert_eq!(diff.changes[0].before, json!(4));
        assert_eq!(diff.changes[0].after, json!(32));
        assert!(diff.changes[0].source.starts_with("preset:"));
        assert!(
            diff.text_diff
                .lines()
                .any(|line| line.starts_with('-') && line.contains('4')),
            "统一 diff 应包含初始化原版行"
        );
        assert!(
            diff.text_diff
                .lines()
                .any(|line| line.starts_with('+') && line.contains("32")),
            "统一 diff 应包含最终版本行"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
