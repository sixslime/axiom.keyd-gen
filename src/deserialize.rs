use serde::Deserialize;
use toml::Table;

#[derive(Deserialize, Debug)]
pub struct LayoutFile {
    layer: Table,
}

#[derive(Deserialize, Debug)]
pub struct Layer {
    modifiers: Vec<String>,
    map: Table,
}
