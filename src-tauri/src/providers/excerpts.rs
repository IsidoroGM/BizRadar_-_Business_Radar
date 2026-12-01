use super::{
    pages::{domain, Page},
    verify::{corporate_email, has_street_address, matches_segment},
};
use crate::domain::{normalized, Query};
use regex::Regex;
use std::{ops::Range, sync::LazyLock};

const WINDOW_CHARS: usize = 180;
const MERGED_CHARS: usize = 260;
const MAX_EXCERPTS: usize = 5;
const EMAIL: usize = 0;
const LOCATION: usize = 1;
const ACTIVITY: usize = 2;
const IDENTITY: usize = 3;

pub(super) static MAILBOX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[a-z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-z0-9.-]+\.[a-z]{2,63}\b").unwrap()
});
static POSTCODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[0-9]{5}\b").unwrap());
static COMPANY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(cif|nif|sociedad|slu|sl|s l|sa|s a)\b").unwrap());

pub struct Excerpt<'a> {
    pub page: usize,
    pub text: &'a str,
}

struct Window<'a> {
    excerpt: Excerpt<'a>,
    range: Range<usize>,
    score: [u8; 4],
    address_key: Option<String>,
}

impl Window<'_> {
    fn overlaps(&self, other: &Self) -> bool {
        self.excerpt.text == other.excerpt.text
            || (self.excerpt.page == other.excerpt.page
                && self.range.start < other.range.end
                && other.range.start < self.range.end)
    }
}

pub fn missing_essentials(
    excerpts: &[Excerpt<'_>],
    host: &str,
    segment: &str,
) -> Option<&'static str> {
    let email = excerpts.iter().any(|excerpt| {
        MAILBOX
            .find_iter(excerpt.text)
            .any(|mail| corporate_email(mail.as_str(), host))
    });
    let address = excerpts
        .iter()
        .any(|excerpt| has_street_address(&normalized(excerpt.text)));
    match (email, address) {
        (false, false) => {
            Some("La fuente leída no acredita correo profesional público ni dirección física.")
        }
        (false, true) => Some("La fuente leída no acredita un correo profesional público."),
        (true, false) => Some("La fuente leída no acredita una dirección física con vía y número."),
        (true, true) => (!excerpts
            .iter()
            .any(|excerpt| matches_segment(segment, excerpt.text)))
        .then_some("La fuente leída no acredita una actividad del segmento solicitado."),
    }
}

