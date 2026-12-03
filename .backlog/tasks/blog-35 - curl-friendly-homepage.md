---
id: BLOG-35
title: curl-friendly homepage
status: Done
assignee:
  - '@amp'
created_date: '2026-12-03T03:16:00Z'
updated_date: '2026-12-03T03:27:43Z'
labels:
  - backend
dependencies: []
priority: medium
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
curl joeymckenzie.tech in a terminal should get a readable text version of the site (intro, recent posts, links) instead of the HTML shell, building on the per-post /blog/<slug>/index.md and /llms.txt routes. Browsers, Inertia visits, and link-preview crawlers must keep getting the normal page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 GET / from curl, Wget, or HTTPie returns text/plain with the intro, recent posts with their URLs and markdown sources, and site links
- [x] #2 Browsers and Inertia visits to / still get the Inertia page
- [x] #3 The response varies on User-Agent so caches never serve one to the other
- [x] #4 Feature tests cover the terminal and browser responses
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. In home::show, branch on the User-Agent (curl/, Wget/, HTTPie/, xh/) and render a text page from the same recent posts; add Vary: User-Agent to both.
2. Feature tests for both responses.
3. Note: Cloudflare 301s plain http:// before the app, so bare 'curl joeymckenzie.tech' needs -L or https:// unless the edge redirect changes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Cloudflare answers plain http:// with its own 301 before the app, so bare 'curl joeymckenzie.tech' prints Cloudflare's redirect HTML; 'curl https://joeymckenzie.tech' and 'curl -L joeymckenzie.tech' get the text page. Making the bare form work needs the edge HTTP-to-HTTPS redirect to let curl through, which isn't an app change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
home::show returns ANSI-colored text/plain to curl/, Wget/, HTTPie/, and xh/ user agents (prefix match, so a browser UA that merely contains 'curl/' still gets HTML): the intro, the 3 recent posts with date, reading time, URL, and a 'curl …/index.md' hint, site links, and the now-playing track (the 30s cache moved into spotify::cached_now_playing so /now-playing and the homepage share it). Both responses send Vary: User-Agent, X-Inertia, set on the Inertia Page itself because Inertia's renderer overwrites Vary on the response. Feature test covers both. Follow-up: bare http:// curl hits Cloudflare's 301 first (see notes).
<!-- SECTION:FINAL_SUMMARY:END -->
