//! VRM 1.0 の必須ヒューマノイドとメタデータ。利用者が明示した作者名を使用。
use super::*;
const BONES: [(&str, &str); 15] = [
    ("hips", "センター"),
    ("spine", "上半身"),
    ("head", "頭"),
    ("leftUpperLeg", "左足"),
    ("leftLowerLeg", "左ひざ"),
    ("leftFoot", "左足首"),
    ("rightUpperLeg", "右足"),
    ("rightLowerLeg", "右ひざ"),
    ("rightFoot", "右足首"),
    ("leftUpperArm", "左腕"),
    ("leftLowerArm", "左ひじ"),
    ("leftHand", "左手首"),
    ("rightUpperArm", "右腕"),
    ("rightLowerArm", "右ひじ"),
    ("rightHand", "右手首"),
];
pub fn attach(doc: &mut Value, m: &Pmx, author: &str) -> Result<()> {
    ensure!(
        !author.trim().is_empty() && !m.name.text.is_empty(),
        "作者名とモデル名が必要です"
    );
    let mut human = json!({});
    for (k, (role, name)) in BONES.iter().enumerate() {
        let index = m
            .bones
            .iter()
            .position(|b| b.name.text == *name || b.name.text == *role)
            .with_context(|| format!("VRM必須ボーン不足 {role} / {name}"))?;
        if k > 0 {
            let parent = match k {
                1 | 3 | 6 => 0,
                2 | 9 | 12 => 1,
                _ => k - 1,
            };
            let expected = human[BONES[parent].0]["node"].as_u64().unwrap() as i32;
            let mut j = m.bones[index].parent;
            while j >= 0 && j != expected {
                j = m.bones[j as usize].parent
            }
            ensure!(j == expected, "VRMボーン階層不一致 {role}");
        }
        human[*role] = json!({"node":index});
    }
    doc["extensionsUsed"] = json!(["VRMC_vrm"]);
    doc["extensions"] = json!({"VRMC_vrm":{"specVersion":"1.0","meta":{"name":m.name.text,"authors":[author],"licenseUrl":"https://vrm.dev/licenses/1.0/","avatarPermission":"onlyAuthor","allowRedistribution":false},"humanoid":{"humanBones":human}}});
    eprintln!("VRM 1.0 の基本骨格のみ。Tポーズの自動補正・揺れ物・表情プリセット未対応。利用権と利用条件を確認してください");
    Ok(())
}
pub fn aliases(raw: &mut Value, required: bool) -> Result<HashMap<usize, String>> {
    let mut names = HashMap::new();
    let vrm = &raw["extensions"]["VRMC_vrm"];
    if required || !vrm.is_null() {
        ensure!(vrm["specVersion"] == "1.0", "VRM 1.0 のみ対応");
        for (role, name) in BONES {
            let id = vrm["humanoid"]["humanBones"][role]["node"]
                .as_u64()
                .context("VRM必須ボーン不足")? as usize;
            ensure!(
                raw["nodes"].get(id).is_some() && names.insert(id, name.into()).is_none(),
                "VRMボーン割り当て異常"
            );
        }
        eprintln!("VRMの許諾設定・揺れ物・表情プリセットはPMXに引き継がれません");
        if let Some(ext) = raw
            .get_mut("extensionsRequired")
            .and_then(Value::as_array_mut)
        {
            ext.retain(|k| k != "VRMC_vrm");
        }
    }
    Ok(names)
}
