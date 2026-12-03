---
id: BLOG-37
title: SEO pass across the site
status: Done
assignee:
  - '@amp'
created_date: '2026-12-03T03:28:56Z'
updated_date: '2026-12-03T03:41:06Z'
labels:
  - backend
dependencies: []
priority: medium
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The site already server-renders titles, descriptions, canonicals, Open Graph/Twitter tags, BlogPosting JSON-LD, a sitemap, robots.txt, and RSS, and Lighthouse SEO scores 100. Look for remaining gaps beyond what Lighthouse checks (structured data completeness, share previews for non-post pages, feed and sitemap details, crawl behavior), fix what is clearly worth it, and write up recommendations for anything bigger.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An audit of the rendered head, structured data, sitemap, robots.txt, and feed of the live site and local build is recorded in the task notes
- [x] #2 Clear, low-risk fixes are implemented with tests
- [x] #3 Larger recommendations are written up for Joey to decide
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Audit the live site's head, JSON-LD, sitemap, robots.txt, RSS, redirects, and markdown sources.
2. Fix the clear, low-risk gaps with tests.
3. Write up larger recommendations for Joey.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Audit of https://joeymckenzie.tech (2026-12-03):
- OK: html lang, titles, descriptions, canonicals, OG/Twitter, BlogPosting, RSS with atom:self, sitemap with post lastmod, robots.txt with sitemap, www and trailing-slash 301s to the apex, error pages noindex.
- Sitemap lists /blog?tag=<slug>, but those pages declared /blog as canonical (conflicting signals). Fixed: tag listings keep ?tag= in their canonical; searches still point at /blog.
- Non-post pages advertised summary_large_image with no image. Fixed: a site card (public/og.png, built with the post cards) is the default og:image; posts replace it with their own.
- /blog/<slug>/index.md duplicated each post with no canonical. Fixed: Link rel=canonical header to the rendered page.
- BlogPosting lacked url and author url; home had no structured data. Fixed: BlogPosting url and author.url; home renders WebSite and Person (sameAs GitHub, X, LinkedIn).
- og:title/twitter:title repeated the site suffix next to og:site_name and the card. Fixed: posts use the bare title for social. twitter:creator added site-wide.
- Not changed (recommendations): home title is only 'joeymckenzie.tech' (no name); 29/33 descriptions are under 70 characters; RSS carries summaries only; no dateModified (no 'updated' frontmatter); bare http:// requests get Cloudflare's 301 before the app; register the sitemap in Google Search Console and Bing Webmaster Tools if not already.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed the sitemap/canonical conflict on tag listings, added a site-wide share card for non-post pages, a canonical Link header on index.md, BlogPosting url and author url, WebSite and Person JSON-LD on the home page, twitter:creator, and suffix-free social titles on posts. Each is covered by Rust feature tests; e2e passes. Recommendations for Joey are in the notes: put his name in the home title, longer meta descriptions, full-content RSS, an optional 'updated' frontmatter for dateModified, the Cloudflare http redirect, and Search Console/Bing registration.
<!-- SECTION:FINAL_SUMMARY:END -->
