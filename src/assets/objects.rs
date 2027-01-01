//! Sprites, the objects that wear them, and how they move.
use super::{
    Files,
    json::{Node, hex},
    stages::{colors, parse_colors},
};
use crate::data::*;
use serde_json::{Value, json};

fn sprite_path(sprite: usize) -> String {
    format!("sprites/{sprite:02}.json")
}
fn rows(tiles: &[u8], width: usize) -> Vec<String> {
    tiles.chunks(width.max(1)).map(hex).collect()
}

fn sprite(sprite: &Sprite) -> Value {
    let poses = sprite.poses.iter().map(|pose| {
        let pictures: Vec<_> = pose.frames.iter().map(|f| f.grid).collect();
        let banks: Vec<_> = pose.frames.iter().map(|f| f.bank).collect();
        json!({
            "size": pose.size, "offset": pose.offset, "hitbox": pose.hitbox, "rate": pose.rate,
            "pictures": pictures, "tile_banks": banks,
        })
    });
    let pictures = sprite.grids.iter().enumerate().map(|(n, tiles)| {
        let uses =
            |p: &&Pose| p.cells() == tiles.len() && p.frames.iter().any(|f| f.grid == Some(n));
        let width = sprite.poses.iter().find(uses).map_or(1, |p| p.size[0]);
        rows(tiles, width.into())
    });
    json!({
        "palette": sprite.palette, "attributes": sprite.attributes, "health": sprite.health,
        "collision": sprite.collision, "group": sprite.group,
        "poses": poses.collect::<Vec<_>>(), "pictures": pictures.collect::<Vec<_>>(),
    })
}
fn read_sprite(file: &Node) -> Result<Sprite, String> {
    let pictures = file.get("pictures")?;
    let grids: Result<Vec<_>, _> = pictures.list()?.iter().map(Node::rows).collect();
    let grids = grids?;
    let mut poses = Vec::new();
    for pose in file.get("poses")?.list()? {
        let banks: [u8; FRAMES] = pose.get("tile_banks")?.array()?;
        let list = pose.get("pictures")?;
        let used: [Node; FRAMES] = list.fixed(list.list()?)?;
        let size: [u8; 2] = pose.get("size")?.array()?;
        let cells = usize::from(size[0]) * usize::from(size[1]);
        if !(1..=128).contains(&cells) {
            return Err(pose.error("a pose has from 1 to 128 tiles"));
        }
        let mut frames = [Frame::default(); FRAMES];
        for ((frame, picture), bank) in frames.iter_mut().zip(used).zip(banks) {
            frame.bank = bank;
            if picture.is_null() {
                continue;
            }
            let number: usize = picture.number()?;
            match grids.get(number) {
                Some(tiles) if tiles.len() >= cells => frame.grid = Some(number),
                Some(_) => return Err(picture.error(format!("picture {number} is too small"))),
                None => return Err(picture.error(format!("there is no picture {number}"))),
            }
        }
        poses.push(Pose {
            rate: pose.get("rate")?.number()?,
            size,
            offset: pose.get("offset")?.array()?,
            hitbox: pose.get("hitbox")?.array()?,
            frames,
        });
    }
    // One more picture is added for empty frames.
    if grids.len() > 126 {
        return Err(pictures.error("a sprite has at most 126 pictures"));
    }
    let number = |key: &str| file.get(key)?.number();
    Ok(Sprite {
        palette: number("palette")?,
        attributes: number("attributes")?,
        health: number("health")?,
        collision: number("collision")?,
        group: number("group")?,
        poses: file.get("poses")?.fixed(poses)?,
        grids,
    })
}

/// Repeated steps are written once, with a count.
fn movement(steps: &[[i8; 2]]) -> Value {
    let runs = steps.chunk_by(|a, b| a == b);
    runs.map(|run| json!([run[0][0], run[0][1], run.len()]))
        .collect()
}
fn read_movement(steps: &Node) -> Result<Vec<[i8; 2]>, String> {
    let mut all = Vec::new();
    for step in steps.list()? {
        let [dx, dy, count]: [i16; 3] = step.array()?;
        let [Ok(dx), Ok(dy)] = [dx, dy].map(i8::try_from) else {
            return Err(step.error("a step is at most 127 pixels"));
        };
        if [dx, dy] == [END as i8; 2] || !(1..=1024).contains(&count) {
            return Err(step.error("expected a step and how often it repeats"));
        }
        all.extend(std::iter::repeat_n([dx, dy], count as usize));
    }
    Ok(all)
}

