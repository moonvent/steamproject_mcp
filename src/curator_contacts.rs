//! Contact addresses that curators publish on their public pages.
//!
//! Reads the store About page (description and links) and the linked Steam
//! Community group summary without Chrome or the partner session. Addresses are
//! extracted only where the curator wrote them; nothing is guessed or contacted.

use crate::curator_reviews::{between, text_of, unescape};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const MAX_CURATORS: usize = 50;
const IMAGE_SUFFIXES: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "svg"];
pub const SOURCE: &str =
    "Public Steam curator About page and linked Steam Community group summary, read automatically";

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Link {
    pub text: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct About {
    pub name: String,
    pub description: String,
    pub links: Vec<Link>,
    pub group_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Contact {
    pub curator_id: String,
    pub name: Option<String>,
    pub about_url: String,
    pub group_url: Option<String>,
    /// Address -> where it was found (description, links, group).
    pub emails: BTreeMap<String, Vec<&'static str>>,
    pub links: Vec<Link>,
    pub errors: Vec<String>,
}

fn local_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "._%+-".contains(c)
}
fn domain_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || ".-".contains(c)
}

/// Plain `local@domain.tld` addresses in already decoded text.
pub fn emails_in(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    for (at, _) in chars.iter().enumerate().filter(|(_, c)| **c == '@') {
        let mut start = at;
        while start > 0 && local_char(chars[start - 1]) {
            start -= 1;
        }
        let mut end = at + 1;
        while end < chars.len() && domain_char(chars[end]) {
            end += 1;
        }
        let local: String = chars[start..at].iter().collect();
        let local = local.trim_start_matches(['.', '%', '+', '-']);
        let domain: String = chars[at + 1..end].iter().collect();
        let domain = domain.trim_end_matches(['.', '-']).to_ascii_lowercase();
        let Some((host, tld)) = domain.rsplit_once('.') else {
            continue;
        };
        if local.is_empty()
            || host.is_empty()
            || host.starts_with(['.', '-'])
            || domain.contains("..")
            || tld.len() < 2
            || !tld.chars().all(|c| c.is_ascii_alphabetic())
            || IMAGE_SUFFIXES.contains(&tld)
        {
            continue;
        }
        let email = format!("{local}@{domain}");
        if !found.contains(&email) {
            found.push(email);
        }
    }
    found
}

/// Steam wraps external links in its link filter; return the target.
pub fn unwrap_link(href: &str) -> String {
    let href = unescape(href);
    if let Ok(url) = reqwest::Url::parse(&href)
        && url.host_str() == Some("steamcommunity.com")
        && url.path().starts_with("/linkfilter")
        && let Some((_, target)) = url.query_pairs().find(|(k, _)| k == "u" || k == "url")
    {
        return target.into_owned();
    }
    href
}

fn anchors(html: &str, marker: &str) -> Vec<Link> {
    html.split(marker)
        .skip(1)
        .filter_map(|part| {
            let href = part.split('"').next()?;
            let body = between(part, ">", "</a>")?;
            Some(Link {
                text: text_of(body),
                url: unwrap_link(href),
            })
        })
        .collect()
}

pub fn parse_about(html: &str, curator_id: &str) -> Result<About> {
    ensure!(
        html.contains("class=\"about_container\""),
        "template mismatch: curator About container"
    );
    ensure!(
        html.contains(&format!("store.steampowered.com/curator/{curator_id}-"))
            || html.contains(&format!("store.steampowered.com/curator/{curator_id}/")),
        "template mismatch: About page belongs to another curator"
    );
    let name = between(html, "class=\"pageheader curator_name\">", "</h2>")
        .map(text_of)
        .filter(|n| !n.is_empty())
        .context("template mismatch: curator name")?;
    let about = between(
        html,
        "class=\"about_container\">",
        "<div  data-featuretarget=\"footer\"",
    )
    .unwrap_or(html);
    let description = between(about, "<p class=\"tagline\">", "</p>")
        .map(text_of)
        .unwrap_or_default();
    let links = match between(about, "class=\"socialmedia_accounts\">", "</div>") {
        Some(block) => anchors(block, "class=\"curator_url ttip\" href=\""),
        None => vec![],
    };
    let group_url = about
        .split("\"><span>Visit group page")
        .next()
        .filter(|_| about.contains("Visit group page"))
        .and_then(|s| s.rsplit("href=\"").next())
        .map(unescape);
    if let Some(url) = &group_url {
        ensure!(
            url.starts_with("https://steamcommunity.com/groups/")
                || url.starts_with("https://steamcommunity.com/gid/"),
            "template mismatch: group link {url}"
        );
    }
    Ok(About {
        name,
        description,
        links,
        group_url,
    })
}

