use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use serde::Deserializer;
use serde::de::{MapAccess, Visitor};
use serde_json::{Map, Value};

use crate::catalog::ExerciseCategory;
use crate::exchange::sha256_hex;
use crate::prescription::{GuidancePin, GuidanceStep, StartingPosition};

pub const MAX_GUIDE_BYTES: usize = 256 * 1024;
pub const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 16_384;
const FORMAT: &str = "动作指导 v1";

pub struct ExerciseFile {
    pub name: String,
    pub category: ExerciseCategory,
    pub position: StartingPosition,
    pub primary: Vec<String>,
    pub secondary: Vec<String>,
    pub counting: String,
    pub guidance: GuidancePin,
}

// Keep duplicate fields visible until validation. A serde_json::Value alone
// would silently discard all but the last occurrence of a JSON key.
#[derive(Default)]
struct Fields {
    values: Map<String, Value>,
    issues: Vec<String>,
}

impl Fields {
    fn issue(&mut self, message: String) {
        match self.issues.len() {
            0..20 => self.issues.push(message),
            20 => self.issues.push("还有其他问题，请先修正以上各项。".into()),
            _ => (),
        }
    }

    fn insert(&mut self, key: String, value: Value) {
        if self.values.contains_key(&key) {
            self.issue(format!("「{}」重复，请只保留一次。", label(&key)));
        } else {
            self.values.insert(key, value);
        }
    }

    fn text(&mut self, key: &str) -> String {
        match self.values.remove(key) {
            Some(Value::String(value)) if !value.trim().is_empty() => return value,
            None => self.issue(format!("缺少「{key}」。")),
            _ => self.issue(format!("「{key}」须填写非空文字。")),
        }
        String::new()
    }

    fn list(&mut self, key: &str) -> Vec<String> {
        let values = match self.values.remove(key) {
            Some(Value::Array(values)) => values,
            None => {
                self.issue(format!("缺少「{key}」。"));
                return Vec::new();
            }
            _ => {
                self.issue(format!("「{key}」须按模板填写为列表。"));
                return Vec::new();
            }
        };
        if values.is_empty() && !matches!(key, "次要部位" | "器械") {
            self.issue(format!("「{key}」至少需要一项。"));
        }
        let mut items = Vec::with_capacity(values.len());
        for (index, value) in values.into_iter().enumerate() {
            match value {
                Value::String(item) if !item.trim().is_empty() => items.push(item),
                _ => self.issue(format!("「{key}」第 {} 项须填写非空文字。", index + 1)),
            }
        }
        items
    }
}

fn label(key: &str) -> String {
    key.chars().filter(|c| !c.is_control()).take(40).collect()
}

struct JsonFields;
impl<'de> Visitor<'de> for JsonFields {
    type Value = Fields;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("一个动作指导对象")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Fields, A::Error> {
        let mut fields = Fields::default();
        while let Some((key, value)) = map.next_entry()? {
            fields.insert(key, value);
        }
        Ok(fields)
    }
}

fn json(text: &str) -> Result<Fields, String> {
    let mut parser = serde_json::Deserializer::from_str(text);
    let location = |e: serde_json::Error| {
        format!(
            "JSON 第 {} 行第 {} 列格式有误。请只保留一个对象，检查引号、括号和逗号。",
            e.line(),
            e.column()
        )
    };
    let fields = parser.deserialize_map(JsonFields).map_err(location)?;
    parser.end().map_err(location)?;
    Ok(fields)
}

fn markdown(text: &str) -> Result<Fields, String> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .peekable();
    if lines.next().map(|(_, line)| line) != Some("# 动作指导 v1") {
        return Err("Markdown 首行应为「# 动作指导 v1」，请使用动作指导模板。".into());
    }
    let mut fields = Fields::default();
    fields.insert("格式".into(), Value::String(FORMAT.into()));
    while let Some((number, line)) = lines.next() {
        let Some(key) = line.strip_prefix("## ") else {
            fields.issue(format!(
                "第 {} 行应为二级标题。正文只写一行，列表每项以「- 」开头。",
                number + 1
            ));
            continue;
        };
        let mut items = Vec::new();
        while let Some((_, line)) = lines.next_if(|(_, s)| *s == "-" || s.starts_with("- ")) {
            items.push(Value::String(line.strip_prefix("- ").unwrap_or("").into()));
        }
        let value = if !items.is_empty() {
            Value::Array(items)
        } else {
            match lines.next_if(|(_, s)| !s.starts_with('#')) {
                Some((_, "[]")) => Value::Array(Vec::new()),
                Some((_, line)) => Value::String(line.into()),
                None => Value::Null,
            }
        };
        fields.insert(key.into(), value);
    }
    Ok(fields)
}

