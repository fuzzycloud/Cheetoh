---
governs:
  paths: []
  shapes: [product]
  verify: ask
---
# Product

User-approved purpose: an experimental mini CMS/blog that showcases Rust and Loco, paying respect to Rails. Long-term continuous maintenance is not promised. Prioritize a usable complete blog and comments flow, small memory footprint, and measured request performance.

The scope is GitHub milestone 1, issues #35–#41: a single publication, existing user authentication, article and comment CRUD, public/private/archived visibility, author ownership, guest comments, usable server-rendered pages, tests, and repeatable performance measurements.

A reader can browse public posts and comment. An author can sign in, write a draft, publish, edit, archive, moderate comments, and delete a post with its comments. All nonpublic data stays inaccessible on public routes. A clean checkout can build, migrate, seed, run, and test with documented commands.

Out of scope: plugin marketplaces, multiple publications, newsletter billing, uploads, rich text, threads, reactions, and live deployment. These are deferred, not prerequisites for this milestone.

This document records conversation and milestone requirements; its intent is not verifiable from source alone.