pub fn select<'a>(query: &Query, pages: &'a [Page]) -> Vec<Excerpt<'a>> {
    let Some(first) = pages.first() else {
        return Vec::new();
    };
    let host = domain(&first.url);
    let brand = normalized(&first.title);
    let area = query.area();
    let areas: Vec<_> = area
        .split(',')
        .map(normalized)
        .filter(|word| word.len() >= 4)
        .collect();
    let name_words: Vec<_> = brand
        .split_whitespace()
        .filter(|word| {
            word.len() >= 4
                && !areas
                    .iter()
                    .any(|area| area.split_whitespace().any(|part| part == *word))
                && ![
                    "empresa",
                    "inicio",
                    "contacto",
                    "servicios",
                    "grupo",
                    "constructora",
                    "construccion",
                    "impermeabilizaciones",
                    "materiales",
                ]
                .contains(word)
        })
        .take(6)
        .collect();
    let host_brand = host.split('.').next().unwrap_or_default();
    let host_words: Vec<_> = name_words
        .iter()
        .copied()
        .filter(|word| host_brand.contains(word))
        .collect();
    let name_words = if host_words.is_empty() {
        name_words
    } else {
        host_words
    };
    let mut windows = Vec::new();

    for (index, page) in pages.iter().enumerate() {
        let starts = std::iter::once(0).chain(page.text.match_indices(' ').map(|(pos, _)| pos + 1));
        for start in starts.step_by(6) {
            let rest = &page.text[start..];
            let end = rest
                .char_indices()
                .nth(WINDOW_CHARS)
                .map_or(rest.len(), |(pos, _)| rest[..pos].rfind(' ').unwrap_or(pos));
            let excerpt = rest[..end].trim_end();
            if excerpt.is_empty() {
                continue;
            }
            let wording = normalized(excerpt);
            let in_area = areas.iter().any(|word| wording.contains(word));
            let locality = wording.contains("contact")
                || wording.contains("oficina")
                || wording.contains("sede")
                || wording.contains("delegacion");
            let company = COMPANY.is_match(&wording);
            let names = name_words
                .iter()
                .filter(|word| wording.split_whitespace().any(|part| part == **word))
                .count() as u8;
            let local = MAILBOX
                .find_iter(excerpt)
                .filter(|mail| corporate_email(mail.as_str(), &host))
                .map(|mail| {
                    10 + 4 * u8::from(
                        mail.as_str()
                            .to_ascii_lowercase()
                            .ends_with(&format!("@{host}")),
                    ) + 2 * u8::from(locality)
                        + names.min(3)
                })
                .max()
                .unwrap_or(0);
            let address = if has_street_address(&wording) {
                10 + 6 * u8::from(POSTCODE.is_match(&wording))
                    + 4 * u8::from(in_area)
                    + 2 * u8::from(locality)
                    + names.min(3)
            } else {
                0
            };
            let activity = if matches_segment(&query.segment, excerpt) {
                let complete = excerpt.split_inclusive(['.', '!', '?']).any(|sentence| {
                    sentence.ends_with(['.', '!', '?'])
                        && sentence.split_whitespace().count() >= 5
                        && matches_segment(&query.segment, sentence)
                });
                let menu = excerpt
                    .split_whitespace()
                    .filter(|word| word.len() >= 4 && word.chars().all(char::is_uppercase))
                    .take(6)
                    .count()
                    >= 6;
                14 + names.min(3) + 3 * u8::from(local > 0 || address > 0) + 6 * u8::from(complete)
                    - 4 * u8::from(menu)
            } else if [
                "servicio",
                "especializ",
                "fabric",
                "proyect",
                "distribu",
                "construc",
                "instal",
                "aplic",
                "reforma",
                "metal",
                "obras",
            ]
            .iter()
            .any(|term| wording.contains(term))
            {
                3 + names.min(3)
            } else {
                0
            };
            let identity = (names * 4)
                + 3 * u8::from(company)
                + 2 * u8::from(names > 0 && (local > 0 || address > 0))
                + u8::from(index == 0 && start == 0);
            windows.push(Window {
                excerpt: Excerpt {
                    page: index,
                    text: excerpt,
                },
                range: start..start + excerpt.len(),
                score: [local, address, activity, identity],
                address_key: (address > 0)
                    .then(|| {
                        let postcode = POSTCODE.find(&wording)?;
                        let parts: Vec<_> = wording[..postcode.start()]
                            .split_whitespace()
                            .rev()
                            .take(4)
                            .collect();
                        Some(format!("{} {}", postcode.as_str(), parts.join(" ")))
                    })
                    .flatten(),
            });
        }
    }

    let mut selected: Vec<&Window<'_>> = Vec::new();
    for field in [EMAIL, LOCATION, ACTIVITY, IDENTITY] {
        if let Some(best) = windows
            .iter()
            .filter(|window| window.score[field] > 0)
            .max_by_key(|window| {
                (
                    window.score[field],
                    window.score.iter().filter(|score| **score >= 7).count(),
                    std::cmp::Reverse((window.excerpt.page, window.range.start)),
                )
            })
        {
            if !selected
                .iter()
                .any(|window| window.score[field] >= best.score[field])
            {
                selected.push(best);
            }
        }
    }
    if selected.len() < MAX_EXCERPTS {
        if let Some(other) = windows
            .iter()
            .filter(|window| {
                window.score[LOCATION] >= 16
                    && !selected.iter().any(|prior| {
                        prior.overlaps(window)
                            || window
                                .address_key
                                .as_ref()
                                .is_some_and(|key| prior.address_key.as_ref() == Some(key))
                    })
            })
            .max_by_key(|window| {
                (
                    window.score[LOCATION],
                    std::cmp::Reverse((window.excerpt.page, window.range.start)),
                )
            })
        {
            selected.push(other);
        }
    }
    selected.sort_by_key(|window| (window.excerpt.page, window.range.start));
    let mut excerpts: Vec<Excerpt<'a>> = Vec::with_capacity(selected.len());
    let mut last_range: Option<Range<usize>> = None;
    for window in selected {
        if let (Some(previous), Some(range)) = (excerpts.last_mut(), last_range.as_mut()) {
            if previous.page == window.excerpt.page && window.range.start < range.end {
                let end = range.end.max(window.range.end);
                let combined = &pages[previous.page].text[range.start..end];
                if combined.chars().count() <= MERGED_CHARS {
                    previous.text = combined;
                    range.end = end;
                    continue;
                }
            }
        }
        last_range = Some(window.range.clone());
        excerpts.push(Excerpt {
            page: window.excerpt.page,
            text: window.excerpt.text,
        });
    }
    excerpts
}

