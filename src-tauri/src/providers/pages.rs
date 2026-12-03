use crate::domain::normalized;
use chrono::{DateTime, Utc};
use reqwest::{header, redirect::Policy, Client};
use scraper::{Html, Selector};
use std::{
    net::IpAddr,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};
use url::{Host, Url};

const MAX_BYTES: usize = 650_000;
const MAX_CHARS: usize = 24_000;

pub struct Page {
    pub url: Url,
    pub text: String,
    pub title: String,
    pub consulted: DateTime<Utc>,
    pub related: Vec<Url>,
}

pub fn domain(url: &Url) -> String {
    url.host_str()
        .unwrap_or_default()
        .trim_start_matches("www.")
        .to_ascii_lowercase()
}

pub fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !(matches!(a, 0 | 10 | 127 | 224..=255)
                || a == 169 && b == 254
                || a == 172 && (16..=31).contains(&b)
                || a == 192 && (b == 168 || b == 0 || b == 88 && c == 99)
                || a == 198 && (b == 18 || b == 19 || b == 51 && c == 100)
                || a == 100 && (64..=127).contains(&b)
                || a == 203 && b == 0 && c == 113)
        }
        IpAddr::V6(ip) => {
            let [first, second, ..] = ip.segments();
            (first & 0xe000) == 0x2000
                && first != 0x2002
                && !(first == 0x2001 && (second < 0x0200 || second == 0x0db8))
                && first != 0x3fff
        }
    }
}

pub fn supported(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && matches!(url.host(), Some(Host::Domain(host)) if host.contains('.'))
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
}

pub fn directory_listing(url: &Url) -> bool {
    let first_segment = url.path_segments().and_then(|mut segments| segments.next());
    match domain(url).as_str() {
        "topvalladolid.com" | "paginasamarillas.es" | "proveedores.com" => true,
        "habitissimo.es" | "humedades.com" | "infoconstruccion.es" => {
            first_segment == Some("empresas")
        }
        _ => false,
    }
}

pub fn clean_url(mut url: Url) -> Url {
    url.set_fragment(None);
    url
}

pub async fn read(
    mut url: Url,
    requests: &AtomicU32,
    max_requests: u32,
    segment: &str,
) -> Result<Page, &'static str> {
    for _ in 0..=3 {
        if !supported(&url) {
            return Err("URL pública HTTP(S) no admitida");
        }
        let host = url.host_str().ok_or("Dirección sin dominio")?;
        let port = url.port_or_known_default().ok_or("Puerto desconocido")?;
        let addresses: Vec<_> = tokio::time::timeout(
            Duration::from_secs(3),
            tokio::net::lookup_host((host, port)),
        )
        .await
        .map_err(|_| "Tiempo de resolución agotado")?
        .map_err(|_| "Dominio sin respuesta")?
        .collect();
        if addresses.is_empty() || !addresses.iter().all(|item| public_ip(item.ip())) {
            return Err("Dirección de red no pública");
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(7))
            .resolve_to_addrs(host, &addresses)
            .user_agent("BizRadar/0.4 (lectura de fuentes públicas)")
            .build()
            .map_err(|_| "No se pudo preparar la lectura web")?;
        requests
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                (used < max_requests).then(|| used + 1)
            })
            .map_err(|_| "Límite de lecturas web alcanzado")?;
        let mut response = client
            .get(url.clone())
            .send()
            .await
            .map_err(|_| "No respondió la página")?;
        if response.status().is_redirection() {
            let target = response
                .headers()
                .get(header::LOCATION)
                .and_then(|item| item.to_str().ok())
                .ok_or("Redirección sin destino")?;
            let next = url.join(target).map_err(|_| "Redirección inválida")?;
            if url.scheme() == "https" && next.scheme() != "https" {
                return Err("Redirección insegura");
            }
            url = clean_url(next);
            continue;
        }
        if !response.status().is_success() {
            return Err("La página original devolvió un error");
        }
        let kind = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|item| item.to_str().ok())
            .unwrap_or("");
        if !kind.starts_with("text/html") && !kind.starts_with("application/xhtml+xml") {
            return Err("Fuente original sin HTML legible");
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| "Lectura incompleta")? {
            let left = MAX_BYTES - bytes.len();
            bytes.extend_from_slice(&chunk[..chunk.len().min(left)]);
            if bytes.len() == MAX_BYTES {
                break;
            }
        }
        return extract_for_segment(url, &String::from_utf8_lossy(&bytes), segment);
    }
    Err("Demasiadas redirecciones")
}

fn append(text: &mut String, part: &str, remaining: &mut usize) {
    if part.is_empty() || *remaining == 0 {
        return;
    }
    if !text.is_empty() {
        text.push(' ');
        *remaining -= 1;
    }
    for ch in part.chars().take(*remaining) {
        text.push(ch);
        *remaining -= 1;
    }
}

#[cfg(test)]
pub(super) fn extract(url: Url, html: &str) -> Result<Page, &'static str> {
    extract_for_segment(url, html, "")
}

