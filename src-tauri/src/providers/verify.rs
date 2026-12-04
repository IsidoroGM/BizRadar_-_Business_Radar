use super::{
    excerpts::Excerpt,
    pages::{directory_listing, domain, Page},
};
use crate::domain::{
    names, normalized, Company, Conflict, Evidence, Location, Query, Row, Status, PROVINCES,
    SEGMENTS, TOWNS,
};
use regex::Regex;
use schemars::JsonSchema;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, sync::LazyLock};
use url::Url;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    value: String,
    source: usize,
    #[schemars(skip)]
    #[serde(default)]
    quote: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Site {
    kind: SiteKind,
    address: Fact,
    municipality: String,
    province: String,
    postcode: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum SiteKind {
    Sede,
    Sucursal,
    Establecimiento,
}

impl SiteKind {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Sede => "sede",
            Self::Sucursal => "sucursal",
            Self::Establecimiento => "establecimiento",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Origin {
    Corporativa,
    Autorizada,
    Otra,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Extraction {
    origin: Origin,
    #[schemars(required)]
    name: Option<Fact>,
    legal_name: Option<Fact>,
    tax_id: Option<Fact>,
    #[schemars(required)]
    activity: Option<Fact>,
    segments: Vec<String>,
    #[schemars(required)]
    email: Option<Fact>,
    phone: Option<Fact>,
    locations: Vec<Site>,
    #[serde(default)]
    conflicts: Vec<Discrepancy>,
    outside_segment: Option<Fact>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Discrepancy {
    field: String,
    first: Fact,
    second: Fact,
}

impl Fact {
    fn cite(&mut self, excerpts: &[Excerpt<'_>]) {
        self.quote.clear();
        let value = self.value.trim();
        if !(2..=240).contains(&value.chars().count()) {
            return;
        }
        let exact = |excerpt: &Excerpt<'_>| excerpt.text.contains(value);
        let excerpt = excerpts
            .get(self.source)
            .filter(|excerpt| exact(excerpt))
            .or_else(|| {
                let mut matches = excerpts.iter().filter(|excerpt| exact(excerpt));
                let first = matches.next()?;
                matches
                    .all(|other| other.page == first.page)
                    .then_some(first)
            });
        let Some((excerpt, (before, after))) = excerpt
            .and_then(|excerpt| excerpt.text.split_once(value).map(|parts| (excerpt, parts)))
        else {
            return;
        };
        let start = before.char_indices().rev().nth(79).map_or(0, |(i, _)| i);
        self.quote.extend(before[start..].chars());
        self.quote.push_str(value);
        let remaining = 420 - self.quote.chars().count();
        self.quote.extend(after.chars().take(remaining));
        self.source = excerpt.page;
    }
}

impl Extraction {
    pub fn cite(&mut self, excerpts: &[Excerpt<'_>]) {
        for fact in [
            &mut self.name,
            &mut self.legal_name,
            &mut self.tax_id,
            &mut self.activity,
            &mut self.email,
            &mut self.phone,
            &mut self.outside_segment,
        ]
        .into_iter()
        .flatten()
        {
            fact.cite(excerpts);
        }
        for site in &mut self.locations {
            site.address.cite(excerpts);
        }
        for conflict in &mut self.conflicts {
            conflict.first.cite(excerpts);
            conflict.second.cite(excerpts);
        }
    }
}

pub struct Observation {
    pub row: Row,
    tax_id: Option<String>,
    domain: String,
    addresses: BTreeSet<String>,
}

fn pattern(regex: &str) -> Regex {
    Regex::new(regex).expect("Expresión fija válida")
}
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i)^[a-z0-9!#$%&'*+/=?^_`{|}~-]+(?:\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*@(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$",
    )
});
static PHONE: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\+?[0-9][0-9 ()-]{7,20}[0-9]$"));
static TAX: LazyLock<Regex> = LazyLock::new(|| pattern(r"^[ABCDEFGHJNPQRSUVW][0-9]{7}[0-9A-J]$"));
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"\b(calle|c|cl|avenida|av|avda|plaza|pl|paseo|p [ºo]|pza|carretera|ctra|poligono|pol|camino|travesia|ronda|rambla|carrer|avinguda|plaza|urbanizacion|rua|kalea|errepidea|barrio|parque|autovia|via)\b",
    )
});
static NUMBER: LazyLock<Regex> = LazyLock::new(|| pattern(r"\b[0-9]{1,4}[a-z]?\b|\bs n\b"));
static POSTCODE: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\d{5}$"));

