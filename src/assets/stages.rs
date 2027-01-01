//! Stages as maps for the Tiled editor, with a tileset for each block set.
use super::{
    Files,
    json::{Node, hex},
    pictures,
};
use crate::data::*;
use serde_json::{Value, json};

/// Objects are placed on a grid of this size.
const CELL: usize = 16;
const BLOCK: usize = 32;
const SHEET_COLUMNS: usize = 8;
/// Spawn kinds from here up are pickups.
const PICKUP: u8 = 128;
const QUESTS: [&str; 2] = ["first quest", "second quest"];

fn property(name: &str, value: Value) -> Value {
    let kind = if value.is_string() { "string" } else { "int" };
    json!({"name": name, "type": kind, "value": value})
}
fn rows(bytes: &[u8], width: usize) -> String {
    let rows: Vec<String> = bytes.chunks(width).map(hex).collect();
    rows.join(" / ")
}
/// Colors are stored from the last to the first.
pub fn colors(palette: [u8; 4]) -> String {
    let [c3, c2, c1, c0] = palette;
    hex(&[c0, c1, c2, c3])
}
pub fn parse_colors(node: &Node) -> Result<[u8; 4], String> {
    let [c0, c1, c2, c3] = node.byte_array()?;
    Ok([c3, c2, c1, c0])
}

struct Properties<'a>(Vec<Node<'a>>, Node<'a>);
impl<'a> Properties<'a> {
    fn of(owner: &Node<'a>) -> Result<Self, String> {
        let list = owner
            .find("properties")
            .map_or(Ok(Vec::new()), |p| p.list());
        Ok(Self(list?, owner.clone()))
    }
    fn get(&self, name: &str) -> Result<Node<'a>, String> {
        for property in &self.0 {
            if property.get("name")?.text()? == name {
                return property.get("value");
            }
        }
        Err(self.1.error(format!("the property \"{name}\" is missing")))
    }
}

fn block_path(set: usize) -> String {
    format!("blocks/{set:02}.tsj")
}
/// For example `01-stage-1-1.tmj` and `03-boss-1.tmj`.
fn stage_path(entry: usize, stage: &Stage, boss: &mut usize) -> String {
    let name = match stage.number {
        [_, 0] => {
            *boss += 1;
            format!("boss-{boss}")
        }
        [stage, part] => format!("stage-{stage}-{part}"),
    };
    format!("stages/{:02}-{name}.tmj", entry + 1)
}

fn map(stage: &Stage) -> Value {
    let cells: Vec<usize> = stage.blocks.iter().map(|&b| usize::from(b) + 1).collect();
    let mut layers = vec![json!({
        "type": "tilelayer", "id": 1, "name": "blocks", "x": 0, "y": 0,
        "width": stage.width, "height": ROWS, "opacity": 1, "visible": true, "data": cells,
    })];
    let mut next = 1;
    for (quest, quest_name) in QUESTS.iter().enumerate() {
        for (list, name) in [(&stage.enemies, "enemies"), (&stage.items, "items")] {
            let mut objects = Vec::new();
            for spawn in &list[quest] {
                let name = match spawn.kind.checked_sub(PICKUP) {
                    Some(pickup) => format!("pickup {pickup}"),
                    None => format!("object {}", spawn.kind),
                };
                objects.push(json!({
                    "id": next, "name": name, "type": "", "x": spawn.column * CELL, "y": spawn.y,
                    "width": CELL, "height": CELL, "rotation": 0, "visible": true,
                }));
                next += 1;
            }
            layers.push(json!({
                "type": "objectgroup", "id": layers.len() + 1, "name": format!("{name}, {quest_name}"),
                "draworder": "topdown", "x": 0, "y": 0, "opacity": 1, "visible": quest == 0,
                "objects": objects,
            }));
        }
    }
    let mut properties = vec![
        property("stage", stage.number[0].into()),
        property("part", stage.number[1].into()),
        property("wrap", stage.wrap.into()),
        property("past_edge", hex(&stage.past_edge).into()),
    ];
    for (i, palette) in stage.palettes.into_iter().enumerate() {
        properties.push(property(
            &format!("palette_{}", i + 1),
            colors(palette).into(),
        ));
    }
    for (quest, name) in ["", "_second_quest"].iter().enumerate() {
        properties.push(property(
            &format!("events{name}"),
            stage.events[quest].into(),
        ));
        properties.push(property(&format!("path{name}"), stage.paths[quest].into()));
    }
    json!({
        "type": "map", "version": "1.10", "orientation": "orthogonal", "renderorder": "right-down",
        "infinite": false, "width": stage.width, "height": ROWS,
        "tilewidth": BLOCK, "tileheight": BLOCK,
        "nextlayerid": layers.len() + 1, "nextobjectid": next,
        "properties": properties,
        "tilesets": [{"firstgid": 1, "source": block_path(stage.block_set)}],
        "layers": layers,
    })
}

