use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::PathBuf,
};

use heck::ToLowerCamelCase;
use image::ImageFormat;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[allow(dead_code)]
#[path = "src/prescription.rs"]
mod prescription;

const SOURCE: &str = "../content/catalog.json";
const IMAGES: &str = "../content/images";
const PLANS: &str = "../content/plans";

fn digest(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn check_plan_refs(exercises: &HashMap<&str, &str>) {
    for file in fs::read_dir(PLANS).expect(PLANS) {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let file = path.to_str().unwrap();
        let plan: Value = serde_json::from_slice(&fs::read(file).expect(file)).expect(file);
        for item in plan["plan"]["items"].as_array().expect(file) {
            let actions = match item["kind"].as_str() {
                Some("action") => std::slice::from_ref(item),
                Some("group") => item["members"].as_array().expect(file).as_slice(),
                _ => panic!("{file}：未知计划项 {}", item["id"]),
            };
            for action in actions {
                let name = action["exerciseName"].as_str().expect(file);
                let reference = action["exerciseRef"].as_str().expect(file);
                assert_eq!(
                    exercises.get(reference).copied(),
                    Some(name),
                    "{file}：{} 的动作引用已失效或与「{name}」不符，请同步内置计划",
                    action["id"]
                );
            }
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src/prescription.rs");
    println!("cargo:rerun-if-changed=src/prescription");
    println!("cargo:rerun-if-changed={SOURCE}");
    println!("cargo:rerun-if-changed={IMAGES}");
    println!("cargo:rerun-if-changed={PLANS}");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut source: Value = serde_json::from_slice(&fs::read(SOURCE).expect(SOURCE)).expect(SOURCE);
    source.sort_all_objects();
    let mut seen = HashSet::new();
    let mut names = HashSet::new();
    let mut exercises = HashMap::new();
    let mut entries = Vec::new();
    let mut images = String::from("&[\n");
    let mut inventory: HashSet<_> = fs::read_dir(IMAGES)
        .expect(IMAGES)
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    for entry in source["entries"].as_array().expect("动作清单缺失") {
        let content = &entry["content"];
        let name = content["canonical_name"].as_str().expect("缺少动作名称");
        let guide = &content["guidance"];
        for label in std::iter::once(name).chain(
            content["aliases"]
                .as_array()
                .expect(name)
                .iter()
                .map(|a| a.as_str().expect(name)),
        ) {
            assert!(
                !label.trim().is_empty() && names.insert(label.trim().to_lowercase()),
                "{name}：名称或别名冲突 {label}"
            );
        }
        let [asset] = guide["images"].as_array().expect(name).as_slice() else {
            panic!("{name}：必须映射一张原图");
        };
        for value in [
            &content["exercise"]["key"],
            &content["canonical_name"],
            &entry["id"],
            &asset["path"],
            &asset["sha256"],
        ] {
            let key = value.as_str().expect(name);
            assert!(
                !key.is_empty() && seen.insert(key),
                "{name}：重复或空映射 {key}"
            );
        }
        assert!(
            content["exercise"]["source"] == "bundled" && guide.get("review").is_none(),
            "{name}：内置内容不能包含个人状态"
        );
        assert_eq!(
            digest(&serde_json::to_vec(content).unwrap()),
            entry["sha256"],
            "{name}：指导内容指纹不符"
        );
        exercises.insert(entry["sha256"].as_str().expect(name), name);
        let file = asset["path"]
            .as_str()
            .unwrap()
            .strip_prefix("images/")
            .expect(name);
        assert!(inventory.remove(file), "{name}：原图缺失或重复 {file}");
        let path = PathBuf::from(IMAGES).join(file);
        assert!(
            path.symlink_metadata().expect(name).is_file(),
            "{name}：原图不是普通文件"
        );
        let data = fs::read(path).expect(name);
        assert!(
            asset["required"] == true
                && asset["status"] == "available"
                && digest(&data) == asset["sha256"],
            "{name}：原图状态或指纹不符"
        );
        let image = image::load_from_memory_with_format(&data, ImageFormat::Png).expect(name);
        assert!(
            image.width() > 0 && image.height() > 0,
            "{name}：图片尺寸无效"
        );
        let thumb = format!("thumb-{}.png", entries.len());
        image
            .thumbnail(320, 320)
            .save(out.join(&thumb))
            .expect(name);
        images.push_str(&format!("(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {original:?})), include_bytes!(concat!(env!(\"OUT_DIR\"), {preview:?}))),\n",
            original = format!("/{IMAGES}/{file}"), preview = format!("/{thumb}")));

        // Point at the original passage, not a new dose or a caption inferred from pixels.
        let counting = match entry["counting"].as_str().expect(name) {
            "tempo_or_pacing" => &guide["tempo_or_pacing"],
            pointer => {
                let order: u64 = pointer
                    .strip_prefix("step:")
                    .expect(name)
                    .parse()
                    .expect(name);
                &guide["steps"]
                    .as_array()
                    .expect(name)
                    .iter()
                    .find(|s| s["order"] == order)
                    .expect(name)["text"]
            }
        };
        assert!(
            !counting.as_str().expect(name).trim().is_empty(),
            "{name}：缺少计数指导"
        );
        let class = &content["classification"];
        let guidance: Value = guide
            .as_object()
            .expect(name)
            .iter()
            .filter(|(key, _)| {
                !matches!(
                    key.as_str(),
                    "images" | "primary_body_areas" | "secondary_body_areas"
                )
            })
            .map(|(key, value)| (key.to_lower_camel_case(), value.clone()))
            .collect();
        let mapped = json!({
            "aliases": content["aliases"], "category": content["category"], "secondaryAreas": guide["secondary_body_areas"],
            "counting": counting,
            "pin": {
                "exerciseRef": content["exercise"], "name": name, "bodyAreas": guide["primary_body_areas"],
                "content": {"id": entry["id"], "version": entry["version"], "sha256": entry["sha256"]},
                "classification": {"familyKey": class["family_key"], "variantRole": class["variant_role"],
                    "variantOrder": class["variant_order"], "parentExercise": class["parent_exercise_key"],
                    "startingPositionClass": class["starting_position_class"]},
                "guidance": guidance, "counting": counting, "enabled": false, "reviewed": false,
                "supporting": content["category"] != "main",
                "assets": [{"path": asset["path"], "sha256": asset["sha256"], "caption": asset["caption"],
                    "availability": "available", "required": true}]
            }
        });
        let pin: prescription::ExercisePin =
            serde::Deserialize::deserialize(&mapped["pin"]).expect(name);
        let secondary: Vec<String> =
            serde::Deserialize::deserialize(&mapped["secondaryAreas"]).expect(name);
        pin.validate_guidance(&secondary).expect(name);
        assert!(
            matches!(content["category"].as_str(), Some("main" | "supporting")),
            "{name}：动作类别无效"
        );
        entries.push(mapped);
    }
    assert!(inventory.is_empty(), "未关联原图：{inventory:?}");
    assert_eq!(entries.len(), 50, "内置图文清单不完整");
    check_plan_refs(&exercises);
    images.push(']');
    fs::write(out.join("images.rs"), images).unwrap();
    let catalog =
        json!({"version":source["version"], "families":source["families"], "entries":entries});
    fs::write(
        out.join("catalog.json"),
        serde_json::to_vec(&catalog).unwrap(),
    )
    .unwrap();
    tauri_build::build();
}
