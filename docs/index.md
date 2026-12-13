<section class="hero">
<div class="hero-copy">
<p class="project-note"><span></span> An experiment in Rust &amp; Loco</p>
<h1>A small blog.<br>Built for speed.</h1>
<p class="hero-description">The familiar joy of publishing, with a lighter footprint. Articles, comments, and a complete author workspace, built in Rust with a nod to Rails.</p>
<div class="hero-actions"><a class="button primary" href="/Cheetoh/getting-started/">Run it locally <span aria-hidden="true">↗</span></a><a class="text-link" href="/Cheetoh/architecture/">Explore the architecture</a></div>
<p class="hero-footnote">One application. Server-rendered pages. No JavaScript required.</p>
</div>
<figure class="hero-art"><img src="/Cheetoh/images/cheetah-sprint.webp" alt="A golden cheetah at full sprint, trailing cobalt speed ribbons." width="1536" height="1024" fetchpriority="high"><figcaption>Small by design. Quick by ambition.</figcaption></figure>
</section>

<section class="benchmark-strip" aria-label="Recorded local performance">
<div class="benchmark-intro"><strong>Speed, with receipts.</strong><a href="/Cheetoh/performance/">Read the measurement notes</a></div>
<div><strong>4,676<span>req/s</span></strong><span>Successful requests</span></div>
<div><strong>3.40<span>ms</span></strong><span>p95 response time</span></div>
<div><strong>47.42<span>MiB</span></strong><span>Peak application RSS</span></div>
<p>Local release build · small SQLite dataset · 8 clients · 10 seconds. A reproducible baseline, not a capacity claim or a Ghost comparison.</p>
</section>

<section class="publishing-section">
<div class="section-intro"><h2>A little CMS.<br>The whole publishing loop.</h2><p>Write a draft, put it into the world, and keep the conversation in good shape. The essentials work end to end.</p><a class="text-link" href="/Cheetoh/product/">What’s in scope</a></div>
<ol class="publishing-flow">
<li><span class="flow-dot" aria-hidden="true"></span><div><h3>Make room for an idea</h3><p>Private drafts and protected editing give authors a place to start.</p><span class="status">Private draft</span></div></li>
<li><span class="flow-dot" aria-hidden="true"></span><div><h3>Ready when you are</h3><p>Publish a post for readers, or archive it when its moment has passed.</p><span class="status published">Published article</span></div></li>
<li><span class="flow-dot" aria-hidden="true"></span><div><h3>Leave the door open</h3><p>Guest comments, author moderation, and bounded public discussions.</p><span class="status">Comments &amp; moderation</span></div></li>
</ol>
</section>

<section class="start-section">
<div><h2>From checkout<br>to first post.</h2><p>SQLite is the default. No separate database or frontend service to start.</p><a class="button primary" href="/Cheetoh/getting-started/">Open the setup guide</a></div>
<div class="terminal"><div class="terminal-heading"><span aria-hidden="true">● ● ●</span> Local development</div><pre><code>cargo build --locked -j 4
cargo run --locked -- db migrate
cargo run --locked -- task demo
cargo run --locked -- start</code></pre><p>Then open <span>localhost:5150</span></p></div>
</section>

<section class="explore-section"><h2>Look under the hood.</h2><div class="explore-links"><a href="/Cheetoh/architecture/"><h3>Architecture <span aria-hidden="true">↗</span></h3><p>Models, controllers, templates, and the seams between them.</p></a><a href="/Cheetoh/decisions/"><h3>Decisions <span aria-hidden="true">↗</span></h3><p>Why Loco, why server-rendered pages, and where the boundaries sit.</p></a><a href="/Cheetoh/github-actions/"><h3>Checks &amp; publishing <span aria-hidden="true">↗</span></h3><p>The workflows that check the app and publish these docs.</p></a></div></section>