fn read_map(file: &Node) -> Result<Stage, String> {
    let properties = Properties::of(file)?;
    let width: usize = file.get("width")?.number()?;
    let height: usize = file.get("height")?.number()?;
    if height != ROWS || width == 0 || !width.is_multiple_of(ROWS) || width > 64 {
        return Err(file.error("a stage is 8, 16, 24 and so on up to 64 blocks wide, and 8 high"));
    }
    let tilesets = file.get("tilesets")?.list()?;
    let [tileset] = &tilesets[..] else {
        return Err(file.error("a stage uses one tileset"));
    };
    let source = tileset.get("source")?;
    let number = source.text()?.strip_prefix("blocks/");
    let block_set = number.and_then(|n| n.strip_suffix(".tsj")?.parse().ok());
    let block_set = block_set.ok_or_else(|| source.error("expected a tileset in blocks/"))?;
    let first: usize = tileset.get("firstgid")?.number()?;

    let mut stage = Stage {
        number: [
            properties.get("stage")?.number()?,
            properties.get("part")?.number()?,
        ],
        width,
        block_set,
        wrap: properties.get("wrap")?.number()?,
        past_edge: properties.get("past_edge")?.bytes()?,
        ..Stage::default()
    };
    for (i, palette) in stage.palettes.iter_mut().enumerate() {
        *palette = parse_colors(&properties.get(&format!("palette_{}", i + 1))?)?;
    }
    for (quest, name) in ["", "_second_quest"].iter().enumerate() {
        stage.events[quest] = properties.get(&format!("events{name}"))?.number()?;
        stage.paths[quest] = properties.get(&format!("path{name}"))?.number()?;
    }
    for layer in file.get("layers")?.list()? {
        let name = layer.get("name")?.text()?;
        if name == "blocks" {
            for cell in layer.get("data")?.list()? {
                let block = cell.number::<usize>()?.checked_sub(first);
                let block = block.and_then(|b| u8::try_from(b).ok());
                let block = block.ok_or_else(|| cell.error("every cell needs a block"))?;
                stage.blocks.push(block);
            }
            continue;
        }
        let quest = QUESTS.iter().position(|q| name.ends_with(q));
        let lists = match name.split(',').next() {
            Some("enemies") => &mut stage.enemies,
            Some("items") => &mut stage.items,
            _ => continue,
        };
        let quest = quest.ok_or_else(|| layer.error("the layer name needs its quest"))?;
        for object in layer.get("objects")?.list()? {
            lists[quest].push(read_spawn(&object)?);
        }
        lists[quest].sort_by_key(|s| s.column);
        if let Some(pair) = lists[quest].windows(2).find(|p| p[0].column == p[1].column) {
            let x = pair[0].column * CELL;
            return Err(layer.error(format!("two objects share the column at x {x}")));
        }
    }
    if stage.blocks.len() != width * ROWS {
        return Err(file.error("the layer \"blocks\" does not fill the map"));
    }
    Ok(stage)
}
fn read_spawn(object: &Node) -> Result<Spawn, String> {
    // Positions dragged in the editor snap to the grid.
    let place = |key: &str| {
        let node = object.get(key)?;
        node.decimal().map(|v| v.round().max(0.) as usize)
    };
    let column = (place("x")? + CELL / 2) / CELL;
    let y = u8::try_from(place("y")?).ok();
    let name = object.get("name")?;
    let kind = match name.text()?.split_once(' ') {
        Some(("object", kind)) => kind.parse().ok().filter(|k| (1..OBJECTS as u8).contains(k)),
        Some(("pickup", kind)) => kind.parse().ok().and_then(|k: u8| k.checked_add(PICKUP)),
        _ => None,
    };
    match (kind, y) {
        _ if column >= COLUMNS => Err(object.error("lies outside the stage")),
        (_, None) => Err(object.error("lies outside the stage")),
        (None, _) => Err(name.error("expected a name like \"object 9\" or \"pickup 3\"")),
        (Some(kind), Some(y)) => Ok(Spawn { column, kind, y }),
    }
}

fn tileset(set: usize, blocks: &[Block]) -> Value {
    let tiles = blocks.iter().enumerate().map(|(id, block)| {
        let p = block.palettes;
        let palettes = [p & 3, p >> 2 & 3, p >> 4 & 3, p >> 6];
        json!({"id": id, "properties": [
            property("tiles", rows(&block.tiles, 4).into()),
            property("collision", rows(&block.collision, 2).into()),
            property("palettes", rows(&palettes, 2).into()),
        ]})
    });
    json!({
        "type": "tileset", "version": "1.10", "name": format!("blocks {set:02}"),
        "image": format!("{set:02}.png"),
        "imagewidth": SHEET_COLUMNS * BLOCK,
        "imageheight": blocks.len().div_ceil(SHEET_COLUMNS) * BLOCK,
        "tilewidth": BLOCK, "tileheight": BLOCK, "margin": 0, "spacing": 0,
        "columns": SHEET_COLUMNS, "tilecount": blocks.len(),
        "tiles": tiles.collect::<Vec<_>>(),
    })
}
fn read_tileset(file: &Node) -> Result<Vec<Block>, String> {
    let count: usize = file.get("tilecount")?.number()?;
    if count > 256 {
        return Err(file.error("a tileset has at most 256 blocks"));
    }
    let mut blocks = vec![None; count];
    for tile in file.get("tiles")?.list()? {
        let properties = Properties::of(&tile)?;
        let node = properties.get("palettes")?;
        let palettes: [u8; 4] = node.byte_array()?;
        if palettes.iter().any(|&p| p > 3) {
            return Err(node.error("palettes go from 0 to 3"));
        }
        let id: usize = tile.get("id")?.number()?;
        let slot = blocks.get_mut(id);
        *slot.ok_or_else(|| tile.error("this block is past the tile count"))? = Some(Block {
            tiles: properties.get("tiles")?.byte_array()?,
            collision: properties.get("collision")?.byte_array()?,
            palettes: palettes.iter().rev().fold(0, |all, p| all << 2 | p),
        });
    }
    let missing = blocks.iter().position(Option::is_none);
    match missing {
        Some(id) => Err(file.error(format!("block {id} is missing"))),
        None => Ok(blocks.into_iter().flatten().collect()),
    }
}

