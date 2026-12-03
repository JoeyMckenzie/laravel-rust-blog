---
id: BLOG-34
title: Console signature in the browser devtools
status: Done
assignee:
  - '@amp'
created_date: '2026-12-03T03:15:59Z'
updated_date: '2026-12-03T03:27:43Z'
labels:
  - frontend
dependencies: []
priority: medium
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The old Next.js site (JoeyMckenzie/joeymckenzie.tech, branch poc/nextjs-again, components/console-signature.tsx) printed a small signature in the devtools console for whoever opened it: the site title in amber, a muted line naming the stack, and the repo URL. It was the one piece of the old site not ported to this one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opening devtools on any page shows the signature once per page load, not once per Inertia navigation
- [x] #2 The signature names this site's stack and links this repo
- [x] #3 Nothing is logged during SSR
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Log the signature once from app.tsx at client boot, browser only, with the old site's format and colors (primary #f0b46a, muted #7d766c), naming Laravel for Rust + Inertia + React + StyleX and site.repo.
2. Verify in agent-browser's console across an Inertia navigation.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
app.tsx logs the old Next.js site's signature once at client boot: the site title in amber (#f0b46a), then muted (#7d766c) 'laravel for rust + inertia + react + stylex' and this repo's URL. It's guarded by typeof window, so SSR logs nothing. Verified in agent-browser: one log on load, none after an Inertia visit to /blog.
<!-- SECTION:FINAL_SUMMARY:END -->