pub fn id(prefix: &str, key: &str) -> String {
    format!(
        "{prefix}-{:032x}",
        Sha256::digest(key.as_bytes())[..16]
            .iter()
            .fold(0u128, |sum, byte| (sum << 8) | u128::from(*byte))
    )
}

pub(super) fn has_words(container: &str, words: &str) -> bool {
    let words = normalized(words);
    !words.is_empty() && format!(" {} ", normalized(container)).contains(&format!(" {words} "))
}

fn evidence(
    pages: &[Page],
    fact: &Fact,
    field: &str,
    location: Option<String>,
) -> Option<Evidence> {
    let page = pages.get(fact.source)?;
    let value = fact.value.trim();
    let quote = fact.quote.trim();
    if !(2..=240).contains(&value.chars().count())
        || !(6..=420).contains(&quote.chars().count())
        || !page.text.contains(quote)
        || !quote.contains(value)
    {
        return None;
    }
    Some(Evidence {
        id: id(
            "ev",
            &format!(
                "{field}|{}|{}|{quote}",
                page.url,
                location.as_deref().unwrap_or("")
            ),
        ),
        ubicacion_id: location,
        campo: field.into(),
        url: page.url.to_string(),
        consultada_en: page.consulted,
        detalle: quote.into(),
    })
}

fn put(
    pages: &[Page],
    list: &mut Vec<Evidence>,
    fact: Option<&Fact>,
    field: &str,
    valid: impl Fn(&str) -> bool,
) -> Option<String> {
    let fact = fact?;
    let value = fact.value.trim();
    if !valid(value) {
        return None;
    }
    list.push(evidence(pages, fact, field, None)?);
    Some(value.into())
}

pub(super) fn corporate_email(value: &str, company_domain: &str) -> bool {
    let Some((local, host)) = value.rsplit_once('@') else {
        return false;
    };
    if !EMAIL.is_match(value) || value.len() > 254 || local.len() > 64 {
        return false;
    }
    let local = local.to_ascii_lowercase();
    let first = local.split(['.', '-', '_', '+']).next().unwrap_or("");
    let generic = [
        "contacto",
        "contact",
        "contacte",
        "info",
        "informacion",
        "administracion",
        "administracio",
        "comercial",
        "ventas",
        "oficina",
        "oficinas",
        "recepcion",
        "atencion",
        "presupuestos",
        "hola",
        "hello",
        "office",
        "pedidos",
        "central",
        "general",
        "clientes",
        "consultas",
        "estudio",
        "secretaria",
        "empresa",
        "mail",
    ];
    generic.contains(&first)
        || (!host.is_empty() && local == company_domain.split('.').next().unwrap_or(""))
}

fn authorized(facts: &Extraction, pages: &[Page]) -> bool {
    let Some(first) = pages.first() else {
        return false;
    };
    if pages.iter().any(|page| directory_listing(&page.url)) {
        return false;
    }
    if facts.origin == Origin::Autorizada {
        return pages.iter().all(|page| {
            let host = domain(&page.url);
            ["gob.es", "boe.es", "coam.org", "coac.net", "coacyle.com"]
                .iter()
                .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
        });
    }
    let host = domain(&first.url);
    if pages.iter().any(|page| domain(&page.url) != host) {
        return false;
    }
    let own_mail = facts.email.as_ref().is_some_and(|mail| {
        let value = mail.value.trim();
        value
            .rsplit_once('@')
            .is_some_and(|(_, target)| target.eq_ignore_ascii_case(&host))
            && corporate_email(value, &host)
            && evidence(pages, mail, "correo", None).is_some()
    });
    [facts.name.as_ref(), facts.legal_name.as_ref()]
        .into_iter()
        .flatten()
        .any(|name| {
            if evidence(pages, name, "identidad", None).is_none() {
                return false;
            }
            let branded = brand_matches(pages, &name.value);
            let in_title = pages.iter().any(|page| has_words(&page.title, &name.value));
            (facts.origin == Origin::Corporativa && branded)
                || (own_mail && in_title && (facts.origin == Origin::Corporativa || branded))
        })
}