/// Runs of one event, or of two that take turns.
fn event_runs(columns: &[u8]) -> Value {
    let mut runs = Vec::new();
    let mut i = 0;
    while i < columns.len() {
        if columns[i] == 0 {
            i += 1;
            continue;
        }
        let length = |period: usize| {
            let same = |&j: &usize| columns[j] != 0 && columns[j] == columns[j - period];
            let more = (i + period..columns.len()).take_while(same).count();
            period + more
        };
        let (one, two) = (length(1), length(2));
        let pair = columns.get(i + 1).is_some_and(|&e| e != 0) && two > one.max(2);
        let (events, length) = if pair {
            (&columns[i..i + 2], two)
        } else {
            (&columns[i..=i], one)
        };
        runs.push(json!({"from": i, "to": i + length - 1, "events": events}));
        i += length;
    }
    runs.into()
}
fn read_event_runs(runs: &Node) -> Result<Vec<u8>, String> {
    let mut columns = vec![0; COLUMNS];
    for run in runs.list()? {
        let (from, to) = (run.get("from")?.number()?, run.get("to")?.number()?);
        let events: Vec<u8> = run.get("events")?.numbers()?;
        if events.is_empty() || to >= COLUMNS || from > to {
            return Err(run.error("expected columns from 0 to 255 and at least one event"));
        }
        for (column, &event) in columns[from..=to].iter_mut().zip(events.iter().cycle()) {
            *column = event;
        }
    }
    Ok(columns)
}

pub fn save(content: &Content, looks: &[pictures::Look], files: &mut Files) -> Result<(), String> {
    let mut boss = 0;
    for (entry, stage) in content.stages.iter().enumerate() {
        files.json(&stage_path(entry, stage, &mut boss), &map(stage))?;
    }
    for (set, blocks) in content.block_sets.iter().enumerate() {
        let path = format!("stages/{}", block_path(set));
        files.json(&path, &tileset(set, blocks))?;
        let picture = pictures::blocks(blocks, &content.chr, &looks[set], SHEET_COLUMNS)?;
        files.write(&path.replace(".tsj", ".png"), &picture)?;
    }
    let events: Vec<Value> = content.events.iter().map(|e| event_runs(e)).collect();
    files.json("stages/events.json", &json!({ "events": events }))?;
    files.json("stages/paths.json", &json!({ "paths": content.paths }))
}

pub fn load(content: &mut Content, files: &Files) -> Result<(), String> {
    let mut paths = files.list("stages", "tmj")?;
    paths.sort();
    if paths.len() != STAGES {
        return Err(format!(
            "stages/: expected {STAGES} .tmj files, got {}",
            paths.len()
        ));
    }
    for path in &paths {
        content.stages.push(files.read_json(path, read_map)?);
    }
    for set in 0..files.list("stages/blocks", "tsj")?.len() {
        let path = format!("stages/{}", block_path(set));
        content
            .block_sets
            .push(files.read_json(&path, read_tileset)?);
    }
    content.events = files.read_json("stages/events.json", |file| {
        file.get("events")?
            .list()?
            .iter()
            .map(read_event_runs)
            .collect()
    })?;
    content.paths = files.read_json("stages/paths.json", |file| {
        let paths = file.get("paths")?.list()?;
        let steps = |path: &Node| path.list()?.iter().map(Node::array).collect();
        paths.iter().map(steps).collect()
    })?;
    // Every reference has to lead somewhere.
    for (stage, path) in content.stages.iter().zip(&paths) {
        let blocks = content.block_sets.get(stage.block_set);
        let blocks = blocks.ok_or_else(|| format!("{path}: unknown tileset"))?;
        if let Some(b) = stage
            .blocks
            .iter()
            .find(|&&b| usize::from(b) >= blocks.len())
        {
            return Err(format!("{path}: the tileset has no block {b}"));
        }
        if stage.events.iter().any(|&e| e >= content.events.len()) {
            return Err(format!("{path}: unknown event list"));
        }
        if stage.paths.iter().any(|&p| p >= content.paths.len()) {
            return Err(format!("{path}: unknown path"));
        }
    }
    Ok(())
}
