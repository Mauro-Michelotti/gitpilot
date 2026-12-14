//! Issue texts (GitLab Markdown, GitHub HTML) and repository files (the changelog) turned
//! into HTML that is safe to show in the webview.

use std::borrow::Cow;

use ammonia::{Builder, UrlRelative, UrlRelativeEvaluate};
use pulldown_cmark::{html, Options, Parser};

/// Render GitLab/GitHub-flavoured Markdown, then [`sanitize`] it.
pub fn render(markdown: &str, project_url: &str) -> String {
    clean(&to_html(markdown), project_url, false)
}

/// Render a Markdown file at the root of the repository (`CHANGELOG.md`). Its relative links
/// are written for the file page on GitHub (`…/blob/main/CHANGELOG.md`), so `../../commit/…`,
/// `../../compare/…` and `../../issues/…` point to the repository root.
pub fn render_repo_file(markdown: &str, repo_url: &str) -> String {
    clean(&to_html(markdown), repo_url, true)
}

fn to_html(markdown: &str) -> String {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_GFM;
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(markdown, opts));
    out
}

/// Keep formatting, tables, images and http(s)/mailto links only: scripts, styles, event
/// handlers, forms and `javascript:` URLs go away. Relative URLs resolve against the project
/// web page (GitLab writes attachments as `/uploads/...`, relative to the project).
pub fn sanitize(html: &str, project_url: &str) -> String {
    clean(html, project_url, false)
}

fn clean(html: &str, project_url: &str, repo_file: bool) -> String {
    let base = project_url.trim_end_matches('/').to_string();
    Builder::default()
        // Task lists: read-only checkboxes.
        .add_tags(["input"])
        .add_tag_attributes("input", ["type", "checked"])
        .set_tag_attribute_value("input", "disabled", "")
        .attribute_filter(|element, attribute, value| match (element, attribute) {
            ("input", "type") => Some(Cow::Borrowed("checkbox")),
            _ => Some(Cow::Borrowed(value)),
        })
        .add_tag_attributes("td", ["align"])
        .add_tag_attributes("th", ["align"])
        .url_relative(UrlRelative::Custom(Box::new(ProjectUrls { base, repo_file })))
        .clean(html)
        .to_string()
}

struct ProjectUrls {
    base: String,
    /// Links of a file at the repository root, written relative to its page on GitHub.
    repo_file: bool,
}

impl UrlRelativeEvaluate<'_> for ProjectUrls {
    fn evaluate<'u>(&self, url: &'u str) -> Option<Cow<'u, str>> {
        if self.repo_file && !self.base.is_empty() {
            if let Some(rest) = url.strip_prefix("../../") {
                return Some(Cow::Owned(format!("{}/{rest}", self.base)));
            }
        }
        resolve(url, &self.base)
    }
}

fn resolve<'u>(url: &'u str, base: &str) -> Option<Cow<'u, str>> {
    if url.starts_with('#') {
        return Some(Cow::Borrowed(url));
    }
    if let Some(rest) = url.strip_prefix("//") {
        return Some(Cow::Owned(format!("https://{rest}")));
    }
    if base.is_empty() {
        return None;
    }
    Some(Cow::Owned(if url.starts_with("/uploads/") {
        format!("{base}{url}")
    } else if url.starts_with('/') {
        format!("{}{url}", origin(base))
    } else {
        format!("{base}/{url}")
    }))
}