pub fn save(content: &Content, files: &mut Files) -> Result<(), String> {
    for (i, s) in content.sprites.iter().enumerate() {
        files.json(&sprite_path(i), &sprite(s))?;
    }
    let objects = content.objects.iter().enumerate().map(|(kind, object)| {
        json!({
            "kind": kind, "sprite": object.sprite, "flash": object.flash,
            "palettes": object.palettes.map(colors),
        })
    });
    let objects: Vec<Value> = objects.collect();
    files.json("objects/objects.json", &json!({ "objects": objects }))?;
    let movements: Vec<Value> = content.movements.iter().map(|m| movement(m)).collect();
    let movements = json!({"order": content.movement_list, "movements": movements});
    files.json("objects/movements.json", &movements)?;
    let frames = content.effect_frames.iter().map(|frame| {
        let width = frame.size[0].into();
        json!({
            "size": frame.size, "tiles": rows(&frame.tiles, width),
            "attributes": rows(&frame.attributes, width),
        })
    });
    let frames: Vec<Value> = frames.collect();
    let effects = json!({"sequences": content.effects, "frames": frames});
    files.json("objects/effects.json", &effects)?;
    let aim: Vec<_> = content.aim.chunks(256).map(|q| rows(q, 16)).collect();
    files.json("objects/aim.json", &json!({ "quadrants": aim }))
}

pub fn load(content: &mut Content, files: &Files) -> Result<(), String> {
    for i in 0..files.list("sprites", "json")?.len() {
        content
            .sprites
            .push(files.read_json(&sprite_path(i), read_sprite)?);
    }
    let sprites = content.sprites.len();
    content.objects = files.read_json("objects/objects.json", |file| {
        let list = file.get("objects")?;
        let objects = list.list()?.into_iter().enumerate().map(|(kind, object)| {
            if object.get("kind")?.number::<usize>()? != kind {
                return Err(object.error(format!("expected kind {kind}")));
            }
            let sprite = object.get("sprite")?;
            let palettes = object.get("palettes")?;
            let colors: Result<Vec<_>, _> = palettes.list()?.iter().map(parse_colors).collect();
            Ok(Object {
                sprite: match sprite.number()? {
                    n if n < sprites => n,
                    n => return Err(sprite.error(format!("there is no sprite {n}"))),
                },
                flash: object.get("flash")?.number()?,
                palettes: palettes.fixed(colors?)?,
            })
        });
        let objects: Vec<Object> = objects.collect::<Result<_, _>>()?;
        if objects.len() != OBJECTS {
            return Err(list.error(format!("expected {OBJECTS} objects")));
        }
        Ok(objects)
    })?;
    (content.movement_list, content.movements) =
        files.read_json("objects/movements.json", |file| {
            let movements = file.get("movements")?.list()?;
            let movements: Result<Vec<_>, _> = movements.iter().map(read_movement).collect();
            let movements = movements?;
            let order = file.get("order")?;
            let list: [usize; MOVEMENTS] = order.array()?;
            if list.iter().any(|&m| m >= movements.len()) {
                return Err(order.error("there is no such movement"));
            }
            Ok((list.into(), movements))
        })?;
    (content.effects, content.effect_frames) = files.read_json("objects/effects.json", |file| {
        let mut frames = Vec::new();
        for frame in file.get("frames")?.list()? {
            let effect = EffectFrame {
                size: frame.get("size")?.array()?,
                tiles: frame.get("tiles")?.rows()?,
                attributes: frame.get("attributes")?.rows()?,
            };
            let cells = usize::from(effect.size[0]) * usize::from(effect.size[1]);
            if [effect.tiles.len(), effect.attributes.len()] != [cells; 2] || cells > 32 {
                return Err(frame.error("tiles and attributes have to match the size"));
            }
            frames.push(effect);
        }
        let list = file.get("sequences")?;
        let sequences: [Vec<u8>; EFFECTS] = {
            let all: Result<Vec<_>, _> = list.list()?.iter().map(Node::numbers).collect();
            list.fixed(all?)?
        };
        if sequences
            .iter()
            .flatten()
            .any(|&f| usize::from(f) >= frames.len())
        {
            return Err(list.error("there is no such frame"));
        }
        Ok((sequences.into(), frames))
    })?;
    content.aim = files.read_json("objects/aim.json", |file| {
        let list = file.get("quadrants")?;
        let quadrants: Result<Vec<_>, _> = list.list()?.iter().map(Node::rows).collect();
        let aim: [u8; 1024] = list.fixed(quadrants?.concat())?;
        Ok(aim.into())
    })?;
    Ok(())
}
