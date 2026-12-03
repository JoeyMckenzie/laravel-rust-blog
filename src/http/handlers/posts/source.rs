use laravel::prelude::*;
use laravel::url;

use crate::models::Post;

/// A published post's markdown file, frontmatter and all, for readers who'd rather `curl` it.
pub async fn show(Params(slug): Params<String>) -> laravel::Result<Response> {
    let post = Post::published()
        .filter(Post::slug.eq(&slug))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    // The rendered page is the canonical copy, so search engines don't index this one alongside it.
    let canonical = format!("<{}>; rel=\"canonical\"", url::to(&format!("/blog/{slug}")));
    Ok(post.markdown.into_response().with_headers([
        ("content-type", "text/markdown; charset=utf-8".to_owned()),
        ("link", canonical),
    ]))
}