/// Group summary text and the links inside it.
pub fn parse_group(html: &str) -> Result<(String, Vec<Link>)> {
    ensure!(
        html.contains("grouppage_header"),
        "template mismatch: community group header"
    );
    let Some(start) = html.find("<div class=\"formatted_group_summary\">") else {
        bail!("template mismatch: group summary");
    };
    let rest = &html[start..];
    let end = rest
        .find("<div class=\"group_content_rule\">")
        .context("template mismatch: group summary end")?;
    let summary = &rest[..end];
    Ok((
        text_of(summary),
        anchors(summary, "class=\"bb_link\" href=\""),
    ))
}

fn client() -> Result<reqwest::Client> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        let allowed = attempt.previous().len() < 3
            && attempt.url().scheme() == "https"
            && matches!(
                attempt.url().host_str(),
                Some("steamcommunity.com" | "store.steampowered.com")
            );
        if allowed {
            attempt.follow()
        } else {
            attempt.stop()
        }
    });
    Ok(reqwest::Client::builder()
        .redirect(policy)
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Mozilla/5.0 (X11; Linux x86_64)")
        .build()?)
}

async fn get(client: &reqwest::Client, url: &str) -> Result<String> {
    let response = client
        .get(url)
        .header("Cookie", "Steam_Language=english")
        .send()
        .await
        .with_context(|| format!("GET {url}"))?;
    ensure!(
        response.status().is_success(),
        "GET {url}: HTTP {}",
        response.status()
    );
    Ok(response.text().await?)
}

fn add(emails: &mut BTreeMap<String, Vec<&'static str>>, text: &str, place: &'static str) {
    for email in emails_in(text) {
        let places = emails.entry(email).or_default();
        if !places.contains(&place) {
            places.push(place);
        }
    }
}

async fn contact(
    client: &reqwest::Client,
    curator_id: &str,
    raw: &mut BTreeMap<String, String>,
) -> Contact {
    let about_url = format!("https://store.steampowered.com/curator/{curator_id}/about/");
    let mut c = Contact {
        curator_id: curator_id.into(),
        name: None,
        about_url: about_url.clone(),
        group_url: None,
        emails: BTreeMap::new(),
        links: vec![],
        errors: vec![],
    };
    let about = match get(client, &about_url).await {
        Ok(html) => {
            let parsed = parse_about(&html, curator_id);
            raw.insert(format!("{curator_id}-about.html"), html);
            parsed
        }
        Err(e) => Err(e),
    };
    let about = match about {
        Ok(a) => a,
        Err(e) => {
            c.errors.push(format!("about: {e:#}"));
            return c;
        }
    };
    add(&mut c.emails, &about.description, "description");
    for link in &about.links {
        add(
            &mut c.emails,
            &format!("{} {}", link.text, link.url),
            "links",
        );
    }
    c.name = Some(about.name);
    c.links = about.links;
    c.group_url = about.group_url.clone();
    if let Some(url) = about.group_url {
        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
        match get(client, &url).await.and_then(|html| {
            let parsed = parse_group(&html);
            raw.insert(format!("{curator_id}-group.html"), html);
            parsed
        }) {
            Ok((summary, links)) => {
                add(&mut c.emails, &summary, "group");
                for link in &links {
                    add(
                        &mut c.emails,
                        &format!("{} {}", link.text, link.url),
                        "group",
                    );
                }
                for link in links {
                    if !c.links.iter().any(|l| l.url == link.url)
                        && !link.url.contains("steampowered.com/curator/")
                    {
                        c.links.push(link);
                    }
                }
            }
            Err(e) => c.errors.push(format!("group: {e:#}")),
        }
    }
    c
}