pub(super) fn brand_matches(pages: &[Page], name: &str) -> bool {
    let Some(first) = pages.first() else {
        return false;
    };
    let host = domain(&first.url);
    let brand = normalized(name);
    let significant = brand.split_whitespace().filter(|token| {
        token.len() >= 4
            && ![
                "empresa",
                "construccion",
                "construcciones",
                "reformas",
                "servicios",
                "grupo",
                "materiales",
            ]
            .contains(token)
    });
    let compact = brand.replace(' ', "");
    let label = host.split('.').next().unwrap_or("").replace('-', "");
    let named_in_host = label.len() >= 4 && compact.contains(&label);
    let named_in_title = pages.iter().any(|page| has_words(&page.title, name));
    named_in_host || named_in_title && significant.clone().any(|word| label.contains(word))
}

pub(super) fn has_street_address(wording: &str) -> bool {
    ADDRESS.is_match(wording) && NUMBER.is_match(wording)
}

fn site(
    query: &Query,
    pages: &[Page],
    site: &Site,
    company_id: &str,
) -> Option<(Location, Evidence, bool)> {
    let quote = &site.address.quote;
    let address = site.address.value.trim();
    let normalized_address = normalized(address);
    if !has_street_address(&normalized_address)
        || normalized_address.contains("apartado postal")
        || normalized_address.contains("apartado de correos")
        || !has_words(quote, &site.municipality)
    {
        return None;
    }
    let postal = site
        .postcode
        .as_ref()
        .filter(|value| POSTCODE.is_match(value) && has_words(quote, value));
    let town_name = normalized(&site.municipality);
    let province_name = normalized(&site.province);
    let candidates: Vec<_> = TOWNS
        .iter()
        .filter(|(_, name)| names(name).contains(&town_name))
        .collect();
    let mut matches = candidates.iter().copied().filter(|(code, _)| {
        let province = &PROVINCES[&code[..2]];
        let by_name = !province_name.is_empty() && names(province).contains(&province_name);
        let by_text = by_name && has_words(quote, &site.province);
        let by_postal = postal.is_some_and(|postal| postal.starts_with(&code[..2]));
        (province_name.is_empty() || by_name)
            && postal.is_none_or(|_| by_postal)
            && (candidates.len() == 1 || by_postal || by_text)
    });
    let (code, town) = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    let location_id = id("ubi", &format!("{company_id}|{code}|{normalized_address}"));
    let proof = evidence(pages, &site.address, "ubicacion", Some(location_id.clone()))?;
    Some((
        Location {
            id: location_id,
            tipo: site.kind.as_str().into(),
            direccion: address.into(),
            municipio: town.clone(),
            provincia: PROVINCES[&code[..2]].clone(),
            codigo_ine: code.clone(),
            codigo_postal: postal.cloned(),
        },
        proof,
        query.includes(code),
    ))
}

