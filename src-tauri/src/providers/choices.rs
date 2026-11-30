use super::{
    excerpts::Excerpt,
    pages::{domain, Page},
    verify::{brand_matches, corporate_email, has_words, matches_segment},
};
use crate::domain::Query;
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[a-z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-z0-9.-]+\.[a-z]{2,63}\b").unwrap()
});
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]+").unwrap());

#[derive(Clone, Copy)]
struct Choice<'a> {
    text: &'a str,
    source: usize,
}

pub struct Choices<'a> {
    names: Vec<Choice<'a>>,
    activities: Vec<Choice<'a>>,
    emails: Vec<Choice<'a>>,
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
        for (source, excerpt) in excerpts.iter().enumerate() {
            let words = WORD.find_iter(excerpt.text).collect::<Vec<_>>();
            let mailboxes = EMAIL.find_iter(excerpt.text).collect::<Vec<_>>();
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
        };
        (!result.names.is_empty() && !result.activities.is_empty() && !result.emails.is_empty())
            .then_some(result)
    }

    fn fields(&self) -> [(&'static str, &[Choice<'a>]); 3] {
        [
            ("name", &self.names),
            ("activity", &self.activities),
            ("email", &self.emails),
        ]
    }

    pub fn payload(&self) -> Value {
        let mut options = serde_json::Map::new();
        for (field, choices) in self.fields() {
            options.insert(
                field.into(),
                json!(choices.iter().map(|choice| choice.text).collect::<Vec<_>>()),
            );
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
    }

    pub fn resolve(&self, reply: &mut Value) -> Option<()> {
        let fields = reply.as_object_mut()?;
        for (field, choices) in self.fields() {
            let index = fields.get(field)?.as_i64()?;
            let fact = if index == -1 {
                Value::Null
            } else {
                let choice = choices.get(usize::try_from(index).ok()?)?;
                json!({"value": choice.text, "source": choice.source})
            };
            fields.insert(field.into(), fact);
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
        let options = Choices::from_excerpts(&query, &[page], &excerpts).unwrap();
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
    }
}
