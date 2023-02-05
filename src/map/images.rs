use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::File,
    io::BufReader,
    path::Path,
    process::{Command, Stdio},
    rc::Rc,
};

use crate::tables::{BdatInt, Tables};

#[derive(Serialize, Deserialize, Default)]
pub struct MapImageList {
    images: HashMap<u32, Vec<ImageMetadata>>,
}

pub struct PixelCoords {
    pub file_name: Rc<str>,
    pub x: u32,
    pub z: u32,
}

#[derive(Serialize, Deserialize)]
struct ImageMetadata {
    file_name: Rc<str>,
    // Map images are oriented X+ Z+ Y-
    top: (f32, f32, f32),
    bottom: (f32, f32, f32),
    scale_factor: (f32, f32),
    priority: u32,
}

#[derive(Deserialize)]
struct MapDimensions {
    minimap: Dimensions,
}

#[derive(Deserialize)]
struct Dimensions {
    #[serde(alias = "w")]
    width: u32,
    #[serde(alias = "h")]
    height: u32,
}

#[derive(Deserialize)]
struct LayerData {
    layer: String,
    start: (f32, f32, f32),
    end: (f32, f32, f32),
}

#[derive(Deserialize)]
struct GenOutput {
    dimensions: MapDimensions,
    layer: LayerData,
}

impl MapImageList {
    pub fn load(game_dir: &Path, img_dir: &Path, tables: &Tables, rebuild: bool) -> Self {
        let cached = img_dir.join("map_img.json");
        if rebuild || !cached.exists() {
            let new = Self::extract_images(tables, game_dir, img_dir);
            serde_json::to_writer(File::create(cached).unwrap(), &new).unwrap();
            return new;
        }
        serde_json::from_reader(BufReader::new(File::open(cached).unwrap())).expect("json parse")
    }

    pub fn get_image_coords(&self, map_id: u32, (x, y, z): (f32, f32, f32)) -> Option<PixelCoords> {
        let layers = self.images.get(&map_id)?;
        let layer = layers
            .iter()
            .filter(|layer| {
                x >= layer.top.0
                    && x <= layer.bottom.0
                    && z >= layer.top.2
                    && z <= layer.bottom.2
                    && y >= layer.bottom.1
                    && y <= layer.top.1
            })
            .max_by_key(|layer| layer.priority)?;
        // The full (scale=1) image is always half the size of the actual map coordinates
        // We use scale 3 but genmap.py returns both sizes so we can use that scale factor
        Some(PixelCoords {
            file_name: layer.file_name.clone(),
            x: ((x - layer.top.0) * layer.scale_factor.0) as u32,
            z: ((z - layer.top.2) * layer.scale_factor.1) as u32,
        })
    }

    fn extract_images(tables: &Tables, game_dir: &Path, out_dir: &Path) -> Self {
        let mut map_images: HashMap<u32, Vec<ImageMetadata>> = HashMap::new();
        let level_regex = Regex::new("(.+)_(\\d+)").unwrap();
        let rescale = 2; // 1/2 TODO: make cli arg
        let rescale_ratio = 1.0 / (rescale as f32);
        for map in tables.mnu_map_info.iter() {
            let map_id = map.get_int(const_hash!("LinkMapID"));
            let priority = map.get_int(const_hash!("level_priority"));
            if priority == 127 {
                // These are minimap-only maps for some caves and overpasses
                continue;
            }
            let level_name = map[const_hash!("level_name")]
                .as_single()
                .unwrap()
                .clone()
                .into_string();
            // TODO extensions
            let captures = level_regex.captures(&level_name).unwrap();
            let map_name = &captures[1];
            let layer = (captures[2].parse::<u32>().unwrap() - 1).to_string();
            let file_name: Rc<str> = Rc::from(format!("{level_name}.png"));

            let child = Command::new("python")
                .arg("genmap.py")
                .arg("-r")
                .arg(rescale.to_string()) // 0.5x rescale
                .arg(game_dir)
                .arg(map_name)
                .arg(layer)
                .arg(out_dir.join(&*file_name).as_os_str())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();

            let output = child.wait_with_output().unwrap();
            let output: GenOutput = serde_json::from_slice(&output.stdout).unwrap();
            //oxipng::optimize(&file_name, &file_name, Default::default());
            map_images.entry(map_id).or_default().push(ImageMetadata {
                file_name,
                top: output.layer.start,
                bottom: output.layer.end,
                scale_factor: (
                    output.dimensions.minimap.width as f32
                        / (output.layer.end.0 - output.layer.start.0)
                        * rescale_ratio,
                    output.dimensions.minimap.height as f32
                        / (output.layer.end.2 - output.layer.start.2)
                        * rescale_ratio,
                ),
                priority,
            });
            println!("Built {map_id} {level_name}");
        }
        Self { images: map_images }
    }
}
