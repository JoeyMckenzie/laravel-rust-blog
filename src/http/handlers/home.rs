use std::fmt::Write;

use laravel::head::schema::{Person, WebSite};
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url;

use crate::models::Post;
use crate::spotify;

const RECENT_POSTS: u64 = 3;

/// Where else Joey is, matching `components/social-links.tsx`.
const PROFILES: [(&str, &str); 3] = [
    ("github", "https://github.com/joeymckenzie"),
    ("x", "https://x.com/_joeyMcKenzie"),
    ("linkedin", "https://linkedin.com/in/joeymckenzie"),
];

/// Terminal HTTP clients, which get the homepage as text instead of an HTML shell they can't run.
const TERMINAL_CLIENTS: [&str; 4] = ["curl/", "Wget/", "HTTPie/", "xh/"];

const AMBER: &str = "\x1b[38;5;215m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

pub async fn show(request: Request) -> laravel::Result<Response> {
    let posts = Post::published().with(Post::tags).limit(RECENT_POSTS).get().await?;
    let from_terminal = request
        .header("user-agent")
        .is_some_and(|agent| TERMINAL_CLIENTS.iter().any(|client| agent.starts_with(client)));

    // One URL, two bodies: a cache must never hand a browser the text, or curl the HTML.
    let vary = ("vary", "User-Agent, X-Inertia");
    Ok(if from_terminal {
        terminal_page(&posts)
            .await?
            .into_response()
            .with_headers([("content-type", "text/plain; charset=utf-8"), vary])
    } else {
        // Tells search engines whose site this is and which profiles are the same person.
        head::merge(
            Head::new()
                .schema(WebSite::new().name(&laravel::config().app.name).url(url::to("/")))
                .schema(
                    Person::new()
                        .name("Joey McKenzie")
                        .url(url::to("/"))
                        .same_as(PROFILES.map(|(_, profile)| profile)),
                ),
        );
        inertia::render("home", props! { posts })
            .with_headers([vary])
            .into_response()
    })
}

/// The homepage as `curl` prints it: the intro, recent posts with their markdown sources, and where else to look.
async fn terminal_page(posts: &[Post]) -> laravel::Result<String> {
    let mut page = format!(
        "\n  {BOLD}Hi{AMBER},{RESET}{BOLD} I'm Joey{AMBER}.{RESET}\n\n\
         \x20 Software guy. Professional sidequester. Cheap beer enjoyer. I build stuff\n\
         \x20 with Laravel, PHP, and whatever has my attention this month. Mostly code,\n\
         \x20 occasionally opinions, perpetually down a rabbit-hole.\n\n\
         \x20 {DIM}recent writing{RESET}\n\n"
    );

    for post in posts {
        let link = url::to(&format!("/blog/{}", post.slug));
        let date = post
            .published_at
            .map_or_else(String::new, |published_at| published_at.format("%b %-d, %Y"));
        writeln!(page, "  {AMBER}▸{RESET} {BOLD}{}{RESET}", post.title)?;
        writeln!(page, "    {DIM}{date} · {} min{RESET}", post.reading_minutes)?;
        writeln!(page, "    {}", post.description)?;
        writeln!(page, "    {link}")?;
        writeln!(page, "    {DIM}$ curl {link}/index.md{RESET}\n")?;
    }

    writeln!(page, "  {DIM}elsewhere{RESET}\n")?;
    for (label, link) in [
        ("blog", url::to("/blog")),
        ("rss", url::to("/rss.xml")),
        ("llms.txt", url::to("/llms.txt")),
    ]
    .into_iter()
    .chain(PROFILES.map(|(label, profile)| (label, profile.to_owned())))
    {
        writeln!(page, "  {label:<10}{link}")?;
    }

    match spotify::cached_now_playing().await? {
        Some(track) => writeln!(page, "\n  {AMBER}▶{RESET} {} — {}", track.title, track.artist)?,
        None => writeln!(page, "\n  {AMBER}♪{RESET} not listening")?,
    }
    page.push('\n');

    Ok(page)
}
