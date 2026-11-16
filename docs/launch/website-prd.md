# FAUNA launch website: product requirements

Status: proposed, 2026-11-15 (22:10 to 22:50 IST). Written by a research helper for the owner's review. It follows [`positioning.md`](positioning.md) and sits beside [`launch-plan.md`](launch-plan.md) and [`service-design.md`](service-design.md). Nothing here is built, bought, registered, or published. No website code exists. Every item marked **owner decides** is a default the owner can change.

**How to read paths in this file.** Links to files that exist today are written as links. Everything about the website itself (the `site/` folder, every page address such as `/install/`, every file name under the site) is **proposed** and does not exist yet.

**Market recheck applied.** [`positioning.md`](positioning.md) §9 records that kill criterion K5 is triggered and that two small open-source projects (humemory and Cuba-Memorys) already ship cue-fired reminders for coding agents. So no copy in this document says or implies "first", "only", or "nobody else". The site sells how FAUNA behaves and how that was tested, not a gap in the market.

**Words used once and then assumed.**

- *Static site*: plain files (HTML, CSS, images) made once at build time and handed to every visitor as they are. n8n analogy: a workflow that runs once and saves its output, not one that runs on every request.
- *Function*: a small piece of code the host runs only when someone calls it. Here it has one job: receive the waitlist form. n8n analogy: a webhook node.
- *Hook*: a command Claude Code runs by itself at a fixed moment, such as the start of a session.
- *PR (pull request)*: one small, reviewable change to the repository.
- *EARS*: a way to write requirements as "WHEN something happens THEN the site SHALL do something", so each one can be tested.
- *WCAG AA*: the common accessibility standard. For text it asks for a contrast ratio of at least 4.5 to 1 against its background.

## 1. Goal and the three numbers

**Goal, in one sentence.** A developer who lands on the site understands in ten seconds what FAUNA does and what is not built yet, can copy one command to try it, and can tell us in one sentence what their agent forgets.

**The three numbers (owner decides; these are aims, not forecasts).**

| # | Number | +7 days (2026-12-22) | +30 days (2027-01-14) | How it is counted |
|---|---|---|---|---|
| 1 | Waitlist answers to "What does your agent forget?" | 40 | 120, with at least 10 people ticking "happy to talk for 20 minutes" | Rows in the form database |
| 2 | Copies of the install command on the site | 150 | 500 | A first-party day counter (section 8.4). It counts button presses, not people and not installs |
| 3 | GitHub stars | 300 | 1,000 | GitHub. Same aim as [`launch-plan.md`](launch-plan.md) §8 |

Notes on honesty:

- Number 1 matches the launch plan. It is the number the site controls most directly.
- Number 2 is a weak signal. FAUNA has no telemetry (the program reports nothing home), so the site can count intent only. GitHub's own release download count is the second view of the same thing.
- Number 3 depends mostly on the launch posts, not on the site. The launch plan itself quotes that only about 3 in 100 Show HN posts reach 50 points. My own estimate for a floor is lower (100 at +7 days, 300 at +30 days); see owner decision 12.
- If the launch date moves to 2027-01-12 (the launch plan's fallback), the two dates move with it.

## 2. Audience and the job each visitor is doing

| Visitor | Where they come from | The job they are doing | What the page must give them in the first screen |
|---|---|---|---|
| **A. Daily coding-agent user** (Claude Code first) | A post, a friend, a list of Claude Code tools | "My agent said it would do something later and did not. Can I fix that in two minutes without sending my work to another service?" | One sentence, the demo, the install command, "macOS only today" |
| **B. Agent-platform engineer** | Hacker News, a search, an AI assistant's answer | "Is this real engineering or a wrapper? Show me the rules and the tests." | The claims ledger with tags, a link to the source, the "how it works" page |
| **C. Sceptic** | The launch thread | "What is the catch? What is not built? How is this different from what Claude Code already does, or from humemory?" | The "not built yet" list and a plain FAQ that answers both questions |
| **D. Future team buyer** (retention and erasure duties; not a launch audience) | A forwarded link | "Should I watch this?" | The planned rows, clearly tagged, and the waitlist |
| **E. AI assistant or search crawler** | Its own crawl | "Summarise this product correctly." | Clean text, a `/llms.txt` file, no hype word that could be quoted out of context |
| **F. Light Harness visitor** | The teaser link | "What is this, and is it real yet?" | "Documents, no code yet", three promises, one question |

## 3. What the research found

All pages were read on 2026-11-15. "Live" means fetched from the source that day. "Cached" means a search-index copy, with its date.

### 3.1 Reference sites

| Site | What it does in the first screen | What we take | What we avoid |
|---|---|---|---|
| Mem0, [mem0.ai](https://mem0.ai) (live) | Banner "Launching DolphinBench"; headline "AI memory that persists across sessions and agents"; two buttons; Python code in the hero; a benchmark section; SOC 2, HIPAA and GDPR badges | Real code in the first screen | Benchmark numbers and compliance badges (our never-say list). Also: do not lead with the dolphin, their benchmark now owns that animal |
| Zep, [getzep.com](https://getzep.com) (live) | "Build agents that do the job right"; landscape paintings as art; governance and audit focus; testimonials | Borrowed fine art gives a calm, serious mood at no drawing cost | Enterprise voice; testimonials we do not have |
| Supermemory, [supermemory.ai](https://supermemory.ai) (live) | Essay-style hero, figure captions, a latency table, an FAQ. A free local binary that is not open source | Figure captions under every picture; an FAQ near the end | Latency and benchmark tables |
| Letta, [letta.com](https://letta.com) (live) | Research-lab framing, a dated research list, one install line | A dated list of research notes as proof of work | |
| Memro, [memro.co](https://memro.co) (live) | A tag in the hero: "Developer preview · Source available"; one `npx` command; a live panel | A status tag in the hero itself. This is the closest thing to our honest tags | A licence that is not open source |
| Graphon, [graphonlabs.ai](https://graphonlabs.ai) (live) | "Persistent Intelligence", AGI framing, leaderboard claims, painted art with one accent colour | One accent colour only | The framing. It is the exact opposite of our tone |
| Ghostty, [ghostty.org](https://ghostty.org) (live) | An animated ghost drawn in text characters | One memorable image made from the product's own material (the terminal) | |
| TigerBeetle, [tigerbeetle.com](https://tigerbeetle.com) (live) | Install command per operating system in the hero; "Latest Release" with version and date; "Apache 2.0 Open Source (No CLAs)" | A version-and-date line and the licence beside the install command | |
| OpenCode, [opencode.ai](https://opencode.ai) (live) | "The open source coding agent"; a 1200 by 630 social image with alt text | The social card size and its alt text | |
| Bun, [bun.com](https://bun.com) (live) | Benchmark bars, each with its setup and a "reproduce" link | The rule behind it: a number appears only with a way to reproduce it. We have no numbers yet, so we show none | |
| Atuin, [atuin.sh](https://atuin.sh) (live) | Install line in the hero, a terminal mock-up, a mascot, an FAQ | Install first, questions last | A mock-up. Ours must be real output |
| Turso, [turso.tech](https://turso.tech) (live) | Offers a machine-readable version: `llms.txt`, a full-text file, Markdown copies of pages | Markdown copies of every page for AI assistants | |
| Zed, [zed.dev](https://zed.dev) (live) | A very plain product index | Restraint | |
| Ladybird, [ladybird.org](https://ladybird.org) (live) | Says plainly "Our first Alpha for macOS and Linux is coming later this year"; monthly news; build-from-source commands | Saying what does not exist yet, in the first screen | |
| Hermes Agent, [hermes-agent.nousresearch.com](https://hermes-agent.nousresearch.com) (live) | A classical engraving on a solid colour, serif capitals, an install box with tabs per operating system | Old engravings and a terminal box sit well together | Their blue-and-capitals look; ours must not resemble it |

### 3.2 Practices, each with its source

| # | Finding | Source | What it changes here |
|---|---|---|---|
| P1 | A study of more than 100 developer-tool pages found a shared shape: a centred hero, two buttons with a specific main one, a trust block, one big closing call to action, and plain language ("No salesy BS") | [Evil Martians](https://evilmartians.com/chronicles/we-studied-100-devtool-landing-pages-here-is-what-actually-works-in-2025), published 2025-07-08, live | Two buttons; the main one is the install command, not "Get started" |
| P2 | A bolder page that told some visitors "this is not for you" gave 14% more activated users on the same number of sign-ups | [Evil Martians, AppSignal case](https://evilmartians.com/chronicles/plus-14-percent-activated-users-for-appsignal-designing-a-new-homepage-in-code), published 2026-08-04, cached 2026-10-28. One case, one company | A "Not built yet" block and a "when not to use FAUNA" answer are worth their space |
| P3 | Hacker News: a Show HN must be something people can run; landing pages and sign-up pages are not allowed; no sign-up before trying | [Show HN guidelines](https://news.ycombinator.com/showhn.html), live | The home page is install-first. The waitlist never blocks the install. The Light Harness teaser is never a Show HN |
| P4 | Waitlists go cold: about half of people convert if let in within a month, under a fifth after three months | [Lenny's Newsletter](https://www.lennysnewsletter.com/p/what-is-good-waitlist-conversion), 2022-03-01, archive copy. Old, and about consumer apps; low confidence for our case | Write to every waitlist answer within 30 days. Do not hold FAUNA behind the list |
| P5 | `llms.txt` is a plain file at `/llms.txt` that tells AI assistants what the site is and links to Markdown copies of pages | [llmstxt.org](https://llmstxt.org/), live. Chrome's Lighthouse now checks for it: [Chrome docs](https://developer.chrome.com/docs/lighthouse/agentic-browsing/llms-txt), page updated 2026-05-05, live | Ship `/llms.txt` and a Markdown copy of each page |
| P6 | Google's rich result for software needs a price and a rating or review | [Google Search Central](https://developers.google.com/search/docs/appearance/structured-data/software-app), live | We have no ratings, so we do not chase that rich result and we invent nothing. We still publish honest structured data |
| P7 | A link preview needs four tags: title, type, image, address | [ogp.me](https://ogp.me/), live | One social card per page, 1200 by 630, with alt text |
| P8 | Claude Code already has time-based reminders and scheduled tasks | [Claude Code docs, scheduled tasks](https://docs.claude.com/en/docs/claude-code/scheduled-tasks), page dated 2026-11-12, cached 2026-11-14 | The FAQ must answer "Claude Code already has reminders. Why FAUNA?" plainly (section 5, block 9) |
| P9 | Anthropic's own frontend-design skill lists "warm cream background, high-contrast serif, terracotta accent" as the most common AI-made look, and a newspaper layout with thin rules as another. Impeccable lists the "editorial serif" lane as crowded | [anthropics/skills, frontend-design](https://github.com/anthropics/skills/tree/main/skills/frontend-design) and [pbakaus/impeccable](https://github.com/pbakaus/impeccable), both read locally and checked against upstream, live | The field-notebook idea stays, but not in cream, serif and terracotta. Section 6 says how |
| P10 | Public-domain natural history plates may be reused, including commercially | [Biodiversity Heritage Library, copyright and reuse](https://about.biodiversitylibrary.org/help/copyright-and-reuse/), live | Species drawings can cost $0 (section 6.6). Each plate's own rights line is still checked at build time |
| P11 | Hosting facts, as of 2026-11-15 (all live unless marked): Cloudflare serves static files free and without a request limit; its free plan allows 500 builds a month and 100,000 function calls a day; its small database (D1) allows 100,000 rows written a day free; its spam check (Turnstile) is free; its Web Analytics is free and "does not collect or use your visitors' personal data". Vercel's free plan is "restricted to non-commercial personal use only" (cached 2026-06-10 and 2026-09-08). Netlify's free plan has a hard limit of 300 credits a month, and one production deploy costs 15. GitHub Pages has no functions and is not for commercial software-as-a-service use | [Cloudflare Pages limits](https://developers.cloudflare.com/pages/platform/limits/), [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/), [D1 pricing](https://developers.cloudflare.com/d1/platform/pricing/), [Turnstile plans](https://developers.cloudflare.com/turnstile/plans/), [Web Analytics FAQ](https://developers.cloudflare.com/web-analytics/faq/), [Vercel Hobby](https://vercel.com/docs/plans/hobby), [Netlify credit pricing](https://docs.netlify.com/manage/accounts-and-billing/billing/billing-for-credit-based-plans/credit-based-pricing-plans/), [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) | Cloudflare is the host that fits a $0 budget with a form (section 8.2) |
| P12 | On Cloudflare, new domains default AI crawlers (search, agents, training) to "allow" | [Cloudflare AI crawl control](https://developers.cloudflare.com/ai-crawl-control/features/manage-ai-crawlers/), cached 2026-11-14 | Good for findability. The owner decides whether training crawlers stay allowed (owner decision 10) |

**What the pattern says.** The pages that developers trust put a command in the first screen, name the licence and the version, and say what is missing. The pages they distrust lead with numbers and badges. FAUNA cannot win on size or numbers, so the site wins on being checkable: every claim has a tag and a place to verify it.

## 4. Site map

All addresses below are proposed.

### 4.1 Two states of the same site

The launch plan asks for a coming-soon page in week 1 and the full site in week 3. So the site has one switch, set in one data file:

- **Before release ("coming soon").** The hero says FAUNA is not released yet and gives the planned date. The main action is the waitlist question. There is no install command, because there is nothing to install.
- **After release.** The hero shows the install command. The waitlist question moves lower on the page.

### 4.2 Pages for launch day

| Address | Purpose | Notes |
|---|---|---|
| `/` | Home: what it is, the demo, the claims ledger, install, the question | Section 5 |
| `/install/` | Quick start: the commands from [`service-design.md`](service-design.md) §4.2 and §5, what gets added to Claude Code, how to uninstall, how to delete your data | "macOS only today" sits beside the command. Commands stay placeholders until the service design's spikes confirm them |
| `/install.sh` | The install script that the service design's Path A fetches | The script's content belongs to the service design. The site only serves it. Ships only if that path is chosen |
| `/how-it-works/` | The rules in plain words: word cue or time cue, "stays due until you close it", "the model cannot close its own", what is stored and what is not, the honest limits | Includes the "what FAUNA stores" page the service design asks for (§9) |
| `/field-notes/` | The notebook: dated posts, with an RSS feed (a file that lets readers subscribe) | First post: "27 corrections to our own research" |
| `/field-notes/27-corrections/` | The first post | Built from [`../mechanisms/README.md`](../mechanisms/README.md) and the dossiers it names. Claim-bearing, so Opus writes it and the owner reads it before it goes out |
| `/light-harness/` | Teaser and waitlist for Light Harness | Spec lives in the Light Harness repository. Built before launch; **when it is published is owner decision 8**, because the launch plan places it in mid-January |
| `/privacy/` | What the site collects, where it is kept, how to have it deleted | Needs a contact address and a named data controller (owner decision 7) |
| `/colophon/` | How the site was made: fonts and their licences, the source of every plate, tools used, and a credit line for AI help | Also the proof that the plates are public domain |
| `/llms.txt`, a `.md` copy of each page, `/robots.txt`, `/sitemap-index.xml`, `/404`, one social card per page | Findability and housekeeping | Section 8.7 |

### 4.3 What waits until after launch

A documentation site, a "how FAUNA compares" page of its own, pricing, the team server page, any benchmark page (only after a run is published with its full setup), site search, a changelog page (GitHub Releases is the changelog at first), a public page of waitlist answers (needs each person's permission), and the launch plan's "try the matcher in the browser" idea.

## 5. Home page, section by section

Rules for all copy on this page:

- Every product claim carries a tag: **built**, **in progress**, or **planned**. The tags come from [`positioning.md`](positioning.md) §4 and are kept in one proposed data file (section 6.8, idea 1). When a ticket is merged the tag changes in that file, in the same PR as the proof.
- Tags below are true **as of 2026-11-15**. The Claude Code adapter (tickets F-51.1 to F-51.10) is not built as a program: as of 2026-11-16 only the engine pieces F-51.1, F-51.2, and F-51.3 are built (PR #214, PR #225, PR #229), and the repository has no LICENSE file yet. Both are "in progress".
- No "first", "only", "nobody else". No benchmark numbers. No "brain-inspired", "neuro", "AGI", "compliant", "certified", "GDPR-ready", "production-ready".
- "No model call" always names what it applies to: matching and showing a reminder. The coding agent is itself a model.
- "On your machine" never becomes "private" or "offline". Your coding agent still talks to its own provider.
- Program and command names are proposed in the F-51 tickets. Copy uses the names that ship.

### Block 1. Top bar

- **Purpose.** Say where you are and offer four exits.
- **Content.** Wordmark "FAUNA". Links: How it works, Install, Field notes, GitHub. A light and dark switch.
- **Before the repository is public,** the GitHub link is hidden, not dead.

### Block 2. Hero

- **Purpose.** In ten seconds: what it does, that it is real, how to try it.
- **Status line above the headline (after release):** `v0.1.0 · released 2026-12-15 · macOS · Apache-2.0`. Each part is filled from real data at build time. The licence part appears only once a LICENSE file exists in the repository. *(in progress)*
- **Headline:** Your agent forgets what it promised. Fieldjay doesn't.
- **Sub-line:** Open-source memory for AI agents that starts with reminders. Tell your coding agent to remind you later. FAUNA shows the reminder at the start of a later session, once its words have come up or its time has passed. No model call to match it. One program and one SQLite file on your Mac.
- **Tags under the sub-line, as small stamps:** Reminder engine **built** · Claude Code hook **in progress** · No model call to match or show **built** · macOS only today.
- **Main button (after release):** the install command in a box, with the label "Copy install command". The exact command is owner decision 3. Under it, in small type: "macOS only today. Read the script before you run it: [link to the script]."
- **Second button:** Read the source on GitHub
- **Text link:** See what is not built yet (jumps to block 7)
- **Before release, the hero changes to:** status line "Not released yet. Planned for 2026-12-15." The main action becomes the question from block 10, and the second button becomes "Read the field notes".

### Block 3. The demo: "Two sessions, one reminder"

- **Purpose.** Show the product working, in the product's own material. This is the launch plan's story A.
- **Content.** A typeset terminal transcript in two panes, "Session one" and "Session two", with real text a visitor can select and copy. A "Play the recording" button loads the real terminal recording only when pressed.
- **Heading:** Two sessions, one reminder
- **Caption under it (the provenance line):** Recorded 2026-12-xx with FAUNA v0.1.0 at commit `xxxxxxx`. Unedited output. Nothing on this page is a mock-up.
- **Proposed storyboard (the recording decides the final words, never the other way round):**
  1. Session one. The developer types: "Remind me to run the migration once the deploy has succeeded." The agent creates a reminder with the cue words "deploy" and "succeeded".
  2. The developer, in a normal terminal, adopts it by retyping its id. Line on screen: the reminder is now owner-approved. *(This step exists because a reminder made by the agent shows only its id and cue words until the owner adopts it.)*
  3. Later, a tool prints "deploy succeeded". Nothing visible happens. The reminder has fired quietly.
  4. Session two, next morning. Before the developer types anything, the session opens with: "1 reminder due: run the migration."
  5. The developer closes it from the terminal. The agent cannot.
- **Tag:** engine behaviour **built**; hook and commands **in progress (F-51)**. Until the recording exists the block shows the heading and one line: "The recording goes here when the hook is built. We do not show mock-ups."

### Block 4. The claims ledger

- **Purpose.** Signature idea 1. Turn "we are honest" into something a visitor can count and check.
- **Heading:** What is built, and how you can check
- **Line under the heading, generated from the data:** 5 built · 2 in progress · 1 planned · last checked 2026-11-15
- **Rows (claim, tag, how to check). Wording for the site:**

| Claim | Tag today | How to check |
|---|---|---|
| A reminder is matched and shown with no model call and no embedding | built | The engine source has no model or network call on any path |
| The engine is one program and one SQLite file | built | The engine folder and its two dependencies |
| The Claude Code hook that shows due reminders at session start | in progress (F-51) | The tickets, in public |
| A fired reminder stays due until a trusted close. It never fires twice | built | The tests named for F-47 to F-49 |
| The model can create and list reminders. It cannot close one | in progress (F-51) | The refusal test, when merged |
| Every rule has a test that fails when the rule is removed | built | The break tests recorded in the steps log |
| Reminder state can be rebuilt from the event log | built | The rebuild test for F-50 |
| Facts keep their history; erasure returns an honest receipt | planned | Nothing to check yet. That is the point of the tag |

  The counts in the line above must equal the rows shown. A build check fails if they do not (section 10). The seventh row is not in the positioning table (§4). It comes from positioning §9 ("state can be rebuilt from the log") and ticket F-50.
- **Closing line:** If a tag here is wrong, that is a bug. Tell us.

### Block 5. How it works, in three steps

- **Purpose.** Give visitor B the mechanism without a diagram of boxes.
- **Heading:** How a reminder lives
- **Step 1, "Set."** You ask, the agent writes a reminder. It has a cue: one to five words that must all appear, or a time. *(engine built; agent tools in progress)*
- **Step 2, "Wait."** FAUNA stores each new event and checks its words against an index. The waiting list never goes into a prompt, so holding more reminders does not cost more tokens. *(built)*
- **Step 3, "Show, then close."** At the start of a session, due reminders are printed once. A reminder stays due until you close it from your own terminal. The agent can create and list. It cannot close. *(showing and closing commands in progress, F-51)*
- **Honest limit, printed in the same block:** Without Claude Code's sandbox turned on, the "agent cannot close" rule is a speed bump, not a wall. The how-it-works page explains why.
- **Link:** Read the rules in full

### Block 6. The plates

- **Purpose.** The memory aid. One species per feature, drawn as a numbered plate.
- **Heading:** The animals are illustrations, not proof
- **Intro line:** Each rule in FAUNA started as a question about how an animal or a person remembers. A test, not the animal, decides whether the rule stays.
- **Plate G. Reminders.** Western scrub jay. Caption: "Scrub jays learn how fast hidden food spoils. FAUNA borrowed one small idea from that: a reminder can expire. The rest of this feature comes from research on how people remember to do things later. The bird proves nothing. The tests do." **built**
- **Plate B. Facts that keep their history.** Crab (exact species from the dossier at build time). Caption: a short true line from [`../mechanisms/write-gate-and-revision.md`](../mechanisms/write-gate-and-revision.md), written by Opus and checked against the dossier. **planned**
- **Plate E. Finding things cheaply.** Rat. Caption from [`../mechanisms/retrieval-and-places.md`](../mechanisms/retrieval-and-places.md), same rule. **planned**
- **Plate H. Erasure.** An empty frame. Caption: "No specimen. No animal deletes a memory in a way you can verify. This one is engineering and law, and it is not built." **planned**

### Block 7. Not built yet

- **Purpose.** Say it before the sceptic does (practice P2).
- **Heading:** Not built yet
- **Body:** Facts and revision. Retrieval. Erasure receipts. A team server. Linux and Windows. Any agent other than Claude Code. Published benchmark results. If you need those today, FAUNA is not the tool yet. *(all planned, or not planned at all, as marked on the how-it-works page)*
- **Second paragraph, "When not to use FAUNA":** If you want search over old chats by meaning, use a tool built for that. FAUNA v0.1 matches exact words and times.

### Block 8. Others doing this (owner decides whether this block ships; decision 9)

- **Purpose.** Answer "how is this different?" without claiming a gap and without running anyone down.
- **Heading:** Others doing this
- **Body:** FAUNA is not alone here. Claude Code has time-based reminders and scheduled tasks of its own. Gemini and ChatGPT can run tasks when an email or a message arrives. Two small open-source projects, humemory and Cuba-Memorys, also bring back reminders on a cue for coding agents. We have not run them side by side with FAUNA yet, so we make no claim about which is better.
- **What FAUNA chooses, stated as behaviour:** the model cannot close its own reminders *(in progress)*; every rule has a test that fails when the rule is removed *(built)*; state can be rebuilt from the log *(built)*; and we publish our research corrections *(built: the corrections exist in the repository; the post is in progress)*.
- **Rule.** The block names humemory and Cuba-Memorys, links to both, and says nothing about them we have not checked on the day of publishing.

### Block 9. Questions

- **Purpose.** Catch the five objections a launch thread will raise.
- **Heading:** Questions
- **"Claude Code already has reminders. Why FAUNA?"** Use them if they cover you. FAUNA is for a different case: a reminder cued by words that come up in the agent's own work, matched without a model, that stays due until you close it yourself.
- **"Is it just word matching?"** Yes. All the cue words must appear. That is why every fire can be explained, and why it will sometimes miss. We say so when it does.
- **"What does it store?"** Your typed prompts, with listed secret formats removed. Tool output as a de-duplicated list of words, not the text. Personal details you type are not removed. Secrets in formats we do not list may be stored. Details on the how-it-works page. *(decided in the spec; in progress)*
- **"Does anything leave my machine?"** FAUNA is designed to make no network connection, and has no account, no usage reporting and no update check. Your coding agent still talks to its own provider as before. *(Wording follows [`service-design.md`](service-design.md) §9: it becomes "makes no network connection" only when the blocked-network test exists.)*
- **"What is the licence?"** Apache-2.0 *(in progress until the LICENSE file is in the repository)*.
- **"Why animals?"** They are where the questions came from. They are not evidence that the software works.

### Block 10. The question

- **Purpose.** The waitlist. One question, because one honest sentence from a user is worth more than an email address.
- **Heading:** What does your agent forget?
- **Line under it:** One sentence is enough. We read every answer. FAUNA is free to install either way.
- **Field 1 (required):** a text box, up to 500 characters. Placeholder: "It said it would re-run the flaky test on Friday."
- **Field 2 (optional):** Email, "only if you want a reply".
- **Tick box (optional):** I am happy to talk for 20 minutes.
- **Consent line and button:** section 9.3. Button text: Send my answer
- **After sending:** "Thank you. Filed in the notebook." Then one optional follow-up: "Does your agent's built-in memory or scheduling already cover this?" with three choices: Yes, Partly, No.

### Block 11. Footer

- GitHub, Field notes, RSS, Privacy, Colophon, Light Harness (when published). Licence line. One line: "FAUNA is an independent open-source project. It is not related to the Fauna database service."

## 6. Design system

### 6.1 The direction, kept and challenged

**Kept:** a naturalist's field notebook. It is not decoration here. The project really is a research log with dated corrections, so the notebook is the literal subject.

**Challenged:** the obvious version of that idea (cream paper, a high-contrast serif, a terracotta accent, small capital labels) is the single most common AI-made look in 2026 (practice P9). A visitor would read it as a template in one second, and the page would lose the trust it is trying to earn.

**So the notebook changes in four ways:**

1. **Paper is cool, not cream.** A grey-green field-book page with a faint grid, like a surveyor's notebook.
2. **Ink is blue-black. The one accent is red, and red has one meaning: "due".** It marks a due reminder, the main button, and nothing else.
3. **Dark mode is night notes under a red lamp:** a deep blue-black page, pale ink, and the same red, lifted so it stays readable.
4. **Three bans keep it out of the crowded "editorial" lane:** no small spaced-out capital labels above headings; no three columns divided by thin rules; and no screen without a picture (a plate or the terminal is always in view).

### 6.2 Tone of voice

Calm, exact, a little dry. Short sentences. Each claim is followed by how it was tested. We say what is not built. No exclamation marks, no superlatives, and no long dashes in site copy (use a full stop or a comma).

### 6.3 Colour tokens

A token is a named colour used everywhere, so a change is made once. Contrast ratios were computed with the WCAG formula on 2026-11-15. Every text pair is at least 4.5 to 1.

| Token | Light | Contrast (on paper / on paper-2) | Dark | Contrast (on paper / on paper-2) | Used for |
|---|---|---|---|---|---|
| `paper` | `#EDF0EA` | | `#10161C` | | Page background |
| `paper-2` | `#E1E6DE` | | `#18212A` | | Panels, the terminal, table stripes |
| `rule` | `#C2CBC3` | 1.45 (decoration only) | `#2C3944` | 1.54 (decoration only) | Grid lines and plate frames. Never the only sign of anything |
| `ink` | `#16212B` | 14.19 / 12.88 | `#DCE3E0` | 13.96 / 12.49 | Headings and body text |
| `ink-2` | `#3F4B55` | 7.77 / 7.06 | `#A9B4B6` | 8.57 / 7.67 | Secondary text, captions |
| `ink-3` | `#58646C` | 5.28 / 4.80 | `#8A979D` | 6.06 / 5.42 | Small notes, and form field borders (borders need 3 to 1) |
| `due` | `#A3231C` | 6.49 / 5.89 | `#FF8273` | 7.54 / 6.74 | The accent: due marks, the main button, links on hover |
| button text on `due` | `paper` | 6.49 | `paper` | 7.54 | Text on the main button |

Rules: the theme follows the visitor's system setting, with a switch that remembers the choice. Links are underlined, so colour is never the only sign. The focus ring (the outline shown when moving with the keyboard) is 2 pixels of `ink`, offset by 2 pixels.

### 6.4 Type

Both fonts are free under the SIL Open Font License 1.1 and are served from the site itself, not from a font service, so no visitor data goes to a third party.

| Role | Font | Why | Detail |
|---|---|---|---|
| Headings and body | **Literata** (variable) | Made for long reading; has true italics, which Latin species names need | One variable file with the optical-size and weight axes. Headings at weight 600 to 700 |
| Code, the terminal, ids | **Commit Mono** | A quiet, neutral code font that is not one of the over-used ones | Latin subset only, weights 400 and 700 |

Both come through Fontsource (a project that packages open fonts for self-hosting), version 5.3.0 at the time of checking. The colophon names both licences. Fallbacks: Georgia for Literata, the system monospace for Commit Mono, with size adjustments so the page does not jump when fonts load.

Scale: body text 18 pixels on desktop and 17 on phones, line height 1.6, lines no wider than 68 characters. The headline scales between 36 and 64 pixels with the screen. Code is 15 to 16 pixels.

### 6.5 Spacing and layout

- One spacing scale based on 4 pixels: 4, 8, 12, 16, 24, 32, 48, 64, 96.
- One reading column up to 720 pixels wide, with a margin column on wide screens for plate numbers and side notes, the way a notebook has a margin.
- The paper grid is 24 pixels and text sits on it.
- Corners are square or 2 pixels. No drop shadows, no glass effects, no colour gradients.
- Phones first: everything works at 360 pixels wide with a 16-pixel edge and no sideways scrolling.

### 6.6 Illustration: the plates, at $0

**Style.** Single-colour ink line drawings in `ink` on `paper`, in a thin frame, each with a plate letter that matches the stage in [`../mechanisms/README.md`](../mechanisms/README.md) (G for reminders, B for facts, E for retrieval, H for erasure), a common name, and the Latin name in italics.

**How to make them without spending money, in order of preference:**

1. **Public-domain natural history plates, traced to one line style.** The Biodiversity Heritage Library allows reuse of public-domain works (practice P10). A candidate for the jay is Audubon's "Ultramarine Jay" plate. **Low confidence:** which species that plate really shows, and the rights line of the particular scan, are both checked at build time and recorded in the colophon. If either check fails, use a different plate.
2. **Hand-drawn vector outlines** (SVG, a drawing stored as text) made by the builder. Plainer, but no rights question at all.
3. **AI-generated drawings:** only with the owner's go, and with a visible credit in the colophon. Not the default, because "is this AI art?" is an argument the launch does not need.

**Launch set:** jay (reminders, built), crab (facts, planned), rat (retrieval, planned), and the empty frame (erasure, planned). The dolphin (identity) waits, because Mem0's "DolphinBench" now owns that animal in this market.

**Rule for every caption:** it says what was borrowed, how weak or strong the source is, and ends by saying the animal is not proof. Captions are claim-bearing, so Opus writes them from the species roster ([`../mechanisms/species-roster.md`](../mechanisms/species-roster.md)) and the owner reads them.

### 6.7 Motion

- CSS only. No animation library is needed.
- One planned moment: when the claims ledger first comes into view, the stamps press in, one after another, over about half a second in total.
- Everything else is a quiet state change of 120 to 240 milliseconds, moving only position and opacity.
- If the visitor's system asks for reduced motion, nothing moves.
- The terminal recording never plays by itself.

### 6.8 The signature ideas

**Idea 1: the claims ledger. Build this first.** A counted, stamped table directly under the demo (block 4). It is generated from one proposed data file, `site/src/data/claims.json`, that mirrors the table in [`positioning.md`](positioning.md) §4. Status is shown by shape as well as colour: **built** is a solid ink stamp, **in progress** is an outlined stamp, **planned** is a dashed pencil outline. The same file feeds the hero tags, the `/llms.txt` file and the structured data, so the site cannot say "built" in one place and "planned" in another.

Why first: it is plain HTML, costs almost nothing, does not wait for the program to exist, works on the coming-soon page, and it is the one thing on the site a rival's page does not have. It also fits the market recheck: the difference left to claim is trust, and this is trust made visible.

**Idea 2: "Two sessions, one reminder" as a real transcript.** The hero demo is typeset text, not a video and not a mock-up, with a provenance line (date, version, commit, "unedited"). The real recording loads only when asked for. It depends on the F-51 tickets, so it is built second.

**Idea 3: "Plate H: no specimen", and the errata motif.** The empty frame for erasure says in one picture that biology is not our proof. Alongside it, the field notes show corrections the way a notebook does: the old claim struck through, the correction beside it, and a date. One strict rule: **every struck phrase sits inside a sentence that is true when read as plain text**, for example "We first wrote that this gave a 9 times gain in reliability. That was wrong: it is 6 to 9 times less forgetting but only 1.7 times more success." AI summarisers and screen readers often ignore strike-through, so a bare struck hype phrase could be quoted as our claim.

## 7. Components

Each is one small, reusable piece. Names are proposed.

| Component | What it is | Notes |
|---|---|---|
| Top bar | Wordmark, four links, theme switch | Works without JavaScript except the switch |
| Status stamp | The built / in progress / planned mark | Shape plus word, never colour alone |
| Version line | Version, date, platform, licence | Filled at build time; hides any part that is not true yet |
| Command box | A command with a copy button | The command is selectable text. The button says "Copied" for two seconds and reports to screen readers |
| Session transcript | Two labelled panes of terminal text | Real text. Scrolls sideways inside itself on phones, never the page |
| Recording player | Loads the terminal recording on request | Loaded only on click, so it costs nothing until used |
| Claims ledger | The table and its count line | Generated from the claims data file |
| Plate | Framed drawing, letter, names, caption, tag | The empty variant is plate H |
| Step list | Three numbered steps | Used once. It is a real sequence, so numbers are fair |
| Limit note | A short "honest limit" note | Margin note on wide screens, inline on phones. No coloured side stripe |
| Question list | Questions that open and close | Uses the browser's built-in element, so it works without JavaScript |
| Waitlist form | Block 10 | Works without JavaScript (a normal form post). Errors appear beside the field |
| Field-note card and post layout | Date, title, one-line summary; post with errata marks | |
| Errata mark | Struck phrase with its correction and date | Follows the rule in idea 3 |
| Footer | Links, licence, the "not related to" line | |
| Social card | One 1200 by 630 image per page | Made at build time from the page title and a plate |

## 8. Tech

Versions were read from the npm registry (the public catalogue of JavaScript packages) on 2026-11-15, live. The repository's practice is to wait 7 days before adopting a new release, so the builder pins the newest version that is at least 7 days old on the day of the PR and writes the exact number in the lock file.

### 8.1 Stack

| Piece | Choice | Version seen 2026-11-15 | Why |
|---|---|---|---|
| Site builder | **Astro**, static output | 7.4.12 is the latest; 7.4.7 (published 2026-11-05) is the newest that is at least 7 days old | It turns pages into plain HTML with no JavaScript unless a component asks for it. That fits a text-first site |
| Runtime for building | Node.js | Astro 7 needs 22.23.4 or newer. The machine's default (22.22.2) is too old; version 24.22.1 is already installed through nvm and must be selected | |
| Styling | Plain CSS with custom properties (the tokens in section 6.3) | none | One small stylesheet. No Tailwind, no component library; they add weight and push the page toward a template look |
| Type checking | TypeScript with Astro's checker | typescript 7.0.2, @astrojs/check 0.9.12 | Catches broken data files at build time |
| Sitemap and feed | @astrojs/sitemap, @astrojs/rss | 3.7.5, 4.0.19 | |
| Fonts | Fontsource packages for Literata (variable) and Commit Mono | Fontsource 5.3.0 | Self-hosted, no font service |
| Social cards | astro-og-canvas (or satori if it fits better) | 0.13.3 (satori 0.63.2) | Makes the 1200 by 630 images at build time |
| Terminal recording | asciinema-player, loaded only on click | 3.18.0, Apache-2.0 | It is about 1.7 MB unpacked, so it must never load by default |
| Host tooling | wrangler (Cloudflare's command-line tool) | 4.162.0 | Local preview of the function and database |
| Checks | Playwright with axe (accessibility), Lighthouse CI (speed), html-validate, linkinator (links) | @playwright/test 1.65.1, @axe-core/playwright 4.14.0, @lhci/cli 0.16.1, html-validate 11.21.1, linkinator 8.1.0 | Each acceptance line in section 10 maps to one of these |

Not used, on purpose: React or any other interface framework, an animation library (GSAP 3.15.1 and Motion 14.14.0 were checked and are not needed), a content management system, and a documentation theme (Starlight 0.43.1 waits until there are real docs).

**Where the code lives (owner decision 5).** Recommended: a proposed `site/` folder inside the FAUNA repository, so a claim and its proof change in the same PR. It is a separate small toolchain in its own folder and touches nothing in the engine. The alternative is a separate repository.

### 8.2 Hosting

**Recommended: Cloudflare, free plan** (practice P11). Static files are free without a request limit, which matters on a launch day. One function and one small database cover the form. The repository's own rule says no cloud service without the owner's explicit go, so **creating the account and connecting the repository is owner decision 2**.

- Cloudflare offers two ways to host this: Pages, and Workers with static assets. Their migration guide says Workers has the broader feature set and a similar cost structure ([guide](https://developers.cloudflare.com/workers/static-assets/migration-guides/migrate-from-pages/), live 2026-11-15). **Not verified:** which one Cloudflare recommends for a new project today. The builder checks on the day and records the answer; the site code is the same shape either way.
- Why not the others: Vercel's free plan is for non-commercial personal use, and FAUNA has a paid ladder planned. Netlify's free credits would run out on a busy day (a hard limit). GitHub Pages cannot run the form.
- The site works on the host's free address. A custom domain is a separate, paid, owner decision (1).

### 8.3 Form backend

One function at the proposed address `/api/waitlist` that accepts a normal form post, checks it, writes one row to the database (Cloudflare D1, a small SQLite database run by the host), and shows the thank-you page. n8n analogy: a webhook node, an IF node, and a "insert row" node.

Spam protection, simplest first:

1. A hidden field that people never fill and bots usually do (a "honeypot").
2. A minimum time between page load and sending.
3. A daily cap on rows (for example 2,000), after which the form says "We are full for today. Please try tomorrow."
4. Cloudflare Turnstile (a free human check) is **held in reserve**. It loads a script from Cloudflare into the visitor's browser, so we add it only if steps 1 to 3 fail.

The function stores no IP address and no browser details.

### 8.4 Analytics that respect privacy

Follows [`service-design.md`](service-design.md) decision 14: no third-party trackers; a cookieless count at most.

- **Four first-party counters,** kept as one number per day per action in the same database: `copy_install`, `click_github`, `play_demo`, `submit_waitlist`. No cookie, no visitor id, no IP. They count presses, not people.
- **Page views:** Cloudflare Web Analytics, which is free, uses no cookies, and states that it "does not collect or use your visitors' personal data" (practice P11). It does load a small script from Cloudflare. It cannot record custom events yet, which is why the four counters exist. Turning it on is part of owner decision 10. The alternative is no page-view count at all.
- No Google Analytics, no advertising pixels, no session recording, no fingerprinting. The privacy page lists exactly what is above.

### 8.5 Performance budget

Measured with Lighthouse on its phone setting. These are targets the builder checks, not results; nothing has been measured yet.

| Item | Budget |
|---|---|
| Lighthouse scores on the home page | Performance 95 or more; Accessibility 100; Best Practices 100; SEO 100 |
| Largest element painted | Within 2.0 seconds |
| Layout shift | 0.05 or less |
| JavaScript before any click | 10 KB compressed or less (theme switch, copy button, counters) |
| CSS | 15 KB compressed or less, one file |
| Fonts | Two files preloaded; total 250 KB or less. If Literata's variable file is heavier, cut axes or use two fixed weights |
| Whole home page before the recording is requested | 500 KB or less |
| Images | SVG for plates; any bitmap in a modern format with width and height set |

### 8.6 Accessibility requirements

Target: WCAG 2.2 level AA.

- Everything works with a keyboard alone, in a sensible order, with a visible focus ring and a "skip to content" link.
- Text contrast as in section 6.3. Status is never shown by colour alone.
- Every plate has alt text that says what it is. The empty plate's alt text says it is empty on purpose.
- The demo is real text. The recording has the same content as the transcript beside it.
- Form fields have visible labels. Errors are written next to the field and announced to screen readers. Nothing depends on a placeholder.
- Reduced-motion setting respected. Nothing plays by itself.
- Buttons and links are at least 24 by 24 pixels. The page reads correctly at 200% zoom and at 320 pixels wide.
- The page language is set, headings go in order, and tables have header cells.
- Automated check: zero axe violations on every page, in light and dark. A person also does one pass with the keyboard and one with VoiceOver (the screen reader on a Mac) before launch.

### 8.7 SEO and being findable by AI assistants

- **Per page:** one clear title, a description of 150 characters or less, a canonical address, and the four link-preview tags (practice P7) plus the matching ones for X.
- **`/llms.txt`** (practice P5): a short plain file with the one sentence, the claims with their tags, and links to the Markdown copy of each page. It is generated from the same claims data file, so an assistant reads "in progress" where a person does.
- **Markdown copies:** each page is also served as `.md`, and each HTML page points to its copy with a `link rel="alternate" type="text/markdown"` tag.
- **Structured data** (a small block that tells search engines what the page is): a software entry with name, description, operating system "macOS", category "developer application", licence, repository address and price 0. **No rating, no review, no award,** because none exist (practice P6). Field notes get an article entry with the date and author.
- **`/robots.txt`** allows everything, and names the sitemap. Whether AI training crawlers stay allowed is part of owner decision 10. Recommended: allow, because being quoted correctly by assistants is one of the few free channels.
- **Sitemap and RSS** are generated at build time.
- **Search terms to write naturally into headings and text,** not stuff: "reminders for Claude Code", "memory for AI agents", "coding agent forgets", "open-source agent memory". Not checked against search volume; low confidence.
- **The name.** "Fauna" was also a database service that shut down on 30 May 2025, and its packages still hold the bare name on several registries ([`service-design.md`](service-design.md) §2.2). Titles therefore say "FAUNA: memory for AI agents", and the footer carries the "not related" line. See owner decision 13.

## 9. Waitlist and data

### 9.1 What the waitlist is for

FAUNA will be free to install, so this is not a queue. It has two jobs:

1. **Recruit people to interview.** The kill criteria K1 and K6 in [`../../TRIAGE.md`](../../TRIAGE.md) depend on ten buyer interviews, and the launch plan wants them done by 2026-12-06. That is before launch day, which is why the coming-soon page with this form ships in week 1.
2. **Collect the words people use** for what their agent forgets. Those words improve the copy and choose the second agent to support.

### 9.2 What is collected and where it is kept

| Field | Required | Why |
|---|---|---|
| Answer to "What does your agent forget?" (up to 500 characters) | Yes | The point of the form |
| Email | No | Only to reply or to arrange a call |
| "Happy to talk for 20 minutes" | No | Finds interviewees |
| Follow-up: "Does your agent's built-in memory or scheduling already cover this?" Yes / Partly / No | No | A weak, early hint about K1 |
| Which product (FAUNA or Light Harness), which page, the day, and the name of the site that sent the visitor (host name only, no full address) | Automatic | To tell the two lists apart and see which posts work |
| Version of the consent text shown | Automatic | So we can prove what the person agreed to |

**Not collected:** IP address, browser details, cookies, location, name, company.

**Kept in:** one table in the Cloudflare D1 database in the owner's own hosting account. Only the owner can read it. Nothing is sent to an email tool, a spreadsheet service or a customer database unless the owner later decides to and the privacy page is updated first.

**Kept for:** 12 months, then deleted, unless the person is in an active conversation with the owner. Anyone can ask for deletion through the contact address on the privacy page; the owner deletes the row within 7 days. (Both periods are proposals; owner decision 7.)

**Note:** the host handles each visitor's IP address in order to deliver the page, as every web host does. The privacy page says so. This document gives no legal view; the owner checks what the law where he lives and where visitors live requires. The site never says "compliant" or "GDPR-ready".

### 9.3 Consent wording

Shown directly above the button, in normal-size text:

> We keep your answer, and your email if you give one, to learn what to build and to reply to you. We do not sell it or share it, and we do not add you to a newsletter. Ask us to delete it at any time. [Privacy]

Beside the optional email field: "Only if you want a reply."

Beside the tick box: "I am happy to talk for 20 minutes. We will email once to arrange it."

For Light Harness the email is required, because there is nothing to install and a reply is the only thing we can offer: "We will email you once, when there is something you can try."

If the owner ever wants to quote an answer in public, he asks that person first, by email. No answer is published by default.

### 9.4 How answers feed the buyer research

- **Waitlist answers are not interviews.** People who fill in a form about forgetting are people who already feel the problem. Counting them toward K1 or K6 would bias the result toward "keep going". They are recorded as a separate, labelled, weak signal.
- **What they are used for:** (a) every "happy to talk" row is an interview candidate; the owner picks for variety, not for enthusiasm, and follows the interview plan in [`service-design.md`](service-design.md) §8.6; (b) the follow-up question gives an early read on K1: if most answers say "Yes, built-in memory already covers this", that is a reason to look harder before spending more; (c) the owner tags each answer once a week as "forgotten follow-up", "forgotten fact", "forgotten preference" or "other", which shows whether reminders are the pain people name without being asked.
- **Where the result is written:** the interview counts go into [`../../TRIAGE.md`](../../TRIAGE.md) by the owner, as the launch plan says. The weekly tag counts go into the proposed scoreboard that the service design describes (§10.2).
- **Reply rule (practice P4):** every answer with an email gets a personal reply within 30 days.

## 10. Acceptance criteria

Each line is written so one test can pass or fail it. "The claims data" means the proposed claims data file from section 6.8.

**Claims and honesty**

1. WHEN a page shows a product claim THEN the site SHALL show beside it one tag, "built", "in progress" or "planned", read from the claims data.
2. WHEN the site is built THEN the build SHALL fail if any claim in the claims data has no tag or no "how to check" text.
3. WHEN the claims ledger is shown THEN the count line SHALL equal the number of rows with each tag.
4. WHEN the site is built THEN the build SHALL fail if any page text contains a phrase on the never-say list in [`positioning.md`](positioning.md) §6, or "first", "only" or "nobody" used about FAUNA's place in the market. (A word list checked by a script, with an allow-list for harmless uses such as "macOS only today".)
5. WHEN the demo block is shown AND no recording file with a provenance line exists THEN the site SHALL show the "recording goes here" line and no terminal content.
6. WHEN the demo block shows a transcript THEN it SHALL show the recording date, the FAUNA version and the commit beside it.
7. WHEN the repository has no LICENSE file THEN the site SHALL NOT show a licence name in the hero or the structured data.
8. WHEN the "Others doing this" block is shown THEN it SHALL name humemory and Cuba-Memorys, each with a link.

**Install and states**

9. WHEN the site is in the "before release" state THEN no page SHALL show an install command, and the hero SHALL show the planned date and the question.
10. WHEN the site is in the "after release" state THEN the home page SHALL show the install command as selectable text, a copy button, and the words "macOS only today" within the same block.
11. WHEN a visitor presses the copy button THEN the site SHALL place the exact command on the clipboard and show "Copied" as text.
12. WHEN JavaScript is turned off THEN every page SHALL still show all text, the command, the transcript and a working form.

**Waitlist**

13. WHEN a visitor sends the form with an answer and no email THEN the site SHALL store one row and show the thank-you message.
14. WHEN a visitor sends the form with an empty answer THEN the site SHALL store nothing and show an error next to the answer field.
15. WHEN a row is stored THEN it SHALL contain only the fields in section 9.2, and no IP address or browser details.
16. WHEN the hidden honeypot field is filled THEN the site SHALL store nothing and still show the thank-you message.
17. WHEN the form is shown THEN the consent text of section 9.3 SHALL be visible above the button without any click.
18. WHEN the Light Harness form is sent without an email THEN the site SHALL store nothing and show an error next to the email field.

**Design, access, speed**

19. WHEN any page is tested with axe in light and in dark mode THEN there SHALL be zero violations.
20. WHEN the visitor's system asks for reduced motion THEN no element SHALL animate.
21. WHEN the home page is tested with Lighthouse on its phone setting THEN the scores SHALL meet section 8.5.
22. WHEN the home page loads and nothing is clicked THEN the terminal recording player SHALL NOT be downloaded.
23. WHEN a page is viewed at 360 pixels wide THEN the page SHALL NOT scroll sideways.
24. WHEN a page loads THEN it SHALL request no file from any other domain, except the host's analytics script if owner decision 10 allows it.

**Findability**

25. WHEN `/llms.txt` is requested THEN the site SHALL return plain text that lists each claim with the same tag as the claims data.
26. WHEN any page is requested with `.md` at the end THEN the site SHALL return its Markdown copy.
27. WHEN a page is shared THEN it SHALL have a title, type, address and a 1200 by 630 image with alt text in its link-preview tags.
28. WHEN the site is built THEN the link checker SHALL find no broken internal link.

**Struck text**

29. WHEN a field note shows a struck phrase THEN the sentence around it SHALL state the correction in plain text, so the page reads correctly with all formatting removed.

## 11. Build slices

Each slice is one PR that a builder agent can finish alone. The labels W-01 to W-17 are local to this document. They are **not** entries in the project's step register; when a slice is opened, its full ticket (depends on, blocks, research, model, confidence, exact files, must not) is written in the register by whoever holds it, as the project rules require.

**Models.** Sonnet 5.5 builds ordinary slices. Opus 5.5 builds anything that carries a claim or public copy, and signs off the launch switch.

**Skills.** Names are the skills on the owner's machine unless marked new. Every slice also follows `karpathy-guidelines` and `mystandard`.

**Publishing.** No slice publishes anything. A slice ends with a local or preview build. Putting any page on a public address is the owner's go, one item at a time.

| # | Slice | Depends on | Model | Skills to load | Acceptance (section 10) | How to verify | Target |
|---|---|---|---|---|---|---|---|
| W-01 | Scaffold: Astro project in the site folder, colour tokens, fonts, base layout, top bar, footer, theme switch, 404 page, and the build checks | Owner decisions 2 and 5 | Sonnet | `impeccable` (after writing its two context files from sections 5 and 6), `frontend-design`, `baseline-ui`, `better-colors` | 12, 23, 24, 28 | Build passes; html-validate and link check pass; token contrast re-computed by a script | Nov 16 to 17 |
| W-02 | Claims data file, status stamp, claims ledger, the count check and the never-say word check | W-01 | Opus | `impeccable`, `stop-slop` | 1, 2, 3, 4 | Remove a tag and see the build fail; add "the only" to a page and see the build fail | Nov 18 |
| W-03 | Coming-soon home page: hero in the "before release" state, claims ledger, "Not built yet", the question form (front end only) | W-02 | Opus | `impeccable`, `design-taste-frontend`, `copywriting`, `stop-slop` | 1, 9, 12, 17 | Read the page with styles off; compare every sentence to [`positioning.md`](positioning.md) | Nov 19 |
| W-04 | Waitlist function, database table, honeypot, time check, daily cap, the four counters | W-03, owner decision 2 | Sonnet | `webapp-testing`, `security-review` | 13, 14, 15, 16 | Local run with wrangler: send good, empty and honeypot posts; read the table and confirm the columns | Nov 20 |
| W-05 | Privacy page, consent text, colophon skeleton | W-04, owner decision 7 | Opus | `design:ux-copy`, `stop-slop` | 15, 17 | Every sentence on the privacy page matches what W-04 really stores | Nov 21 |
| | **Owner's go:** publish the coming-soon page on the host's free address (or the domain, if bought) | W-01 to W-05 | | | | Preview link checked on a phone | Nov 22 |
| W-06 | Findability: `/llms.txt`, Markdown copies, sitemap, robots file, structured data, social cards | W-02 | Sonnet | `frontend-design` | 25, 26, 27 | Fetch each file locally; validate the structured data; view a card image | Nov 24 to 25 |
| W-07 | "How it works" page, including what is stored and the honest limits | W-02 | Opus | `stop-slop`, `source-verification` | 1, 4 | Every statement traced to [`../intentions-v1.md`](../intentions-v1.md) or a merged ticket, listed in the PR | Nov 26 to 27 |
| W-08 | Field-notes layout, list page, RSS feed, the errata mark | W-01 | Sonnet | `impeccable`, `emil-design-eng` | 19, 29 | Strip formatting from a sample post and read it | Nov 28 |
| W-09 | First field note: "27 corrections to our own research" | W-08 | Opus | `fact-check-workflow`, `source-verification`, `stop-slop` | 4, 29 | Each correction matched to its dated note in the research files; the owner reads it before merge | Nov 30 to Dec 2 |
| W-10 | Plates: find and check the source images, trace to one line style, alt text, finish the colophon | W-01, owner decision 11 | Sonnet | `canvas-design`, `impeccable` | 19 | Each plate's source and rights line recorded in the colophon; species identity checked | Dec 1 to 2 |
| W-11 | Full home page, "after release" state: hero with command box, "How a reminder lives", plates with captions, "Others doing this" (if decision 9 says yes), questions | W-03, W-10, owner decisions 3 and 9 | Opus | `impeccable`, `design-taste-frontend`, `copywriting`, `stop-slop` | 1, 7, 8, 10, 11 | Sentence-by-sentence check against the repository's state on that day | Dec 2 to 4 |
| W-12 | Install page, and serving the install script if that path is chosen | W-11; the service design's install slices; F-51 | Opus | `stop-slop`, `source-verification` | 10, 12 | Run the commands on a clean Mac account exactly as written | Dec 4 to 5 |
| W-13 | Demo block: transcript component and the click-to-load recording player | W-11 | Sonnet | `emil-design-eng`, `design-motion-principles` | 5, 6, 22 | Network panel shows no player download before the click | Dec 5 |
| W-14 | The recording itself: script it, record it once, add it with its provenance line | W-13; F-51 built; a recording tool (owner decision 11) | Opus | `technical-video-script` | 5, 6 | The transcript on the page equals the recording's text, character for character | by Dec 8 |
| W-15 | Light Harness teaser page, built from the teaser spec in the Light Harness repository | W-04, W-05 | Opus | `impeccable`, `stop-slop` | 18, plus the spec's own list | Compare against that repository's constitution, rule 15 | Dec 5 to 6 |
| W-16 | Accessibility and speed pass: axe in both themes, Lighthouse, keyboard, VoiceOver, 200% zoom; fix what fails | All pages | Sonnet | `design:accessibility-review`, `webapp-testing`, `agent-browser` | 19, 20, 21, 23 | The reports are attached to the PR | Dec 7 |
| W-17 | Launch switch: set the "after release" state, re-check every tag against merged tickets, final read | Everything; launch plan gates | Opus | `stop-slop`, `code-review` | 1 to 12 | A second Opus reviewer reads the built pages cold | Dec 8 (freeze) |
| | **Slack:** Dec 9 to 14. Go or no-go on Dec 10, as the launch plan says | | | | | | |

**If time runs short, drop in this order:** W-15 (the launch plan already places Light Harness in January), the recording player (keep the typeset transcript), social cards per page (keep one), the plates other than the jay and the empty frame. Never drop W-02, W-05 or W-17.

**A new skill worth reading (not installed, not used above):** `landing-page-design` in the public repository elayadesign/ai-design-skills (MIT, last pushed 2026-11-01, read from GitHub live on 2026-11-15). It walks an agent through intake, structure, conversion copy and strict visual rules. Read it before installing anything; a third-party skill is instructions that an agent will follow. See owner decision 14.

**Skills that are out of date on the owner's machine:** `impeccable` (local copy from 2026-05-29; upstream released 4.9.1 on 2026-11-14) and `design-taste-frontend` (local copy from 2026-05-29; upstream v2.5.1, 2026-11-07). Updating them is also decision 14.

## 12. Risks, and what makes us stop or simplify

| Risk | Sign | Response |
|---|---|---|
| The adapter (F-51) is not built by Dec 8 | Gate 1 of the launch plan fails | The site stays in the "before release" state. No install command, no demo. This is why the state switch exists |
| The site promises more than the repository holds | A tag says "built" for something unmerged | The build checks in W-02. W-17 re-checks by hand. If in doubt, the tag goes down a level |
| The demo does not match the storyboard (for example, the hidden-until-adopted step makes it long) | The first real recording | Change the copy to fit the recording. Shorten by showing fewer steps, never by editing output |
| The design reads as an AI template | A cold reader says "cream, serif, notebook" within a second | Follow the four changes in section 6.1. One design critique by a second model before W-11 merges |
| Plate rights are unclear | A scan's rights line is missing or says "in copyright" | Fall back to hand-drawn outlines. Do not ship an image whose rights we cannot show |
| Form spam | More than a handful of junk rows a day | Turn on Turnstile. If still bad, replace the text box with a link to a GitHub Discussion |
| A secret or personal detail arrives in an answer | Someone pastes a key or a client name | The owner deletes the row. The form text says "one sentence" and "no secrets, please" if this happens twice |
| Free-plan limits on a busy day | Function calls near 100,000 in a day | Static pages keep working (they are not limited). The counters can be switched off; the form keeps its daily cap |
| The name is confused with the old Fauna database | Search results or a comment | The title format and the footer line in section 8.7. A rename is owner decision 13 |
| The owner runs out of hours | Slices slip past Nov 28 | Ship the coming-soon page plus the claims ledger and the how-it-works page as the whole site. That is still an honest site |
| Launch is called off on Dec 10 | The owner chooses launch-plan option (b) | Keep the coming-soon page up with the field notes and the question. It still recruits interviewees |

**Stop conditions for the site work itself:** stop and ask the owner if (a) any slice needs a paid item, (b) a claim cannot be traced to a repository document, or (c) the host's terms turn out to forbid this use.

## 13. Open owner decisions

**Decided 2026-11-15 (22:48 IST), recorded in [`launch-plan.md`](launch-plan.md) §10:** the name stays FAUNA and everything public is published as `fauna-memory`, never the bare name `fauna` (a trademark look is still owed); whether to launch is decided on 2026-12-10. **Update 2026-11-15 (23:33 IST): the trademark look found live registrations for FAUNA in software ([`../audits/2026-11-15-trademark-look.md`](../audits/2026-11-15-trademark-look.md)); the name is reopened, and no page in this document is published until the public name is settled.** **Settled 2026-11-15 (23:56 IST): the public name is Fieldjay ([`launch-plan.md`](launch-plan.md) §10, decision 8). Read Fieldjay wherever this document shows FAUNA in text a visitor sees; the footer line about the Fauna database is no longer needed.** The rows below on those points are kept as written for the record.

Each has a recommendation. Nothing here has been done.

| # | Decision | Recommendation |
|---|---|---|
| 1 | **Domain name and purchase** (a paid item) | Buy one domain before the coming-soon page is announced, because the install command and every post will carry the address, and changing it later breaks them. **Availability and price were not checked,** on purpose: the brief forbids sending project details in web requests, and a domain search is one. The owner checks and buys. If the answer is "not now", launch on the host's free address and accept that the address will change |
| 2 | **Hosting account** | Create a free Cloudflare account in the owner's name and connect the repository. This is a cloud service, so it needs the owner's explicit go under the project's own rules |
| 3 | **The install command and how v0.1 is distributed** | Follow [`service-design.md`](service-design.md) §4.2: the install script first, from-source second, the plugin only if its spike passes. The site shows no command until one has been run on a clean Mac |
| 4 | **Repository goes public; LICENSE file; the README rule** | As the launch plan says: public on Dec 14 after its gate 7. Add the Apache-2.0 LICENSE file before any page names the licence |
| 5 | **Where the site code lives** | A `site/` folder in the FAUNA repository, so claims and proof change together. Alternative: a separate repository |
| 6 | **Any paid item** | None is needed except the domain. No paid fonts, images, tools or plans. If a slice finds it needs one, it stops and asks |
| 7 | **Contact address, who is named as responsible for the data, and how long answers are kept** | A new address used only for the project, not a personal one. 12 months, deletion within 7 days of a request. The owner checks the legal side; this document gives no legal view |
| 8 | **When the Light Harness teaser is published** | Build it in W-15 but publish it in mid-January, as the launch plan's third spike. [`positioning.md`](positioning.md) §1 says it "gets a teaser page"; it does not say when |
| 9 | **Whether the "Others doing this" block ships** | Yes. Someone will ask in the launch thread, and saying it ourselves first is the honest version. It must name humemory and Cuba-Memorys and claim nothing we have not run |
| 10 | **Page-view counting and AI crawlers** | Turn on Cloudflare Web Analytics (cookieless) and say so on the privacy page. Allow AI search and assistant crawlers; allow training crawlers too unless the owner objects |
| 11 | **Plates and the recording** | Public-domain plates, traced; hand-drawn outlines as the fallback; AI-generated images only with a visible credit. Installing a recording tool (asciinema; none is installed today) needs the owner's go |
| 12 | **The three numbers in section 1** | Waitlist 40 and 120; install-command copies 150 and 500; stars 300 and 1,000 to match the launch plan. My own view is that 100 and 300 stars is the honest floor for a first launch with no audience; the owner picks one set and both documents use it |
| 13 | **The name** | The service design asks for a trademark look before launch (its decision 4). Until then: "FAUNA: memory for AI agents" in titles and the "not related" line in the footer. Publish no package under the bare name |
| 14 | **Skills** | Update `impeccable` and `design-taste-frontend` before W-01. Read `landing-page-design` (new) and install it only if it adds something the others lack |
| 15 | **Two small gaps in [`positioning.md`](positioning.md)** (raised here, not changed there) | (a) §4's table has six rows, but §9 names two more differences the site should show: "state can be rebuilt from the log" and "the research corrections are published". Add them to §4 so the site's ledger mirrors one table. (b) §1 says "no cloud"; the site should say "FAUNA adds no cloud service", because the coding agent itself still talks to its provider |

## Checks run on this document

Run on 2026-11-15 at about 22:50 IST, by a script, on this file and on the Light Harness teaser spec. Nothing else was checked.

- **Local links:** all 9 relative links in this file and all 4 in the teaser spec point to files that exist.
- **Backticked paths:** every backticked path that is not a link target is a proposed site address or site file, covered by the note at the top.
- **Colour contrast:** the ratios in section 6.3 were re-computed from the hex values with the WCAG formula and match the table.
- **Restricted words:** "brain-inspired", "neuro", "AGI", "compliant", "certified", "GDPR-ready", "production-ready", "nobody" and "the only" appear in this file only inside rules that forbid them, in one description of a rival's page, or in harmless uses ("never the only sign"). "The part everyone else skips" does not appear.
- **Ledger count:** the count line in block 4 (5 built, 2 in progress, 1 planned) was counted by hand against its eight rows.

**Not checked:** domain availability and price; search volume for the terms in section 8.7; the species and rights line of the Audubon plate; which Cloudflare product is recommended for new projects; font file sizes; lines 104 to 214 of the market audit; any of the performance targets (there is no site to measure). No external link in this file was re-fetched after it was first read.
