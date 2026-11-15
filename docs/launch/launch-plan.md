# FAUNA launch plan: 2026-11-16 to 2027-01-15

Status: proposed, 2026-11-15. Written by the main session for the owner's review. It follows [`positioning.md`](positioning.md) and sits beside the website PRD and the service design in this folder. Every outside action here (publishing, posting, making the repository public, buying anything) needs the owner's go, one item at a time. The plan works at $0.

## 0. Read first: the market recheck of 2026-11-15

The project's own kill criterion K5 is triggered, and two small open-source projects already ship cue-fired reminders for coding agents. Details and sources are in [`positioning.md`](positioning.md) §9. By the rule the owner wrote in [`../../TRIAGE.md`](../../TRIAGE.md), that means the reminder feature is no longer proof of an unserved market, and the business case needs a fresh look before money or reputation is spent on go-to-market.

This plan is therefore built in two parts:

- **Weeks 1 to 3 are worth doing whatever the owner decides.** Finish the adapter, use it daily, run the ten interviews, measure misses. They produce the evidence the fresh look needs.
- **The public launch (week 4 and after) is a separate owner decision**, taken at the go or no-go on 2026-12-10 with that evidence in hand. A launch can still be worth it as an open-source release with honest claims; it should not be sold as a new category.

## 1. What this plan can and cannot do

Nobody can promise a launch will take off. What we can do is take several good shots, each one cheap, and make sure a person who clicks finds something they can run in two minutes.

The base rates, so the targets below stay honest:

- Across 48,442 Show HN posts in the year to 2026-11-07, 2.9% reached 50 points. Day and hour changed that only a little (Sunday 3.3%, Wednesday 2.7%). Source: [thegrowthlist.co](https://thegrowthlist.co/launch/best-time-to-post-on-hacker-news), read 2026-11-15, search-index copy dated 2026-11-10.
- A second count of 4,336 Show HN posts with at least 5 points (May to November 2026) found a median of 8 points; 15.8% reached 50. Source: [nicheloom.com](https://nicheloom.com/blog/show-hn-statistics-2026-points-weekday-title), read 2026-11-15, search-index copy dated 2026-11-15.
- One small open-source tool for command-line agents, with no budget and no audience, went from 5 to 320 GitHub stars in a week; other people porting it to more agents did much of the spreading. Source: [dev.to/fujibee](https://dev.to/fujibee/lessons-from-open-sourcing-a-cli-agent-messaging-layer-320-stars-in-a-week-1b75), read 2026-11-15, search-index copy dated 2026-10-25. This is one maker's own account.

So: most single posts fail. The plan is three separate spikes over eight weeks, not one big day.

## 2. The four stories we tell

Each is true today or will be true at launch, and each has something a reader can check.

| # | Story | The one line | What the reader can check |
|---|---|---|---|
| A | The problem | "Your agent forgets what it promised." | A 60-second recording: a reminder is set in one session and fires in the next |
| B | The odd choice | "Memory that never calls a model." (True against the large products; two small projects also avoid it, so never say "the only".) | The engine source: no model or embedding call on any path (PRD NFR-2) |
| C | The honesty | "We audited our own research and published every correction." | The field-notes post listing each correction with its source |
| D | The trust rule | "The model cannot close its own reminders, and the install adds exactly one hook you can read." | The hook file and the refusal test |

Story D matters more than it looks. In November 2026 a vendor's plugin was reported to have installed itself into coding agents without a clear ask, and "how we connect to your agent" became a selling point for its rivals. Source: [taogang.medium.com](https://taogang.medium.com/postman-quietly-installed-plugins-into-claude-code-and-codex-who-guards-the-door-6334f656d6f7), read 2026-11-15, search-index copy dated 2026-11-13; one writer's account, medium confidence. FAUNA's install should be a command the user runs, that prints what it will add before it adds it.

## 3. Gates: launch only if all of these are true

Checked on **Thursday 2026-12-10** (go or no-go). If any gate fails, the launch moves to **Tuesday 2027-01-12**; we do not launch a half-working tool into the holiday week.

1. Tickets F-51.1 to F-51.10 in [`../steps.md`](../steps.md) are built and merged, each with its review.
2. The owner has used FAUNA in his own Claude Code sessions for at least 14 days, and we have the counts: reminders created, fired, missed (should have fired and did not), closed, ignored.
3. Three people who are not the owner installed it on their own machines from the written instructions, with no help, in under five minutes each.
4. Uninstall and "delete my data" work and are documented.
5. The redaction step for secrets in tool output (F-51.3) is in, and its limits are stated on the site and in the README.
6. The first binary ships with the third-party notice for the word list (memo O-011).
7. The repository has a README written for strangers (the project rule holds it back until the product works; this gate is that moment), and nothing in it claims an unbuilt feature.
8. The owner has said go to: repository public, site live, each launch post.

## 4. Week by week

Dates are 2026. "Site" items follow the website PRD; "service" items follow the service design.

| Week | Build | Proof and people | Content |
|---|---|---|---|
| 1: Nov 16–22 | F-51.1 to F-51.5 | Start the owner's daily use as soon as the hook works. List 15 people to interview (agent builders, and companies whose agents promise callbacks or follow-ups). | Site step 1: a coming-soon page with the one-question waitlist. Three short build-in-public posts. |
| 2: Nov 23–29 | F-51.6 to F-51.10. Package as a Claude Code plugin so install is one command. | Interviews 1 to 5. Record what each person's agent forgets. | Draft field notes no. 1 (the research corrections). Record a rough terminal demo. |
| 3: Nov 30–Dec 6 | Fix what daily use breaks. Install and uninstall paths. | Three outside installers (gate 3). Interviews 6 to 10. Write up the interview count against TRIAGE kill criteria K1 and K6. | Full site. Final 60-second demo. Draft the launch posts. |
| 4: Dec 7–14 | Freeze on Dec 8. Release v0.1.0 binaries. | Go or no-go on Dec 10. | README for strangers. Social card. Schedule nothing automatically; the owner posts by hand. |
| Launch: Tue Dec 15 | Stay available all day | Answer every comment and issue | See §5 |
| Dec 16–31 | Fix launch-day bugs within a day | Thank-you notes to anyone who filed an issue | Post "what broke on launch day and what we fixed" |
| Jan 1–15 | Second agent supported (see §6, spike 2) | Offer the design-partner programme to waitlist answers that fit | Field notes no. 2. Light Harness teaser goes up (spike 3) |

## 5. Launch day, in order (Tuesday 2026-12-15)

Times in IST. The owner posts each item himself.

1. **13:31 IST (12:01 AM Pacific): Product Hunt.** Launches there go live at 12:01 AM Pacific, the site is free for makers, and makers are told to post their own product. Source: [Product Hunt launch guide](https://help.producthunt.com/en/articles/17350772-launch-guide), read 2026-11-15, search-index copy dated 2026-10-24. Optional: skip it if the day is too full; Hacker News and the Claude Code communities matter more for a command-line tool.
2. **About 21:30 IST (noon Eastern): Show HN.** Title form: `Show HN: Fieldjay – reminders for coding agents that fire without a model call (Rust, SQLite)`. The link goes to the repository, not the site. The first comment, by the owner, says in plain words what it does, what it does not do yet, and how it was tested.
3. **Right after: the Claude Code communities** (r/ClaudeCode, r/ClaudeAI, the relevant Discord channels). Each community's self-promotion rule is read on the day before posting; if a rule says no, we do not post there.
4. **X and LinkedIn:** the 60-second demo, story A in the first line, the install command in the second.
5. **Late evening:** open pull requests to the curated lists where the tool fits (lists of Claude Code plugins and of agent memory tools). One maker reported a five-minute pull request to a curated list worked better than directory sites. Source: [indiehackers.com](https://indiehackers.com/post/launched-a-dev-utility-suite-got-my-first-pr-merged-into-a-1-6k-star-awesome-list-and-learned-my-free-tools-pitch-wasn-t-the-actual-hook-TXsMPO6FIyBDji5cGqWl), read 2026-11-15, search-index copy dated 2026-10-14.

Rules for the day, from Hacker News itself ([Show HN guidelines](https://news.ycombinator.com/showhn.html), read live 2026-11-15):

- A Show HN must be something people can run. A landing page or a sign-up page is not allowed. That is why gate 1 and gate 3 come before the date.
- No barriers such as a sign-up or an email before trying it.
- Do not ask friends to upvote or comment. We never do this, anywhere.
- The maker must be around to answer.

## 6. Three spikes, not one

| Spike | When | What is new | Why someone shares it |
|---|---|---|---|
| 1. The launch | Dec 15 | FAUNA v0.1 for Claude Code | Story A and B, a tool that runs in two minutes |
| 2. The second agent | early January | The same reminders in one more coding agent (which one is the owner's choice; pick by where waitlist answers come from) | "It works in mine now"; invites others to add their agent |
| 3. The operator | mid January | Light Harness teaser and waitlist, with FAUNA as its memory | A bigger idea, shown honestly as "documents, no code yet" |

Between spikes, one post a week from the field notes: a real number from daily use, a correction, a thing that broke.

## 7. Zero-budget ideas that make people talk

Ordered by value for effort. Each is optional; none is a gate.

1. **Publish the miss list.** Every reminder that should have fired and did not during the owner's two weeks goes on a public page with the reason. Nobody else in this market publishes their failures.
2. **A "when not to use FAUNA" page** that sends people to other tools for the jobs FAUNA does not do (similar-text search over chat history, for example). It reads as confidence, and it gets linked.
3. **Reminders visible inside the agent's own interface.** Claude Code added a way for plugins to change its interface in autumn 2026 ("mods"). A small band saying "2 reminders due" would make the product visible in every screenshot. Not checked against the current plugin documentation yet; treat as an idea until someone reads it. Plugins can contain skills, agents, hooks and MCP servers, and install with `/plugin install <name> --marketplace <owner>/<repo>`. Source: [code.claude.com/docs/en/discover-plugins](https://code.claude.com/docs/en/discover-plugins), read live 2026-11-15.
4. **The waitlist answers as content.** With permission, the best "what does your agent forget?" answers become a page. People share their own pain.
5. **Try the matcher in the browser.** The word-matching rule compiled to run in a web page, so a visitor types a reminder and an event and sees whether it fires, before installing anything. This costs build time; do it only if weeks 1 to 3 run early.

## 8. Targets (owner decides; these are aims, not forecasts)

| Measure | Day 7 | Day 30 | How it is counted |
|---|---|---|---|
| GitHub stars | 300 | 1,000 | GitHub |
| Installs that fired a first reminder | not counted remotely | not counted remotely | FAUNA has no telemetry; we count issues, discussions, and replies instead |
| Waitlist answers | 40 | 120 | The form |
| Buyer interviews done | 10 (by Dec 6) | 10 | The owner's notes, written into TRIAGE |
| Design-partner conversations | 2 | 5 | The owner's notes |
| Outside pull requests | 1 | 5 | GitHub |

If day 30 shows under 150 stars and no interview names forgotten follow-ups as a top-three pain, that is evidence for TRIAGE kill criterion K6, and the next step is the owner's decision, not more launch posts.

## 9. Risks

| Risk | Response |
|---|---|
| F-51 is not finished by Dec 8 | Move to Jan 12 (gate rule in §3). Use the extra weeks for daily use and interviews. |
| The launch post gets no attention (the likely case for any single post) | Spikes 2 and 3; weekly field notes. Do not repost the same thing. |
| "It is just word matching" criticism | Say so first. Show the miss list and the plan for misses. The claim is "no model call and you can audit every fire", not "smart". |
| A large company ships event-cued follow-ups before us (TRIAGE K5) | **This has happened** (see §0). Lead with stories C and D and the miss list: trust and proof, not novelty. Never claim a gap. |
| Someone asks "how is this different from humemory or Cuba-Memorys?" | Answer plainly, with a comparison the owner has actually run, or say "we have not compared yet". Do not disparage a project we have not tried. |
| A secret is stored from tool output | Gate 5. State the limit plainly. Ship the delete command at launch. |
| Mid-December attention is thin | The no-go date and the January spikes cover it. |
| The name collides with an existing product | The package name `fauna` on npm and crates.io and `fauna-shell` in Homebrew belong to the Fauna database (checked live 2026-11-15: `npm view fauna`, `cargo search fauna`, `brew info fauna-shell`). A data product with the same name invites confusion and a possible trademark complaint. Decided 2026-11-15 (§10, decision 8): keep FAUNA, publish as `fauna-memory`, never under the bare name; a trademark look is still owed before any public post, because a rename after launch throws away the launch. **Update 2026-11-15 (23:33 IST): the look was done and found two live United States registrations for FAUNA owned by Fauna, Inc., covering database software and online data-storage software services ([`../audits/2026-11-15-trademark-look.md`](../audits/2026-11-15-trademark-look.md)). Nothing goes public under this name until the owner settles it.** **Settled 2026-11-15 (23:56 IST): the public name is Fieldjay (§10, decision 8).** |
| The first run is slow to reward | [`service-design.md`](service-design.md) §5.2 counts seven steps to a first reminder, and a fired reminder shows only at the next session start. A visitor from a launch post gives a tool about two minutes. Owner decision 9 below. |
| The owner runs out of hours | Drop Product Hunt first, then idea 5, then idea 3. Never drop the gates. |

## 10. Owner decisions

**Decided by the owner on 2026-11-15 (22:48 IST).** His words: "go with ur recomment, u decide the name, lets do the rule stuff".

- **Decision 0 (launch at all): option (c).** Build the adapter, use it daily for 14 days, run the interviews, and decide on 2026-12-10 with those numbers. The fallback date stays 2027-01-12. The interviews still need the owner to approve the panel and the kill thresholds before the first one, because that is what R-1 in [`../research.md`](../research.md) requires to reopen.
- **Decision 8 (the name): delegated to the main session, which decided: keep the name FAUNA, and publish everything under `fauna-memory`.** Reasons, checked live on 2026-11-15: the Fauna database service ended on 2025-05-30 ([announcement](https://fauna.evanweaver.com/the-future-of-fauna), search-index copy dated 2026-10-26; [InfoQ](https://infoq.com/news/2025/03/fauna-shuts-down), search-index copy dated 2026-11-14), and its npm package was last changed on 2025-02-05 (`npm view fauna time.modified`). The names `fauna-memory` on npm and PyPI are free (`npm view`, `pip index versions`), and `cargo search fauna-memory` returned nothing. The whole design (field notebook, plates, one species per feature) rests on the name, and the repository is already called `fauna-memory`. Rules that follow: never publish a package, program, or plugin under the bare name `fauna`; write "FAUNA memory" on first mention in every public page and post; search for a domain on `fauna-memory`, not `fauna`. **Still the owner's to do:** a trademark look before the first public post. This plan gives no legal view, and a shut-down service can still hold a live trademark. If that look says no, the name changes before launch, not after.
  - **Reopened 2026-11-15 (23:33 IST), after the owner asked for the trademark look.** The look found two live United States registrations for the word FAUNA, both owned by Fauna, Inc.: number 4645662 (database software, renewed for ten years on 2025-04-12) and number 6890143 (online software services that include "storing, saving, updating, and syncing data" and database management). Details and sources are in [`../audits/2026-11-15-trademark-look.md`](../audits/2026-11-15-trademark-look.md). The reason given above (the service shut down) does not answer a live registration, and the suffix `-memory` does not change the registered word. So the decision above is withdrawn for public use: **nothing is published under the name FAUNA until the owner chooses a new public name or a trademark lawyer clears this one.** The private repository and the code keep the name. This is a records search, not a legal view.
  - **Decided 2026-11-15 (23:56 IST): the public name is Fieldjay.** The owner answered the trademark finding with "do what u feel right", and the main session chose the name after screening the candidates (table and limits in [`../audits/2026-11-15-trademark-look.md`](../audits/2026-11-15-trademark-look.md)). Fieldjay is a field notebook plus the western scrub jay, the species on the reminders plate. It is free on npm, PyPI, crates.io, and Homebrew, and no product, company, or trademark record of that name was found. Rules that follow: every public string (site, posts, repository name, package, program, plugin, folder) says Fieldjay and none contains "fauna"; FAUNA stays as the internal name of this repository, the code, and these documents. **Still owed:** (1) the owner types FIELDJAY into the official United States and Indian trademark searches by hand before the first public post, because this screen is not a clearance; (2) the F-51 tickets in [`../steps.md`](../steps.md) name the program `fauna-coding` and the folder `~/.fauna` (first built in F-51.4), and those names need a ticket-edit pull request before F-51.4 is built (proposed: `fieldjay` and `~/.fieldjay`); F-51.1 to F-51.3 are not affected (**done 2026-11-16:** the tickets now say `fieldjay-coding`, `~/.fieldjay`, and MCP server `fieldjay`; the program keeps `-coding` so that F-51.8b's rule for skipping its own shell commands stays narrow; the list of changes is at the head of the F-51 tickets in [`../steps.md`](../steps.md)); (3) a domain, if any, is the owner's spend decision.
- **Decision 10 (when to stop): accepted.** Eight weeks after launch, fewer than 3 outside weekly users and no design partner willing to pay ends the business track. FAUNA then stays the owner's own tool and Light Harness's memory.

Everything below that is not listed above is still open.

0. **Launch as a product at all, after K5.** Options: (a) open-source release with honest claims on the date below; (b) keep it as the owner's own tool and Light Harness's memory, with no launch; (c) decide on 2026-12-10 with the interview and daily-use numbers. Recommended: (c).
1. Launch date: 2026-12-15 with the 2027-01-12 fallback. Recommended: yes, if 0 is (a) or (c).
1b. Run the public PM-Bench test for reminder memory and publish the full setup. Recommended: yes, before launch, if it costs no paid model calls; otherwise it needs a spend approval.
2. Make the repository public at launch. Recommended: yes, on Dec 14, after gate 7.
3. Product Hunt on the same day or later. Recommended: later, as part of spike 2, so launch day stays simple.
4. Which second agent to support in January. Recommended: decide from waitlist answers.
5. Who to interview and approach as design partners. One thing to check first: if any of them are customers of the owner's employer, read the employment agreement and ask before pitching a side project to them. Recommended: start with people outside that group.
6. The targets in §8.
7. Any paid item (domain, anything else): none is needed for this plan; the website PRD lists the domain as its own decision.
8. **The name.** Keep FAUNA and publish packages under a longer name, or rename before launch. Have a trademark look done first (this plan gives no legal view). Recommended: decide by 2026-11-22, before the coming-soon page goes up.
9. **A faster first run.** Add a command the owner types to create a trusted reminder that is visible at once, cutting the first run from seven steps to four ([`service-design.md`](service-design.md) §13). Recommended: yes; it also makes the 60-second demo honest.
10. **When to stop.** [`service-design.md`](service-design.md) §0 proposes: eight weeks after launch, fewer than 3 outside weekly users and no design partner willing to pay ends the business track, and FAUNA stays the owner's tool and Light Harness's memory. Recommended: accept it now, before the numbers exist.
