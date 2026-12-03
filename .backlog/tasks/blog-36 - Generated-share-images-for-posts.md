---
id: BLOG-36
title: Generated share images for posts
status: Done
assignee:
  - '@amp'
created_date: '2026-12-03T03:28:56Z'
updated_date: '2026-12-03T03:34:57Z'
labels:
  - frontend
  - backend
dependencies: []
priority: medium
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Link previews on X and LinkedIn show a post's hero image, or nothing when it has none, even though every page asks for a large summary card. Each post should get its own 1200x630 Open Graph/Twitter image showing its title in the site's amber-on-dark theme, so shared links look like the site.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The content build renders a 1200x630 PNG card per post with its title, date, reading time, and site name in Geist on the site's dark and amber palette
- [x] #2 A card's URL changes when its content changes, so the importer uploads it and social caches refetch it
- [x] #3 A post's og:image and twitter:image point at its card, with width, height, and alt
- [x] #4 Long titles wrap inside the card without overflowing
- [x] #5 Tests cover the card render and the post's share-image tags
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. scripts/build-content.ts renders each card with satori (Geist and Geist Mono woff from @fontsource/geist and @fontsource/geist-mono) and rasterizes it with sharp to content/images/og/<slug>-<hash>.png (git-ignored, regenerated every build), named for a hash of the PNG bytes; writes share_image to the manifest.
2. Migration adds posts.share_image; posts:import maps it to the public disk URL like hero_image.
3. impl From<&Post> for Head uses the card for og:image (and twitter:image by fallback) with 1200x630, image/png, and the title as alt; the hero stays the BlogPosting image, falling back to the card.
4. Vitest for the card render (size, amber rule in frame for the longest title, hash changes with the title), Rust tests for import and head tags.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every post now gets a 1200x630 share card built with the content: 'joeymckenzie.tech' in mono with an amber dot, the title in Geist 600 (64px past 48 characters, else 76px), a lowercase mono byline (date / reading time / first tag) with amber slashes, an amber glow top right, and an amber bottom rule. Cards are named for a hash of their bytes, so a changed title or template gets a new URL that posts:import uploads and X/LinkedIn refetch; hashes are stable across builds. og:image/twitter:image point at the card with size, type, and alt; JSON-LD keeps the hero. Rendering all 33 concurrently adds ~0.8s to content:build. Verified locally: head tags, the card URL serving image/png, and visual checks of short, mid, and longest titles. The first deploy uploads 33 cards to R2.
<!-- SECTION:FINAL_SUMMARY:END -->