pub(super) fn matches_segment(kind: &str, activity: &str) -> bool {
    let wording = normalized(activity);
    let mentions = |pieces: &[&str]| pieces.iter().any(|piece| wording.contains(piece));
    let work = mentions(&[
        "aplic",
        "instal",
        "coloc",
        "ejecu",
        "trabajamos",
        "trabaja en",
        "trabajan en",
        "trabajando en",
        "trabajos de",
        "trabajos en",
        "especializ",
        "impermeabilizamos",
        "realizamos",
        "realizando",
    ]);
    match kind {
        "constructoras-edificios" => {
            mentions(&["constru", "edifica"])
                && mentions(&["edific", "viviend", "residencial", "obra nueva"])
        }
        "obra-nueva" => mentions(&[
            "obra nueva",
            "nueva planta",
            "nueva construccion",
            "construccion de vivienda",
        ]),
        "intervencion-edificios" => {
            mentions(&["reforma", "rehabilit", "restaura"])
                && mentions(&["edific", "viviend", "inmueble", "fachada", "integral"])
        }
        "reformas" => mentions(&["reforma"]),
        "rehabilitacion" => mentions(&["rehabilit"]),
        "restauracion" => {
            mentions(&["restaura"])
                && mentions(&["edific", "inmueble", "patrimonio", "fachada", "monumento"])
        }
        "aplicacion-materiales" => {
            work && mentions(&[
                "impermeabil",
                "fachada",
                "aislam",
                "paviment",
                "material",
                "revestim",
            ])
        }
        "impermeabilizacion" => work && mentions(&["impermeabil"]),
        "fachadas" => work && mentions(&["fachada"]),
        "aislamiento" => work && mentions(&["aislam"]),
        "pavimentos" => work && mentions(&["paviment"]),
        "arquitectura" => {
            mentions(&["arquitectura"]) && mentions(&["estudio", "proyecto", "diseno"])
        }
        "distribuidores-materiales" => {
            mentions(&["distribu", "almacen", "suministr", "venta"])
                && mentions(&["material", "construccion"])
        }
        _ => false,
    }
}

pub fn placeholder(url: Option<&Url>, title: &str) -> Observation {
    let host = url.map(domain).unwrap_or_default();
    Observation {
        row: Row {
            company: Company {
                id: url
                    .map(|url| id("cand", url.as_str()))
                    .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                nombre: if !title.is_empty() {
                    title.into()
                } else if !host.is_empty() {
                    host.clone()
                } else {
                    "Candidatura sin identificar".into()
                },
                razon_social: None,
                actividad: None,
                segmentos: Vec::new(),
                correo: None,
                telefono: None,
                web: None,
                estado: Status::Pendiente,
                ubicaciones: Vec::new(),
                evidencias: Vec::new(),
            },
            reason: "Evaluación de fuentes incompleta.".into(),
            conflicts: Vec::new(),
        },
        tax_id: None,
        domain: host,
        addresses: BTreeSet::new(),
    }
}

