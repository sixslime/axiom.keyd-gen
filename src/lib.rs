mod deserialize;

use std::collections::HashMap;
use anyhow;
use deserialize::LayoutFile;
use toml::from_str;

#[derive(Clone, Copy, Debug)]
pub enum Modifier {
    Shift,
    Alt,
    Control,
    Meta,
    AltGr,
}

pub enum BindValue {
    Key(String),
    Layer(String),
    Keyd(String),
    Noop,
}
pub struct Configuration {
    ids: Vec<String>,
    layers: Vec<Layer>,
}

pub struct Layer {
    modifiers: Vec<Modifier>,
    map: HashMap<String, String>,
}
