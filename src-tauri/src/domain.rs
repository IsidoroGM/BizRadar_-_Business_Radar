use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub const MAX_SECONDS: u64 = 120;
pub const MAX_SEARCHES: u32 = 8;
pub const MAX_PILOT: u32 = 32;

pub static TOWNS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str::<Vec<(String, String)>>(include_str!("../../datos/municipios.json"))
        .expect("Catálogo INE inválido")
        .into_iter()
        .collect()
});
pub static PROVINCES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../datos/provincias.json"))
        .expect("Provincias INE inválidas")
});
pub static SEGMENTS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../datos/segmentos.json")).expect("Segmentos inválidos")
});

#[derive(Clone, Serialize, Deserialize)]
pub struct Query {
    pub segment: String,
    pub province: String,
    pub municipality: String,
    pub goal: u32,
    pub mode: String,
    pub scenario: String,
}

impl Query {
    pub fn validate(&self) -> Result<(), String> {
        if self.goal == 0 || self.goal > i32::MAX as u32 || !SEGMENTS.contains_key(&self.segment) {
            return Err("El segmento u objetivo no es válido.".into());
        }
        if self.province.is_empty() && self.municipality.is_empty() {
            return Err("Indica una provincia o un municipio.".into());
        }
        if !self.province.is_empty() && !PROVINCES.contains_key(&self.province) {
            return Err("Provincia desconocida.".into());
        }
        if !self.municipality.is_empty()
            && (!TOWNS.contains_key(&self.municipality)
                || !self.municipality.starts_with(&self.province))
        {
            return Err("Municipio desconocido o incompatible con la provincia.".into());
        }
        Ok(())
    }

    pub fn includes(&self, code: &str) -> bool {
        if self.municipality.is_empty() {
            code.starts_with(&self.province)
        } else {
            code == self.municipality
        }
    }

    pub fn area(&self) -> String {
        if let Some(town) = TOWNS.get(&self.municipality) {
            format!("{town}, {}", PROVINCES[&self.municipality[..2]])
        } else {
            PROVINCES[&self.province].clone()
        }
    }
}

pub fn normalized(text: &str) -> String {
    text.nfd()
        .filter(|&ch| !is_combining_mark(ch))
        .flat_map(char::to_lowercase)
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn names(name: &str) -> Vec<String> {
    let (base, article) = name.split_once(',').unwrap_or((name, ""));
    let mut aliases = vec![normalized(name)];
    for variant in base.split('/') {
        aliases.push(normalized(variant));
        if !article.is_empty() {
            aliases.push(normalized(&format!(
                "{} {}",
                article.trim(),
                variant.trim()
            )));
        }
    }
    aliases
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Verificada,
    Pendiente,
    Descartada,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Location {
    pub id: String,
    pub tipo: String,
    pub direccion: String,
    pub municipio: String,
    pub provincia: String,
    pub codigo_ine: String,
    pub codigo_postal: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub id: String,
    pub ubicacion_id: Option<String>,
    pub campo: String,
    pub url: String,
    pub consultada_en: DateTime<Utc>,
    pub detalle: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub nombre: String,
    pub razon_social: Option<String>,
    pub actividad: Option<String>,
    pub segmentos: Vec<String>,
    pub correo: Option<String>,
    pub telefono: Option<String>,
    pub web: Option<String>,
    pub estado: Status,
    pub ubicaciones: Vec<Location>,
    pub evidencias: Vec<Evidence>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Conflict {
    pub field: String,
    pub values: Vec<String>,
    pub sources: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Row {
    pub company: Company,
    pub reason: String,
    pub conflicts: Vec<Conflict>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Usage {
    pub searches: u32,
    #[serde(default)]
    pub accepted: u32,
    pub pages: u32,
    pub model: u32,
    pub currency: String,
    pub minor: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Limits {
    pub seconds: u64,
    pub searches: u32,
    pub pilot: u32,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Discovery {
    pub returned: Vec<String>,
    pub reviewed: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Execution {
    pub id: String,
    pub query: Query,
    pub started: DateTime<Utc>,
    pub ended: DateTime<Utc>,
    pub elapsed: u64,
    pub reason: String,
    pub stop: String,
    pub issues: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery: Option<Discovery>,
    pub rows: Vec<Row>,
    pub raw: usize,
    pub usage: Usage,
    pub limits: Limits,
}