#[cfg(test)]
mod tests {
    use super::*;
    use url::Url;

    #[test]
    fn eligibility_requires_literal_mail_and_a_street_number() {
        let reason = |text: &str| {
            missing_essentials(
                &[Excerpt { page: 0, text }],
                "ejemplo.example",
                "impermeabilizacion",
            )
        };
        assert!(reason("Trabajamos en Valladolid. Teléfono 983 12 34 56.").is_some());
        assert!(reason("Calle Laguna 18. Teléfono 983 12 34 56.")
            .unwrap()
            .contains("correo"));
        assert!(reason("Contacto contacto@ejemplo.example. Valladolid.")
            .unwrap()
            .contains("dirección"));
        let base = "Calle Laguna 18. Contacto contacto@ejemplo.example.";
        assert!(reason(base).unwrap().contains("actividad"));
        assert!(reason(&format!(
            "{base} EMPRESA IMPERMEABILIZACIONES TRABAJOS CONTACTO"
        ))
        .unwrap()
        .contains("actividad"));
        assert!(reason(&format!(
            "{base} Aplicamos impermeabilización en cubiertas."
        ))
        .is_none());
    }

    #[test]
    fn selects_bounded_excerpts_with_late_contact_and_address() {
        let query = Query {
            segment: "impermeabilizacion".into(),
            province: "47".into(),
            municipality: "47186".into(),
            goal: 2,
            mode: "real".into(),
            scenario: "normal".into(),
        };
        let html = format!(
            "<title>Sellados Linde</title><body><h1>Sellados Linde</h1><p>Aplicamos impermeabilización de cubiertas y terrazas.</p>{}<footer>Sellados Linde SL · Oficina: Calle Laguna 18, 47001 Valladolid · <a href='mailto:info@selladoslinde.example'>Contacto</a></footer></body>",
            "<p>Condiciones generales de navegación, privacidad y preferencias.</p>".repeat(90),
        );
        let page = super::super::pages::extract(
            Url::parse("https://selladoslinde.example/").unwrap(),
            &html,
        )
        .unwrap();
        let pages = [page];
        let snippets = select(&query, &pages);
        assert!(snippets.len() <= MAX_EXCERPTS);
        assert!(
            snippets
                .iter()
                .map(|chunk| chunk.text.chars().count())
                .sum::<usize>()
                <= WINDOW_CHARS * MAX_EXCERPTS
        );
        assert!(snippets
            .iter()
            .all(|chunk| chunk.text.chars().count() <= MERGED_CHARS
                && pages[chunk.page].text.contains(chunk.text)));
        assert!(snippets
            .iter()
            .any(|chunk| chunk.text.contains("info@selladoslinde.example")));
        assert!(snippets
            .iter()
            .any(|chunk| chunk.text.contains("Calle Laguna 18, 47001 Valladolid")));
        assert!(snippets
            .iter()
            .any(|chunk| chunk.text.contains("Aplicamos impermeabilización")));
    }
}