fn extract_for_segment(url: Url, html: &str, segment: &str) -> Result<Page, &'static str> {
    let document = Html::parse_document(html);
    let select = |pattern: &str| Selector::parse(pattern).expect("Selector fijo válido");
    let body_selector = select("body");
    let body = document
        .select(&body_selector)
        .next()
        .ok_or("Página sin cuerpo")?;
    let title = document
        .select(&select("title"))
        .next()
        .map(|item| item.text().collect::<String>())
        .unwrap_or_default();
    let mut text = String::new();
    let mut remaining = MAX_CHARS;
    for node in body.descendants() {
        if remaining == 0 {
            break;
        }
        if std::iter::once(node).chain(node.ancestors()).any(|parent| {
            parent.value().as_element().is_some_and(|element| {
                matches!(
                    element.name(),
                    "script" | "style" | "noscript" | "template" | "svg" | "iframe"
                ) || element.attr("hidden").is_some()
                    || element.attr("aria-hidden") == Some("true")
                    || element.attr("style").is_some_and(|value| {
                        let style: String = value
                            .to_ascii_lowercase()
                            .chars()
                            .filter(|char| !char.is_ascii_whitespace())
                            .collect();
                        style.contains("display:none") || style.contains("visibility:hidden")
                    })
            })
        }) {
            continue;
        }
        if let Some(value) = node.value().as_text() {
            let part = value.split_whitespace().collect::<Vec<_>>().join(" ");
            if !part.is_empty() {
                append(&mut text, &part, &mut remaining);
            }
        } else if let Some(email) = node
            .value()
            .as_element()
            .and_then(|el| (el.name() == "a").then(|| el.attr("href")).flatten())
            .and_then(|value| value.strip_prefix("mailto:"))
        {
            let email = email.split('?').next().unwrap_or_default();
            append(&mut text, email, &mut remaining);
        }
    }
    if text.is_empty() {
        return Err("Página sin texto público legible");
    }
    let mut related = document
        .select(&select("a[href]"))
        .filter_map(|item| {
            let target = clean_url(url.join(item.value().attr("href")?.trim()).ok()?);
            if !supported(&target) || domain(&target) != domain(&url) || target == url {
                return None;
            }
            let label = normalized(&item.text().collect::<Vec<_>>().join(" "));
            Some((target, label))
        })
        .filter_map(|(target, label)| {
            let path = target.path().to_ascii_lowercase();
            let priority = if ["contact", "delegacion", "ubicacion", "tienda"]
                .iter()
                .any(|word| path.contains(word))
            {
                0
            } else if !segment.is_empty() && path.contains(segment) {
                1
            } else if path == "/" && target.query().is_none() {
                2
            } else if ["servicio", "actividad", "especialidad"]
                .iter()
                .any(|word| path.contains(word))
            {
                3
            } else if ["aviso-legal", "legal", "empresa", "nosotros", "quienes"]
                .iter()
                .any(|word| path.contains(word))
            {
                4
            } else if [
                "empresa",
                "la empresa",
                "nuestra empresa",
                "quienes somos",
                "sobre nosotros",
            ]
            .contains(&label.as_str())
            {
                5
            } else {
                return None;
            };
            Some((priority, target))
        })
        .collect::<Vec<_>>();
    related.sort_by_key(|(priority, _)| *priority);
    let mut urls = Vec::new();
    for (_, candidate) in related {
        if !urls.contains(&candidate) {
            urls.push(candidate);
        }
        if urls.len() == 3 {
            break;
        }
    }
    Ok(Page {
        url,
        text,
        title,
        consulted: Utc::now(),
        related: urls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_an_explicit_company_link_even_when_the_path_names_the_activity() {
        let home = Url::parse("https://ejemplo.test/").unwrap();
        let html = concat!(
            "<p>Una empresa publica estas páginas.</p>",
            "<a href='/impermeabilizaciones-local'>EMPRESA</a>",
            "<a href='/contacto'>Contacto</a><a href='/aviso-legal'>Aviso legal</a>",
            "<a href='https://externo.test/publicidad'>Empresa</a>"
        );
        let page = extract(home, html).unwrap();
        let paths: Vec<_> = page.related.iter().map(Url::path).collect();
        assert_eq!(
            paths,
            ["/contacto", "/aviso-legal", "/impermeabilizaciones-local"]
        );
    }

    #[test]
    fn reads_only_bounded_public_html_and_ignores_invisible_contacts() {
        let url = Url::parse("https://empresa.example/").unwrap();
        let page = extract(
            url,
            concat!(
                "<title>Empresa de ejemplo</title><body>",
                "<script>OcultoScript</script><div style='display: none'>OcultoEstilo</div>",
                "<a hidden href='mailto:oculto@empresa.example'>OcultoEnlace</a>",
                "<a href='mailto:contacto@empresa.example'>Contacto</a>",
                "<a href='/servicios'>Servicios</a><a href='http://127.0.0.1/contacto'>Externo</a>",
                "</body>",
            ),
        )
        .unwrap();
        assert!(page.text.contains("contacto@empresa.example"));
        assert!(!page.text.contains("oculto@empresa.example"));
        assert!(!page.text.contains("Oculto"));
        assert_eq!(
            page.related,
            [Url::parse("https://empresa.example/servicios").unwrap()]
        );
        assert!(!public_ip("127.0.0.1".parse().unwrap()));
        assert!(!public_ip("::1".parse().unwrap()));
        assert!(!public_ip("192.168.1.2".parse().unwrap()));
        assert!(public_ip("8.8.8.8".parse().unwrap()));
    }
}