/// `https://host[:port]` of a URL.
fn origin(url: &str) -> &str {
    let start = url.find("://").map(|i| i + 3).unwrap_or(0);
    match url[start..].find('/') {
        Some(i) => &url[..start + i],
        None => url,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GL: &str = "https://gitlab.example.com/team/app";

    #[test]
    fn renders_gfm() {
        let html = render("## Titolo\n\n- [x] fatto\n- [ ] da fare\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n`code` ~~no~~", GL);
        assert!(html.contains("<h2>Titolo</h2>"), "{html}");
        assert!(html.contains(r#"<input type="checkbox" checked="" disabled="">"#), "{html}");
        assert!(html.contains(r#"<input type="checkbox" disabled="">"#), "{html}");
        assert!(html.contains("<table>") && html.contains("<td>2</td>"), "{html}");
        assert!(html.contains("<code>code</code>") && html.contains("<del>no</del>"), "{html}");
    }

    #[test]
    fn strips_scripts_handlers_and_js_urls() {
        let html = render(
            "<script>alert(1)</script>\n\n<img src=\"x.png\" onerror=\"alert(2)\">\n\n[link](javascript:alert(3))\n\n<input type=\"text\" value=\"x\"><style>p{}</style>",
            GL,
        );
        assert!(!html.contains("script") && !html.contains("alert"), "{html}");
        assert!(!html.contains("onerror") && !html.contains("<style"), "{html}");
        assert!(!html.contains("type=\"text\"") && !html.contains("value="), "{html}");
        assert!(html.contains("<a rel=\"noopener noreferrer\">link</a>"), "{html}");
    }

    #[test]
    fn resolves_relative_urls_against_the_project() {
        let html = render("![shot](/uploads/abc/shot.png) [issue](/team/app/-/issues/3) [doc](docs/a.md) [web](//cdn.example.com/x)", GL);
        assert!(html.contains(r#"src="https://gitlab.example.com/team/app/uploads/abc/shot.png""#), "{html}");
        assert!(html.contains(r#"href="https://gitlab.example.com/team/app/-/issues/3""#), "{html}");
        assert!(html.contains(r#"href="https://gitlab.example.com/team/app/docs/a.md""#), "{html}");
        assert!(html.contains(r#"href="https://cdn.example.com/x""#), "{html}");
    }

    #[test]
    fn resolves_changelog_links_against_the_repository_root() {
        const GH: &str = "https://github.com/o/r";
        let md = "## [0.4.0] - 2026-11-17\n\nConfronto: [v0.3.0...v0.4.0](../../compare/v0.3.0...v0.4.0), [#8](../../issues/8).\n\n<details>\n<summary>Elenco dei commit</summary>\n\n| Commit | Messaggio |\n|--------|-----------|\n| [`9ad03a47`](../../commit/9ad03a4705814fd2f57d2c0540ae9cba78515ff9) | feat |\n\n</details>\n";
        let html = render_repo_file(md, GH);
        assert!(html.contains(r#"href="https://github.com/o/r/compare/v0.3.0...v0.4.0""#), "{html}");
        assert!(html.contains(r#"href="https://github.com/o/r/issues/8""#), "{html}");
        assert!(html.contains(r#"href="https://github.com/o/r/commit/9ad03a4705814fd2f57d2c0540ae9cba78515ff9""#), "{html}");
        assert!(html.contains("<details>") && html.contains("<summary>Elenco dei commit</summary>"), "{html}");
        assert!(html.contains("<table>") && html.contains("<code>9ad03a47</code>"), "{html}");
        // Only for repository files: in an issue text the prefix is not special.
        assert!(!render("[x](../../issues/8)", GH).contains(r#"href="https://github.com/o/r/issues/8""#));
    }

    #[test]
    fn the_bundled_changelog_renders() {
        let html = render_repo_file(include_str!("../../../CHANGELOG.md"), "https://github.com/o/r");
        assert!(html.contains("<h1>Changelog</h1>"), "{html}");
        assert!(!html.contains("../../"), "relative link left: {html}");
    }

    #[test]
    fn keeps_provider_html_formatting() {
        let html = sanitize(
            r#"<p dir="auto">Vedi <a href="https://github.com/o/r/issues/2" class="issue-link">#2</a></p><details><summary>Log</summary><pre><code>ok</code></pre></details>"#,
            "https://github.com/o/r",
        );
        assert!(html.contains(r#"<a href="https://github.com/o/r/issues/2" rel="noopener noreferrer">#2</a>"#), "{html}");
        assert!(html.contains("<details><summary>Log</summary><pre><code>ok</code></pre></details>"), "{html}");
    }
}