pub fn evaluate(
    query: &Query,
    mut entry: Observation,
    pages: &[Page],
    facts: Extraction,
) -> Observation {
    if !authorized(&facts, pages) {
        entry.row.reason =
            "La procedencia corporativa o autorizada de la fuente no está acreditada.".into();
        return entry;
    }
    let company = &mut entry.row.company;
    let proofs = &mut company.evidencias;
    entry.domain = domain(&pages[0].url);
    let legal = put(
        pages,
        proofs,
        facts.legal_name.as_ref(),
        "identidad",
        |_| true,
    );
    let name = put(pages, proofs, facts.name.as_ref(), "identidad", |_| true).or(legal.clone());
    if let Some(name) = &name {
        company.nombre = name.clone();
    }
    company.razon_social = legal;
    entry.tax_id = put(pages, proofs, facts.tax_id.as_ref(), "identidad", |value| {
        TAX.is_match(value)
    });
    company.actividad = put(pages, proofs, facts.activity.as_ref(), "actividad", |_| {
        true
    });
    if let Some(fact) = &facts.activity {
        if company.actividad.is_some() {
            let mut matched = facts
                .segments
                .iter()
                .filter(|key| SEGMENTS.contains_key(*key) && matches_segment(key, &fact.value))
                .cloned()
                .collect::<BTreeSet<_>>();
            if facts.segments.is_empty()
                && facts.outside_segment.is_none()
                && matches_segment(&query.segment, &fact.value)
            {
                matched.insert(query.segment.clone());
            }
            for (parent, children) in [
                ("constructoras-edificios", &["obra-nueva"][..]),
                (
                    "intervencion-edificios",
                    &["reformas", "rehabilitacion", "restauracion"][..],
                ),
                (
                    "aplicacion-materiales",
                    &[
                        "impermeabilizacion",
                        "fachadas",
                        "aislamiento",
                        "pavimentos",
                    ][..],
                ),
            ] {
                if children.iter().any(|child| matched.contains(*child)) {
                    matched.insert(parent.into());
                }
            }
            company.segmentos = matched.into_iter().collect();
        }
    }
    company.correo = put(pages, proofs, facts.email.as_ref(), "correo", |value| {
        corporate_email(value, &entry.domain)
    });
    company.telefono = put(pages, proofs, facts.phone.as_ref(), "telefono", |value| {
        PHONE.is_match(value)
    });
    if facts.origin == Origin::Corporativa && name.is_some() {
        let page = &pages[0];
        company.web = Some(page.url.origin().ascii_serialization());
        proofs.push(Evidence {
            id: id("ev", &format!("web|{}", page.url)),
            ubicacion_id: None,
            campo: "web".into(),
            url: page.url.to_string(),
            consultada_en: page.consulted,
            detalle: "Dominio de la página corporativa consultada.".into(),
        });
    }
    let company_id = &company.id;
    let mut outside = 0;
    for record in facts.locations.iter().take(30) {
        if let Some((location, proof, relevant)) = site(query, pages, record, company_id) {
            entry.addresses.insert(format!(
                "{}|{}",
                location.codigo_ine,
                normalized(&location.direccion)
            ));
            if relevant {
                if !company
                    .ubicaciones
                    .iter()
                    .any(|existing| existing.id == location.id)
                {
                    company.ubicaciones.push(location);
                }
                if !proofs.iter().any(|existing| existing.id == proof.id) {
                    proofs.push(proof);
                }
            } else {
                outside += 1;
            }
        }
    }
    if let Some(tax) = &entry.tax_id {
        company.id = id("emp", tax);
    } else if let Some(legal) = &company.razon_social {
        if let Some(address) = entry.addresses.first() {
            company.id = id(
                "emp",
                &format!("{}|{}|{address}", normalized(legal), entry.domain),
            );
        }
    }
    for conflict in facts.conflicts {
        let field = match conflict.field.as_str() {
            "identidad" | "actividad" | "ubicacion" | "correo" => conflict.field,
            _ => continue,
        };
        if conflict.first.value == conflict.second.value {
            continue;
        }
        if let (Some(a), Some(b)) = (
            evidence(pages, &conflict.first, &field, None),
            evidence(pages, &conflict.second, &field, None),
        ) {
            entry.row.conflicts.push(Conflict {
                field,
                values: vec![conflict.first.value, conflict.second.value],
                sources: vec![a.url, b.url],
            });
        }
    }
    if !entry.row.conflicts.is_empty() {
        entry.row.reason = "Hay una contradicción material entre los datos publicados.".into();
        return entry;
    }
    if let Some(proof) = facts
        .outside_segment
        .as_ref()
        .and_then(|fact| evidence(pages, fact, "actividad", None))
    {
        if !company.segmentos.contains(&query.segment) && name.is_some() {
            if !proofs.iter().any(|existing| existing.id == proof.id) {
                proofs.push(proof);
            }
            company.estado = Status::Descartada;
            entry.row.reason = "La actividad acreditada está fuera del segmento solicitado.".into();
            return entry;
        }
    }
    if outside > 0 && company.ubicaciones.is_empty() && company.segmentos.contains(&query.segment) {
        entry.row.reason = "Los establecimientos acreditados están fuera de la zona; falta probar presencia dentro.".into();
        return entry;
    }
    let missing = [
        (name.is_none(), "identidad"),
        (
            !company.segmentos.contains(&query.segment),
            "actividad del segmento",
        ),
        (
            company.ubicaciones.is_empty(),
            "establecimiento físico en la zona",
        ),
        (company.correo.is_none(), "correo profesional público"),
    ]
    .into_iter()
    .filter_map(|(missing, field)| missing.then_some(field))
    .collect::<Vec<_>>();
    if missing.is_empty() {
        company.estado = Status::Verificada;
        entry.row.reason.clear();
    } else {
        entry.row.reason = format!("Falta evidencia de {}.", missing.join(", "));
    }
    let mut keys = BTreeSet::new();
    proofs.retain(|proof| keys.insert(proof.id.clone()));
    entry
}

