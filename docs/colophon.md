# The story behind Cheetoh

A small blog, and an excuse to learn by building the whole thing.

Cheetoh began as an experiment in making a fast, compact CMS. Returning to it meant choosing a finish line: a working blog with articles, comments, drafts, publishing, and moderation. The classic Rails blog tutorial offered a useful shape for that work. Rust offered a different way to explore it.

## The people behind it

Cheetoh is a project by [Kunjan Dalal](https://kunjan.in/) and [Fuzzy Cloud](https://fuzzycloud.in/), Kunjan's independent software studio. It is a place to try a framework, make practical choices, and leave enough evidence for someone else to run and understand the result. Continuous maintenance is not promised.

That same practice takes other forms. [Chabarkhi](https://fuzzycloud.github.io/chabarkhi/colophon/) revisits an earlier notes app; Cheetoh revisits the familiar act of publishing a post. Both start with a small idea and follow it through to something usable.

## A nod to Rails

Loco keeps the conventions that make a small application approachable: models, migrations, controllers, views, and tasks in recognizable places. Keeping it was intentional. This project pays respect to Rails while exploring what those conventions feel like in Rust.

The application uses Loco and Axum, SeaORM with SQLite or Postgres, and Tera templates styled with Tailwind CSS and daisyUI. Readers and authors can use the core application without JavaScript. The older React starter remains in the repository as an optional starting point.

## Performance with receipts

Small memory use and quick responses are goals worth measuring. The [performance notes](performance.md) include the machine, dataset, commands, and limitations of the recorded run. They do not establish that Cheetoh is faster than Ghost. That would need a fair comparison with the same workload.

## About these pages

The name is a hint: Cheetoh is built with speed in mind. The documentation's running cheetah was created with OpenAI image generation for this project. Its cobalt trails carry that idea into the homepage; the reading pages use the same blue more quietly for navigation and links. The illustration is served from this repository.

This documentation is built from the repository's Markdown with Marked and published by GitHub Actions to GitHub Pages. It serves static HTML and CSS, uses system fonts, and includes no analytics, browser JavaScript, or third-party asset requests. The source documents stay readable on GitHub too.

Read the [architecture](architecture.md), follow the [decisions](decisions.md), or [report an issue](https://github.com/fuzzycloud/Cheetoh/issues). The reasoning belongs beside the code.
