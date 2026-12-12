use crate::transform::{casts_shadow_map, shadow_map_subsets};
use crate::{load_x, Accessory, AccessoryState};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::str::SplitWhitespace;

const VERSION: &str = "MDS_SHADOW_ELIGIBILITY_V1";

struct Model {
    ready: bool,
    pmx: bool,
    materials: Vec<Material>,
}

struct Material {
    first: u32,
    count: u32,
    diffuse: f32,
    edge: f32,
    flags: u8,
    double_sided: bool,
}

struct Reader<'a>(SplitWhitespace<'a>);

impl Reader<'_> {
    fn tag(&mut self, tag: &str) -> Result<(), &'static str> {
        match self.0.next() {
            Some(value) if value == tag => Ok(()),
            _ => Err("input tag"),
        }
    }

    fn word(&mut self, max: u32) -> Result<u32, &'static str> {
        self.0
            .next()
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse().ok())
            .filter(|&v| v <= max)
            .ok_or("invalid input word")
    }

    fn flag(&mut self) -> Result<bool, &'static str> {
        Ok(self.word(1)? != 0)
    }

    fn float(&mut self) -> Result<f32, &'static str> {
        let value = f32::from_bits(self.word(u32::MAX)?);
        value
            .is_finite()
            .then_some(value)
            .ok_or("nonfinite float bits")
    }

    fn model(&mut self) -> Result<Model, &'static str> {
        let loaded = self.flag()?;
        let toon = self.flag()?;
        let pmx = self.word(2)? == 2;
        let mut materials = Vec::new();
        let mut first = 0u32;
        for _ in 0..self.word(4096)? {
            let count = self.word(i32::MAX as u32)?;
            if !count.is_multiple_of(3) {
                return Err("model range");
            }
            materials.push(Material {
                first,
                count,
                diffuse: self.float()?,
                edge: self.float()?,
                flags: self.word(255)? as u8,
                double_sided: self.flag()?,
            });
            first = first.checked_add(count).ok_or("model range")?;
        }
        Ok(Model {
            ready: loaded && toon,
            pmx,
            materials,
        })
    }

    fn accessory(&mut self, floor: &Accessory) -> Result<Accessory, &'static str> {
        let mut item = floor.clone();
        item.state = AccessoryState {
            visible: self.flag()?,
            shadow_enabled: self.flag()?,
            additive_blend: self.flag()?,
            ..Default::default()
        };
        item.materials.clear();
        for _ in 0..self.word(4096)? {
            let mut material = floor.materials[0].clone();
            material.diffuse[3] = self.float()?;
            item.materials.push(material);
        }
        Ok(item)
    }
}

fn evaluate(input: &str, floor: &Accessory) -> Result<String, &'static str> {
    let mut r = Reader(input.split_whitespace());
    r.tag(VERSION)?;
    let model_count = r.word(255)?;
    let accessory_count = r.word(255)?;
    let mut models = BTreeMap::new();
    let mut accessories = BTreeMap::new();
    for _ in 0..model_count {
        r.tag("M")?;
        if models.insert(r.word(254)?, r.model()?).is_some() {
            return Err("duplicate model slot");
        }
    }
    for _ in 0..accessory_count {
        r.tag("A")?;
        if accessories
            .insert(r.word(254)?, r.accessory(floor)?)
            .is_some()
        {
            return Err("duplicate accessory slot");
        }
    }
    if r.0.next().is_some() {
        return Err("input trailing data");
    }
    let mut output = format!("BEGIN {VERSION}\n");
    for slot in 0..255 {
        if let Some(model) = models.get(&slot) {
            for i in 0..model.materials.len() {
                writeln!(output, "CANDIDATE M {slot} {i}").unwrap();
            }
        }
        if let Some(accessory) = accessories.get(&slot) {
            for i in 0..accessory.materials.len() {
                writeln!(output, "CANDIDATE A {slot} {i}").unwrap();
            }
        }
    }
    let mut ordinal = 0;
    for (slot, item) in accessories {
        if casts_shadow_map(&item.state) {
            for i in shadow_map_subsets(&item) {
                writeln!(output, "CALL {ordinal} A {slot} {i} 0 0 0").unwrap();
                ordinal += 1;
            }
        }
    }
    for (slot, model) in models {
        for (i, m) in model.materials.iter().enumerate() {
            if !model.ready
                || m.count == 0
                || m.diffuse == 0.98
                || (model.pmx && (m.edge <= 0.0 || m.flags & 4 == 0))
            {
                continue;
            }
            let cull = if m.double_sided { 1 } else { 3 };
            writeln!(
                output,
                "CALL {ordinal} M {slot} {i} {} {} {cull}",
                m.first, m.count
            )
            .unwrap();
            ordinal += 1;
        }
    }
    writeln!(output, "END {ordinal}").unwrap();
    Ok(output)
}

fn floor() -> Accessory {
    load_x(&super::input("floor-top.x")).unwrap()
}

#[test]
fn old_draw_calls() {
    let floor = floor();
    let oracle = super::input("shadow.txt");
    let mut cases = BTreeMap::new();
    for case in std::str::from_utf8(&oracle)
        .unwrap()
        .trim_end()
        .split("\n\n")
    {
        let (name, text) = case.split_once('\n').unwrap();
        let (input, expected) = text.split_at(text.find("BEGIN ").unwrap());
        let output = evaluate(input, &floor).unwrap();
        assert_eq!(output.trim_end(), expected, "{name}");
        assert!(cases.insert(name, output).is_none());
    }
    assert_eq!(cases.len(), 18);
    let missing_floor = super::input("mutant.txt");
    assert_eq!(cases["accessory-visible"].as_bytes(), missing_floor);
    assert_ne!(cases["canonical"].as_bytes(), missing_floor);
}

#[test]
fn rejects_invalid_records() {
    let floor = floor();
    for bad in [
        "0 0 extra",
        "256 0",
        "0 +1 A 0 0 1 0 0",
        "1 0 M 255 1 1 2 0",
        "1 0 M 0 1 1 3 0",
        "1 0 M 0 1 1 2 4097",
        "1 0 M 0 1 1 2 1 2 0 0 0 0",
        "1 0 M 0 1 1 2 1 3 0 0 256 0",
        "1 0 M 0 1 1 2 1 3 0 0 5 2",
        "1 0 M 0 1 1 2 3 2147483646 0 0 0 0 2147483646 0 0 0 0 6 0 0 0 0",
        "2 0 M 0 1 1 2 0 M 0 1 1 0 0",
        "0 2 A 0 1 1 0 0 A 0 1 1 0 0",
        "0 1 A 0 1 1 0 1",
        "0 1 A 0 1 1 0 1 2139095040",
        "0 1 A 0 1 1 0 1 2143289344",
    ] {
        assert!(
            evaluate(&format!("{VERSION} {bad}"), &floor).is_err(),
            "{bad}"
        );
    }
}