pub fn merge(entries: &mut Vec<Observation>, incoming: Observation) {
    let match_index = entries.iter().position(|existing| {
        let same_tax = existing.tax_id.is_some() && existing.tax_id == incoming.tax_id;
        let legal = existing
            .row
            .company
            .razon_social
            .as_deref()
            .zip(incoming.row.company.razon_social.as_deref());
        let corroborated = legal.is_some_and(|(a, b)| normalized(a) == normalized(b))
            && existing.domain == incoming.domain
            && !existing.addresses.is_disjoint(&incoming.addresses);
        existing.row.company.id == incoming.row.company.id || same_tax || corroborated
    });
    let Some(index) = match_index else {
        entries.push(incoming);
        return;
    };
    let existing = &mut entries[index];
    let old = &mut existing.row;
    let new = incoming.row;
    if let Some((a, b)) = existing
        .tax_id
        .as_ref()
        .zip(incoming.tax_id.as_ref())
        .filter(|(a, b)| a != b)
    {
        old.conflicts.push(Conflict {
            field: "identidad".into(),
            values: vec![a.clone(), b.clone()],
            sources: old
                .company
                .evidencias
                .iter()
                .chain(&new.company.evidencias)
                .filter(|item| {
                    item.campo == "identidad"
                        && (item.detalle.contains(a) || item.detalle.contains(b))
                })
                .map(|item| item.url.clone())
                .collect(),
        });
    }
    old.conflicts.extend(new.conflicts);
    let a = &mut old.company;
    let b = new.company;
    if existing.tax_id.is_none() && incoming.tax_id.is_some() {
        existing.tax_id = incoming.tax_id;
        a.id = b.id.clone();
    }
    if a.estado != Status::Verificada && b.estado == Status::Verificada {
        a.nombre = b.nombre;
        a.actividad = b.actividad;
        a.correo = b.correo;
        a.estado = b.estado;
        old.reason.clear();
    } else {
        a.actividad = a.actividad.take().or(b.actividad);
        a.correo = a.correo.take().or(b.correo);
    }
    a.razon_social = a.razon_social.take().or(b.razon_social);
    a.telefono = a.telefono.take().or(b.telefono);
    a.web = a.web.take().or(b.web);
    for segment in b.segmentos {
        if !a.segmentos.contains(&segment) {
            a.segmentos.push(segment);
        }
    }
    let mut source = b.evidencias;
    for location in b.ubicaciones {
        if let Some(prior) = a.ubicaciones.iter().find(|prior| {
            prior.codigo_ine == location.codigo_ine
                && normalized(&prior.direccion) == normalized(&location.direccion)
        }) {
            for proof in source
                .iter_mut()
                .filter(|item| item.ubicacion_id.as_ref() == Some(&location.id))
            {
                proof.ubicacion_id = Some(prior.id.clone());
            }
        } else {
            a.ubicaciones.push(location);
        }
    }
    for proof in source {
        if !a.evidencias.iter().any(|item| item.id == proof.id) {
            a.evidencias.push(proof);
        }
    }
    existing.addresses.extend(incoming.addresses);
    if !old.conflicts.is_empty() {
        a.estado = Status::Pendiente;
        old.reason = "Hay una contradicción material entre los datos publicados.".into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::{json, Value};

    fn query() -> Query {
        Query {
            segment: "distribuidores-materiales".into(),
            province: "17".into(),
            municipality: "17030".into(),
            goal: 3,
            mode: "real".into(),
            scenario: "normal".into(),
        }
    }

    fn fact(value: &str, quote: &str) -> Value {
        json!({ "value": value, "source": 0, "quote": quote })
    }

    fn fixture(
        host: &str,
        main: &str,
        extra: &str,
        contact: &str,
        tax: &str,
        variant: &str,
    ) -> (Observation, Vec<Page>, Value) {
        let url = Url::parse(&format!("https://{host}/contacto")).unwrap();
        let activity = "Venta y distribución de materiales de construcción";
        let name = "Almaterra";
        let text = format!("Bienvenido a Almaterra Materiales. {activity}. NIF público {tax}. Buzón de empresa {contact}. Nuestros almacenes: {main}. {extra}.");
        let page = Page {
            url: url.clone(),
            text,
            title: "Almaterra".into(),
            consulted: Utc::now(),
            related: vec![],
        };
        let address = |line: &str, location: &str, province: &str, postcode: &str| {
            let value = line.split(',').next().unwrap();
            json!({"kind":"sucursal","address":fact(value,line),"municipality":location,"province":province,"postcode":postcode})
        };
        let mut sites = vec![address(main, "Cabanes", "Girona", "17761")];
        if !extra.is_empty() {
            sites.push(address(extra, "Figueres", "Girona", "17600"));
        }
        let data = json!({
            "origin":"corporativa", "name":fact(name,"Bienvenido a Almaterra Materiales"), "legal_name":null,
            "tax_id":fact(tax,&format!("NIF público {tax}")), "activity":fact(activity,activity),
            "segments":[variant], "email":fact(contact,&format!("Buzón de empresa {contact}")), "phone":null,
            "locations":sites, "conflicts":[], "outside_segment":null,
        });
        (placeholder(Some(&url), name), vec![page], data)
    }

    #[test]
    fn accreditation_uses_literal_identity_and_corroborated_mail() {
        let main = "Carrer Portal 7, Cabanes, Girona 17761";
        let (_, pages, mut reply) = fixture(
            "almaterra.example",
            main,
            "",
            "ventas@almaterra.example",
            "B12345678",
            "distribuidores-materiales",
        );
        reply["origin"] = json!("otra");
        let accepted = serde_json::from_value(reply.clone()).unwrap();
        assert!(authorized(&accepted, &pages));
        reply["name"]["quote"] = json!("Frase ausente sobre Almaterra");
        assert!(!authorized(&serde_json::from_value(reply).unwrap(), &pages));

        let (_, pages, mut reply) = fixture(
            "almaterra.example",
            main,
            "",
            "ventas@ajeno.example",
            "B12345678",
            "distribuidores-materiales",
        );
        reply["origin"] = json!("otra");
        assert!(!authorized(&serde_json::from_value(reply).unwrap(), &pages));

        let (_, pages, reply) = fixture(
            "almacen-ejemplo.example",
            main,
            "",
            "ventas@almacen-ejemplo.example",
            "B12345678",
            "distribuidores-materiales",
        );
        assert!(authorized(&serde_json::from_value(reply).unwrap(), &pages));
    }

    #[test]
    fn restores_quotes_only_from_the_referenced_original_page() {
        let schema = serde_json::to_value(schemars::schema_for!(Extraction)).unwrap();
        for key in ["name", "activity", "email"] {
            assert!(schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry == key));
            assert!(!schema["properties"][key].to_string().contains("\"null\""));
        }
        assert!(has_street_address(&normalized("P.º del Prado, 7")));
        let page = Page {
            url: Url::parse("https://fuente.example/contacto").unwrap(),
            text: format!(
                "{} Correo corporativo info@fuente.example. {}",
                "á".repeat(100),
                "ñ".repeat(500)
            ),
            title: "Fuente".into(),
            consulted: Utc::now(),
            related: vec![],
        };
        let mut fact: Fact = serde_json::from_value(json!({
            "value": "info@fuente.example", "source": 0, "quote": "Cita inventada"
        }))
        .unwrap();
        fact.cite(&[Excerpt {
            page: 0,
            text: &page.text,
        }]);
        assert!(page.text.contains(&fact.quote));
        assert_eq!(fact.quote.chars().count(), 420);
        assert!(evidence(std::slice::from_ref(&page), &fact, "correo", None).is_some());
        fact.source = 1;
        fact.cite(&[Excerpt {
            page: 0,
            text: &page.text,
        }]);
        assert_eq!(fact.source, 0);
        assert!(page.text.contains(&fact.quote));
        fact.source = 2;
        fact.cite(&[
            Excerpt {
                page: 0,
                text: &page.text,
            },
            Excerpt {
                page: 1,
                text: &page.text,
            },
        ]);
        assert!(fact.quote.is_empty());
        fact.source = 0;
        fact.cite(&[Excerpt {
            page: 1,
            text: "Correo corporativo info@fuente.example",
        }]);
        assert_eq!(fact.source, 1);
        fact.source = 0;
        fact.cite(&[Excerpt {
            page: 0,
            text: "Solo otra parte de la página",
        }]);
        assert!(fact.quote.is_empty());
        fact.source = 0;
        fact.value = "info@inventado.example".into();
        fact.cite(&[Excerpt {
            page: 0,
            text: &page.text,
        }]);
        assert!(fact.quote.is_empty());
    }

    #[test]
    fn verifies_literal_evidence_and_deduplicates_a_company_across_sites() {
        let build = |street| {
            let (item, pages, facts) = fixture(
                "almaterra.example",
                street,
                "Carrer Fora 8, Figueres, Girona 17600",
                "ventas@almaterra.example",
                "B12345678",
                "distribuidores-materiales",
            );
            evaluate(
                &query(),
                item,
                &pages,
                serde_json::from_value(facts).unwrap(),
            )
        };
        let mut entries = vec![build("Carrer Portal 7, Cabanes, Girona 17761")];
        assert!(entries[0].row.company.estado == Status::Verificada);
        assert_eq!(entries[0].row.company.ubicaciones.len(), 1);
        merge(&mut entries, build("Carrer Major 5, Cabanes, Girona 17761"));
        assert_eq!(entries.len(), 1);
        let company = &entries[0].row.company;
        assert_eq!(company.ubicaciones.len(), 2);
        assert!(company.ubicaciones.iter().all(|location| company
            .evidencias
            .iter()
            .any(|proof| proof.ubicacion_id.as_ref() == Some(&location.id))));

        let (item, pages, facts) = fixture(
            "almaterra-segunda.example",
            "Carrer Portal 7, Cabanes, Girona 17761",
            "",
            "info@almaterra-segunda.example",
            "B87654321",
            "distribuidores-materiales",
        );
        merge(
            &mut entries,
            evaluate(
                &query(),
                item,
                &pages,
                serde_json::from_value(facts).unwrap(),
            ),
        );
        assert_eq!(entries.len(), 2);
        assert_ne!(entries[0].row.company.id, entries[1].row.company.id);
    }

    #[test]
    fn excludes_unsupported_specialties_and_unattributed_personal_or_invented_values() {
        for contact in [
            "persona.apellido@example.net",
            "ventas@@example.net",
            "ventas@example.net",
        ] {
            let (item, pages, mut facts) = fixture(
                "almaterra.example",
                "Carrer Portal 7, Cabanes, Girona 17761",
                "",
                contact,
                "B12345678",
                "impermeabilizacion",
            );
            if contact == "ventas@example.net" {
                facts["email"]["quote"] = json!("Cita no publicada: ventas@example.net");
            }
            let result = evaluate(
                &query(),
                item,
                &pages,
                serde_json::from_value(facts).unwrap(),
            );
            assert!(result.row.company.estado == Status::Pendiente);
            assert!(result.row.company.segmentos.is_empty());
            assert!(result.row.company.correo.is_none());
        }
    }

    #[test]
    fn material_discrepancies_and_homonymous_town_outside_scope_remain_pending() {
        let (item, pages, mut facts) = fixture(
            "almaterra.example",
            "Carrer Portal 7, Cabanes, Castellón 12180",
            "NIF alternativo B34567890",
            "ventas@example.net",
            "B12345678",
            "distribuidores-materiales",
        );
        facts["locations"][0]["province"] = json!("Castellón");
        facts["locations"][0]["postcode"] = json!("12180");
        facts["locations"].as_array_mut().unwrap().truncate(1);
        facts["conflicts"] = json!([{
            "field":"identidad", "first":fact("B12345678","NIF público B12345678"),
            "second":fact("B34567890","NIF alternativo B34567890")
        }]);
        let result = evaluate(
            &query(),
            item,
            &pages,
            serde_json::from_value(facts).unwrap(),
        );
        assert!(result.row.company.estado == Status::Pendiente);
        assert!(result.row.company.ubicaciones.is_empty());
        assert_eq!(result.row.conflicts[0].values.len(), 2);
    }
}