pub fn parse(bytes: &[u8], extension: &str) -> Result<ExerciseFile, String> {
    if bytes.len() > MAX_GUIDE_BYTES {
        return Err("动作指导不能超过 256 KiB。".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "请将动作指导保存为 UTF-8 编码。")?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut fields = match extension {
        "json" => json(text)?,
        "md" | "markdown" => markdown(text)?,
        _ => return Err("请选择 JSON 或 Markdown 动作指导。".into()),
    };
    if fields.text("格式") != FORMAT {
        fields.issue(format!("格式须为「{FORMAT}」。"));
    }
    let name = fields.text("动作名称");
    if name.chars().count() > 120 || name.chars().any(char::is_control) {
        fields.issue("动作名称须为单行文字，最多 120 个字。".into());
    }
    let category = match fields.text("类别").as_str() {
        "主动作" => Some(ExerciseCategory::Main),
        "辅助动作" => Some(ExerciseCategory::Supporting),
        _ => None,
    };
    if category.is_none() {
        fields.issue("类别只能填写「主动作」或「辅助动作」。".into());
    }
    use StartingPosition::*;
    let position_text = fields.text("体位");
    let position = [
        Supine, Prone, SideLying, Quadruped, Seated, Kneeling, Standing, Mixed, Unknown,
    ]
    .into_iter()
    .find(|p| crate::catalog::position_label(*p) == position_text);
    if position.is_none() {
        fields.issue(
            "体位请选择仰卧、俯卧、侧卧、四点支撑、坐姿、跪姿、站姿、混合体位或体位未注明。".into(),
        );
    }
    let primary = fields.list("主要部位");
    let secondary = fields.list("次要部位");
    let counting = fields.text("计数");
    let guidance = GuidancePin {
        purpose: fields.text("目的"),
        starting_position: fields.text("起始姿势"),
        steps: fields
            .list("动作步骤")
            .into_iter()
            .enumerate()
            .map(|(i, text)| GuidanceStep {
                order: i as u32 + 1,
                text,
            })
            .collect(),
        breathing: fields.text("呼吸"),
        tempo_or_pacing: fields.text("节奏"),
        intended_sensations: fields.list("预期感受"),
        common_compensations: fields.list("常见错误"),
        stop_criteria: fields.list("停止条件"),
        regressions: fields.list("降低难度"),
        progressions: fields.list("增加难度"),
        equipment: fields.list("器械"),
        applicability: fields.text("适用范围"),
        cautions: fields.text("注意事项"),
    };
    for key in std::mem::take(&mut fields.values).keys() {
        fields.issue(format!("模板中没有「{}」，请删除或更正名称。", label(key)));
    }
    match (category, position) {
        (Some(category), Some(position)) if fields.issues.is_empty() => Ok(ExerciseFile {
            name,
            category,
            position,
            primary,
            secondary,
            counting,
            guidance,
        }),
        _ => Err(format!(
            "请按动作指导模板修正以下问题：\n• {}",
            fields.issues.join("\n• ")
        )),
    }
}

pub struct PreparedImage {
    pub(crate) png: Vec<u8>,
    pub(crate) sha256: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) thumbnail: Vec<u8>,
}

pub(crate) fn decode_image(
    bytes: &[u8],
    format: ImageFormat,
) -> Result<DynamicImage, &'static str> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    reader.limits(limits);
    let invalid = "示意图无法解码或尺寸过大，请换用宽高均不超过 16,384 像素的图片。";
    let mut decoder = reader.into_decoder().map_err(|_| invalid)?;
    let orientation = decoder.orientation().map_err(|_| invalid)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| invalid)?;
    if image.width() == 0 || image.height() == 0 {
        return Err(invalid);
    }
    if format != ImageFormat::Png {
        image.apply_orientation(orientation);
    }
    Ok(image)
}

pub(crate) fn png_bytes(image: &DynamicImage) -> Result<Vec<u8>, &'static str> {
    let mut output = Cursor::new(Vec::new());
    image
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|_| "无法生成 PNG，请更换图片。")?;
    Ok(output.into_inner())
}

pub fn prepare_image(bytes: Vec<u8>) -> Result<PreparedImage, &'static str> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("示意图不能超过 16 MiB，请压缩后再上传。");
    }
    let format = match image::guess_format(&bytes) {
        Ok(format @ (ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)) => format,
        _ => return Err("请选择有效的 PNG、JPG、JPEG 或 WebP 示意图。"),
    };
    let image = decode_image(&bytes, format)?;
    let png = if format == ImageFormat::Png {
        bytes
    } else {
        png_bytes(&image)?
    };
    if png.len() > MAX_IMAGE_BYTES {
        return Err("转换后的 PNG 超过 16 MiB，请减小图片尺寸后再导入。");
    }
    Ok(PreparedImage {
        sha256: sha256_hex(&png),
        png,
        width: image.width(),
        height: image.height(),
        thumbnail: png_bytes(&image.thumbnail(320, 320))?,
    })
}