pub async fn read(app: u32, curator_ids: &[String]) -> Result<Value> {
    ensure!(
        !curator_ids.is_empty() && curator_ids.len() <= MAX_CURATORS,
        "Supply 1..{MAX_CURATORS} curator IDs"
    );
    let mut ids: Vec<&str> = vec![];
    for id in curator_ids {
        ensure!(
            crate::curator_profiles::valid_curator(id),
            "Invalid curator ID {id}"
        );
        if !ids.contains(&id.as_str()) {
            ids.push(id);
        }
    }
    let observed_at = crate::curator_profiles::now()?;
    let client = client()?;
    let mut raw = BTreeMap::new();
    let mut contacts = vec![];
    for (i, id) in ids.iter().enumerate() {
        if i > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(700)).await;
        }
        contacts.push(contact(&client, id, &mut raw).await);
    }
    let dir = crate::curator_profiles::app_dir(app)?
        .join("curator-contacts")
        .join(crate::curator_profiles::stamp()?.to_string());
    crate::paths::private_dir(&dir)?;
    for (name, html) in &raw {
        crate::curator_profiles::atomic(&dir.join(name), html.as_bytes())?;
    }
    let result = json!({
        "source": SOURCE,
        "observed_at": observed_at,
        "curators": contacts,
        "with_email": contacts.iter().filter(|c| !c.emails.is_empty()).count(),
        "without_email": contacts.iter().filter(|c| c.emails.is_empty() && c.errors.is_empty()).map(|c| &c.curator_id).collect::<Vec<_>>(),
        "failed": contacts.iter().filter(|c| !c.errors.is_empty()).map(|c| &c.curator_id).collect::<Vec<_>>(),
        "note": "Only addresses written by the curator on these two pages; external websites and social profiles are not crawled. Nothing was contacted.",
        "private_copy": dir,
        "sent": false,
    });
    crate::curator_profiles::atomic(
        &dir.join("contacts.json"),
        &serde_json::to_vec_pretty(&result)?,
    )?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_are_extracted_without_false_positives() {
        assert_eq!(
            emails_in("Contact: a.b+c@Example.COM. Or http://x_y@mail.example.org/ ok"),
            vec!["a.b+c@example.com", "x_y@mail.example.org"]
        );
        assert!(emails_in("icon@2x.png @handle user@localhost a@b.c1 @@").is_empty());
        assert_eq!(emails_in("dup@x.io dup@x.io"), vec!["dup@x.io"]);
    }

    #[test]
    fn link_filter_targets_are_unwrapped() {
        assert_eq!(
            unwrap_link(
                "https://steamcommunity.com/linkfilter/?u=http%3A%2F%2Freviewer%40example.com"
            ),
            "http://reviewer@example.com"
        );
        assert_eq!(
            unwrap_link("https://example.com/a?b=1&amp;c=2"),
            "https://example.com/a?b=1&c=2"
        );
    }

    fn about_page(id: &str) -> String {
        format!(
            r#"<h2 class="pageheader curator_name"><a href="https://store.steampowered.com/curator/{id}-Example/">Example &amp; Co</a></h2>
<div class="about_container"><div class="desc"><p class="tagline">Write to us:
team@example.com</p></div><div class="infobox"><h2>Links</h2>
<div class="socialmedia_accounts"><span><a class="curator_url ttip" href="https://steamcommunity.com/linkfilter/?u=http%3A%2F%2Fother%40example.net" target="_blank">other@example.net <img class="ext"></a></span>
<span><a class="curator_url ttip" href="https://www.youtube.com/@example" target="_blank">YouTube</a></span></div>
<a class="btnv6_white_transparent btn_medium" href="https://steamcommunity.com/groups/example"><span>Visit group page</span></a></div></div>
<div  data-featuretarget="footer"></div>"#
        )
    }

    #[test]
    fn about_page_fields_and_identity() {
        let a = parse_about(&about_page("101"), "101").unwrap();
        assert_eq!(a.name, "Example & Co");
        assert_eq!(a.description, "Write to us: team@example.com");
        assert_eq!(a.links.len(), 2);
        assert_eq!(a.links[0].url, "http://other@example.net");
        assert_eq!(a.links[1].text, "YouTube");
        assert_eq!(
            a.group_url.as_deref(),
            Some("https://steamcommunity.com/groups/example")
        );
        assert!(parse_about(&about_page("101"), "202").is_err());
        assert!(parse_about("<html></html>", "101").is_err());
    }

    #[test]
    fn group_summary_text_and_links() {
        let html = r#"<div class="grouppage_header"></div><div class="formatted_group_summary"><div class="bb_h1">Hi</div>Mail <a class="bb_link" href="https://steamcommunity.com/linkfilter/?u=mailto%3Ag%40example.org">here</a></div>
</div><div class="group_content_rule"></div>"#;
        let (text, links) = parse_group(html).unwrap();
        assert_eq!(text, "Hi Mail here");
        assert_eq!(links[0].url, "mailto:g@example.org");
        assert_eq!(emails_in(&links[0].url), vec!["g@example.org"]);
        assert!(parse_group("<div class=\"grouppage_header\"></div>").is_err());
    }
}
