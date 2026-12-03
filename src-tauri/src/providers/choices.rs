use super::{
    excerpts::{Excerpt, MAILBOX},
    pages::{domain, Page},
    verify::{brand_matches, corporate_email, has_street_address, has_words, matches_segment},
};
use crate::domain::{normalized, Query, TOWNS};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

static SITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:calle|carrer|avenida|avda|paseo|p\.\s*[º°]|carretera|pol[ií]gono|c\s*/)\s+[^.!?]{4,115}?\b([0-9]{5})\b").unwrap()
});
static POSTAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[0-9]{5}\b").unwrap());
static LABELLED_TAX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:cif|nif)\s*[:.]?\s*([ABCDEFGHJNPQRSUVW][0-9]{7}[0-9A-J])\b").unwrap()
});
static SPANISH_PHONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\+34[- ]?)?\b[6789](?:[- ]?[0-9]){8}\b").unwrap());
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]+").unwrap());

#[derive(Clone, Copy)]
struct Choice<'a> {
    text: &'a str,
    source: usize,
}

struct SiteChoice<'a> {
    address: Choice<'a>,
    postal: &'a str,
    town: &'static str,
}

pub struct Choices<'a> {
    names: Vec<Choice<'a>>,
    activities: Vec<Choice<'a>>,
    emails: Vec<Choice<'a>>,
    taxes: Vec<Choice<'a>>,
    phones: Vec<Choice<'a>>,
    sites: Vec<SiteChoice<'a>>,
}

fn address_key(address: &str) -> String {
    let wording = normalized(address);
    let Some((kind, rest)) = wording.split_once(' ') else {
        return wording;
    };
    match kind {
        "av" | "avda" => format!("avenida {rest}"),
        "c" | "cl" => format!("calle {rest}"),
        _ => wording,
    }
}

fn take_unique<'a>(choices: impl IntoIterator<Item = Choice<'a>>, limit: usize) -> Vec<Choice<'a>> {
    let mut unique = Vec::new();
    for choice in choices {
        if !unique
            .iter()
            .any(|prior: &Choice<'_>| prior.text.eq_ignore_ascii_case(choice.text))
        {
            unique.push(choice);
            if unique.len() == limit {
                break;
            }
        }
    }
    unique
}

impl<'a> Choices<'a> {
    pub fn from_excerpts(query: &Query, pages: &[Page], excerpts: &[Excerpt<'a>]) -> Option<Self> {
        let host = domain(&pages.first()?.url);
        let mut names = Vec::new();
        let mut activities = Vec::new();
        let mut emails = Vec::new();
        let mut taxes = Vec::new();
        let mut phones = Vec::new();
        for (source, excerpt) in excerpts.iter().enumerate() {
            taxes.extend(
                LABELLED_TAX
                    .captures_iter(excerpt.text)
                    .filter_map(|item| item.get(1))
                    .map(|item| Choice {
                        text: item.as_str(),
                        source,
                    }),
            );
            phones.extend(SPANISH_PHONE.find_iter(excerpt.text).map(|item| Choice {
                text: item.as_str(),
                source,
            }));
            let words = WORD.find_iter(excerpt.text).collect::<Vec<_>>();
            let mailboxes = MAILBOX.find_iter(excerpt.text).collect::<Vec<_>>();
            for (start, word) in words.iter().enumerate() {
                for end in start..(start + 6).min(words.len()) {
                    let text = &excerpt.text[word.start()..words[end].end()];
                    let in_title = pages.iter().any(|page| has_words(&page.title, text));
                    if text.chars().count() <= 80
                        && (in_title || start == end)
                        && !mailboxes.iter().any(|mail| {
                            mail.start() < words[end].end() && word.start() < mail.end()
                        })
                        && brand_matches(pages, text)
                    {
                        names.push(((in_title, end - start + 1), Choice { text, source }));
                    }
                }
            }
            let mut start = 0;
            let boundaries = mailboxes
                .iter()
                .map(|mail| (mail.start(), mail.end()))
                .chain(std::iter::once((excerpt.text.len(), excerpt.text.len())));
            for (end, next_start) in boundaries {
                for sentence in excerpt.text[start..end].split_inclusive(['.', '!', '?']) {
                    let text = sentence.trim();
                    if (20..=200).contains(&text.chars().count())
                        && matches_segment(&query.segment, text)
                    {
                        activities.push(Choice { text, source });
                    }
                }
                start = next_start;
            }
            for mailbox in mailboxes {
                let text = mailbox.as_str();
                if corporate_email(text, &host) {
                    emails.push(Choice { text, source });
                }
            }
        }
        names.sort_by_key(|(words, _)| std::cmp::Reverse(*words));
        let result = Self {
            names: take_unique(names.into_iter().map(|(_, choice)| choice), 3),
            activities: take_unique(activities, 2),
            emails: take_unique(emails, 3),
            taxes: take_unique(taxes, 3),
            phones: take_unique(phones, 3),
            sites: Self::site_options(query, excerpts),
        };
        let has_choices = !result.sites.is_empty() || result.fields().next().is_some();
        has_choices.then_some(result)
    }

    fn site_options(query: &Query, excerpts: &[Excerpt<'a>]) -> Vec<SiteChoice<'a>> {
        let Some(town) = TOWNS.get(&query.municipality) else {
            return Vec::new();
        };
        let Some(province) = query.municipality.get(..2) else {
            return Vec::new();
        };
        let mut postcodes = excerpts
            .iter()
            .flat_map(|excerpt| POSTAL.find_iter(excerpt.text));
        let Some(first) = postcodes.next().map(|postal| postal.as_str()) else {
            return Vec::new();
        };
        if !first.starts_with(province) || postcodes.any(|postal| postal.as_str() != first) {
            return Vec::new();
        }
        let mut sites: Vec<SiteChoice<'_>> = Vec::new();
        for (source, excerpt) in excerpts.iter().enumerate() {
            for captures in SITE.captures_iter(excerpt.text) {
                let span = captures.get(0).unwrap();
                let postal = captures.get(1).unwrap();
                let address =
                    excerpt.text[span.start()..postal.start()].trim_end_matches([',', ' ']);
                let suffix = excerpt.text[postal.end()..].trim_start_matches([',', ' ']);
                let wording = address_key(address);
                let town_name = normalized(town);
                let matches_town = normalized(suffix)
                    .strip_prefix(&town_name)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '));
                if matches_town
                    && has_street_address(&wording)
                    && !sites
                        .iter()
                        .any(|site| address_key(site.address.text) == wording)
                {
                    sites.push(SiteChoice {
                        address: Choice {
                            text: address,
                            source,
                        },
                        postal: postal.as_str(),
                        town,
                    });
                }
            }
        }
        // Use the complete location schema if more than one address needs to be interpreted.
        if sites.len() != 1 {
            return Vec::new();
        }
        sites
    }

    fn fields(&self) -> impl Iterator<Item = (&'static str, &[Choice<'a>])> {
        [
            ("name", self.names.as_slice()),
            ("activity", self.activities.as_slice()),
            ("email", self.emails.as_slice()),
            ("tax_id", self.taxes.as_slice()),
            ("phone", self.phones.as_slice()),
        ]
        .into_iter()
        .filter(|(_, choices)| !choices.is_empty())
    }

    pub fn can_support_segment(&self, segment: &str) -> bool {
        self.activities.is_empty()
            || self
                .activities
                .iter()
                .any(|choice| matches_segment(segment, choice.text))
    }

    pub fn direct_reply(
        &self,
        query: &Query,
        pages: &[Page],
        excerpts: &[Excerpt<'_>],
    ) -> Option<Value> {
        let [site] = self.sites.as_slice() else {
            return None;
        };
        let [email] = self.emails.as_slice() else {
            return None;
        };
        let name = self.names.first()?;
        if self
            .names
            .iter()
            .any(|other| !has_words(name.text, other.text))
        {
            return None;
        }
        let site_source = excerpts.get(site.address.source)?;
        let email_source = excerpts.get(email.source)?;
        if site_source.page != email_source.page {
            return None;
        }
        let text = &pages.get(site_source.page)?.text;
        let has_contact_block = text
            .match_indices(site.address.text)
            .any(|(start, address)| {
                let end = start + address.len();
                let before = text[..start].chars().rev().take(120).collect::<Vec<_>>();
                let after = text[end..].chars().take(160);
                let block: String = before
                    .into_iter()
                    .rev()
                    .chain(address.chars())
                    .chain(after)
                    .collect();
                let wording = normalized(&block);
                has_words(&block, email.text)
                    && [
                        "contact",
                        "direccion",
                        "domicilio",
                        "visitanos",
                        "ubicacion",
                        "estamos",
                    ]
                    .iter()
                    .any(|label| wording.contains(label))
                    && !["ejemplo", "direccion de obra", "zona de servicio"]
                        .iter()
                        .any(|label| wording.contains(label))
            });
        if !has_contact_block {
            return None;
        }
        let activity = self
            .activities
            .iter()
            .position(|choice| matches_segment(&query.segment, choice.text))?;
        let mut reply = json!({
            "origin": "corporativa",
            "name": 0,
            "activity": activity,
            "segments": [query.segment],
            "email": 0,
            "locations": [0],
        });
        if self.phones.len() == 1 {
            reply["phone"] = json!(0);
        }
        if self.taxes.len() == 1 {
            reply["tax_id"] = json!(0);
        }
        self.resolve(&mut reply)?;
        Some(reply)
    }

    pub fn payload(&self) -> Value {
        let mut options = serde_json::Map::new();
        for (field, choices) in self.fields() {
            options.insert(
                field.into(),
                json!(choices.iter().map(|choice| choice.text).collect::<Vec<_>>()),
            );
        }
        if let Some(site) = self.sites.first() {
            options.insert("locations".into(), json!([site.address.text]));
        }
        Value::Object(options)
    }

    pub fn apply_to_schema(&self, schema: &mut Value) {
        for (field, choices) in self.fields() {
            schema["properties"][field] = json!({
                "type": "integer",
                "enum": (-1..choices.len() as i64).collect::<Vec<_>>(),
            });
        }
        if !self.sites.is_empty() {
            schema["properties"]["locations"] =
                json!({"type":"array","maxItems":1,"items":{"type":"integer","enum":[0]}});
        }
    }

    pub fn resolve(&self, reply: &mut Value) -> Option<()> {
        let fields = reply.as_object_mut()?;
        for (field, choices) in self.fields() {
            let Some(value) = fields.get(field) else {
                if matches!(field, "tax_id" | "phone") {
                    continue;
                }
                return None;
            };
            let index = value.as_i64()?;
            let fact = if index == -1 {
                Value::Null
            } else {
                let choice = choices.get(usize::try_from(index).ok()?)?;
                json!({"value": choice.text, "source": choice.source})
            };
            fields.insert(field.into(), fact);
        }
        if let Some(site) = self.sites.first() {
            let indices = fields.get("locations")?.as_array()?;
            let locations = match indices.as_slice() {
                [] => json!([]),
                [index] if index.as_i64() == Some(0) => json!([{
                    "kind":"establecimiento", "address":{"value":site.address.text,"source":site.address.source},
                    "municipality":site.town,"province":"","postcode":site.postal,
                }]),
                _ => return None,
            };
            fields.insert("locations".into(), locations);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_only_listed_literals_and_preserves_their_sources() {
        let query = Query {
            segment: "impermeabilizacion".into(),
            province: "47".into(),
            municipality: "47186".into(),
            goal: 1,
            mode: "real".into(),
            scenario: "normal".into(),
        };
        let url = url::Url::parse("https://selladoslinde.example/").unwrap();
        let page = super::super::pages::extract(url, "<title>Sellados Linde</title><p>Sellados Linde. Aplicamos impermeabilización en cubiertas. contacto@selladoslinde.example</p>").unwrap();
        let excerpts = [
            Excerpt {
                page: 0,
                text: "Sellados Linde. Aplicamos impermeabilización en cubiertas.",
            },
            Excerpt {
                page: 0,
                text: "contacto@selladoslinde.example",
            },
        ];
        let mut options = Choices::from_excerpts(&query, &[page], &excerpts).unwrap();
        let mut reply = json!({"name": 0, "activity": 0, "email": 0});
        assert!(options.resolve(&mut reply).is_some());
        assert_eq!(reply["name"], json!({"value":"Sellados Linde","source":0}));
        assert_eq!(
            reply["activity"],
            json!({"value":"Aplicamos impermeabilización en cubiertas.","source":0})
        );
        assert_eq!(
            reply["email"],
            json!({"value":"contacto@selladoslinde.example","source":1})
        );
        assert!(options
            .resolve(&mut json!({"name":0, "activity":10, "email":0}))
            .is_none());
        let mut declined = json!({"name":-1, "activity":-1, "email":-1});
        assert!(options.resolve(&mut declined).is_some());
        assert!(declined["name"].is_null());
        assert!(options.can_support_segment("impermeabilizacion"));
        assert!(!options.can_support_segment("arquitectura"));
        options.activities.clear();
        assert!(options.can_support_segment("arquitectura"));
        assert_eq!(options.fields().count(), 2);
        let literal = json!({"value":"Aplicamos impermeabilización en cubiertas.", "source":0});
        let mut reply = json!({"name":0, "activity":literal, "email":0});
        assert!(options.resolve(&mut reply).is_some());
        assert_eq!(reply["activity"], literal);
        let local = [Excerpt {
            page: 0,
            text: "Dirección: P.º Arco de Ladrillo, 92, 47008 Valladolid",
        }];
        options.sites = Choices::site_options(&query, &local);
        let mut reply = json!({"name":0,"email":0,"locations":[0]});
        assert!(options.resolve(&mut reply).is_some());
        assert_eq!(
            reply["locations"][0]["address"]["value"],
            "P.º Arco de Ladrillo, 92"
        );
        assert_eq!(reply["locations"][0]["postcode"], "47008");
        let several = [Excerpt {
            page: 0,
            text: "Calle Laguna 18, 47001 Valladolid. Paseo Prado 7, 28001 Madrid.",
        }];
        assert!(Choices::site_options(&query, &several).is_empty());
        options.taxes = vec![Choice {
            text: "B12345678",
            source: 0,
        }];
        options.phones = vec![Choice {
            text: "983 12 34 56",
            source: 0,
        }];
        let mut result = json!({"name":0,"email":0,"locations":[],"tax_id":0,"phone":0});
        assert!(options.resolve(&mut result).is_some());
        assert_eq!(result["tax_id"]["value"], "B12345678");
        assert_eq!(result["phone"]["value"], "983 12 34 56");
        let mut omitted = json!({"name":0,"email":0,"locations":[]});
        assert!(options.resolve(&mut omitted).is_some());
        assert!(omitted.get("phone").is_none());
    }
}
