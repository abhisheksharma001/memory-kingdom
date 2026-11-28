# FAUNA service design (how FAUNA is delivered and supported after launch)

Status: proposed, 2026-11-15 (22:10 IST reference time for every "as of" below). Written for the owner's review. It builds on [`positioning.md`](positioning.md) and changes nothing in [`../../PRD.md`](../../PRD.md). Every price, name, and outside action is marked **owner decides**. Nothing here has been published, committed, or sent to anyone.

A "service design" is the plan for everything around the product: how a person finds it, installs it, gets help, upgrades, leaves, and (one day) pays. n8n analogy: the engine is the workflow; the service is the template page, the import button, the error messages, the community forum, and the paid plan.

How to read the sources: **live** means the page or API was fetched from its source on 2026-11-15. **Index copy** means a search-index copy was read, with the date the index took it. Program names, commands, and file locations for FAUNA come from the F-51 tickets in [`../steps.md`](../steps.md) and are **proposed** until those tickets are built.

---

## 0. What the market recheck changes

A market audit was finished by the main session on 2026-11-15 (22:17 IST), after [`positioning.md`](positioning.md) was written. Its file is [`../audits/2026-11-15-market-audit.md`](../audits/2026-11-15-market-audit.md). This document follows it. The points that change the service:

| What the audit found (its sources, checked live that day) | What it changes here |
|---|---|
| **Kill criterion K5 in [`../../TRIAGE.md`](../../TRIAGE.md) is triggered.** Google's Gemini Tasks run when an email matches a Gmail filter or a news topic changes. ChatGPT team tasks run on Gmail or Slack events. Both are platform-native follow-up layers | By the project's own rule, the reminder beachhead is no longer evidence of an unserved market, and the standalone business needs a fresh triage. This document does **not** assume a market. It designs the cheapest way to find out if there is one |
| **Small open-source projects already ship cue-fired reminders for coding agents without a required model call**: humemory (npm, MIT, a Claude Code session-start hook, 0 GitHub stars) and Cuba-Memorys (Rust, Apache-2.0, MCP, 30 stars) | FAUNA cannot say "the only one" or "the first". The site and the README say what FAUNA does and how it was tested, and nothing about being alone. Both projects are tiny, so the open question is not "does it exist" but "does anyone want it enough to keep using it" |
| **Signed erasure certificates exist in small open-source projects** (inspeximus, Lethe Delete, SuperLocalMemory) | A "compliance pack" is not a free moat. It stays last on the ladder and is built only against a named buyer's written requirement (section 7) |
| **Mem0 now lists only Free and Custom plans.** Re-checked live for this document: correct (section 2.1) | The old "$249 a month" anchor in TRIAGE is gone. Price anchors in section 7 come only from pages read on 2026-11-15 |
| The buyer interviews are still 0 of 10, and R-1 was parked by the owner on 2026-11-15 ([`../research.md`](../research.md)) | Nothing paid is built until interviews and design partners produce a measured signal. Reopening R-1 is owner decision 1 in section 13 |
| The repository has **no LICENSE file** and **no install path**: the [`../../engine/`](../../engine/) folder is a library only; the program and the hook are tickets F-51.4 and F-51.5, not built | Both are on the must-exist list in section 12. Checked for this document: no licence, notice, or readme file at the repository root; no GitHub workflows folder; the GitHub repository is private |

**So the first job of the service is learning, not selling.** In order:

1. Give the tool away and watch whether strangers get to a first reminder and come back (section 1's measure, and the habit signal in section 3).
2. Run the reminder ledger by hand for two design partners (section 8).
3. Hold the ten buyer interviews inside that same work (section 8.6).
4. Build a paid step only when its named signal is measured (section 7).

**What would make the owner stop or narrow, said plainly** (details in section 11):

- **Stop the business track, keep the tool as a personal and Light Harness utility** if, eight weeks after launch, fewer than 3 people outside the owner's circle are still using it weekly (by their own word) **and** neither design partner says they would pay the price named up front.
- **Stop the business track** if the interviews hit TRIAGE kill criterion K1 (4 or more of 10 say platform memory covers their next 12 months) or K6 (6 or more of 10 rank forgotten follow-ups below their top three pains). The owner sets the final thresholds before the first interview, so results cannot move them.
- **Narrow to "library only, no paid plan"** if people use it but nobody asks for team or compliance features in the first 12 weeks.
- **Stop distributing** on any confirmed data-loss or trust-boundary bug until it is fixed (PRD §12: a major isolation or authority flaw never ships).

---

## 1. The service in one paragraph, and the one measure that matters first

FAUNA v0.1 is delivered as one program a developer installs on their own Mac with one command, wired into Claude Code with one more, and supported by one person through public GitHub pages. There is no account, no cloud, no model call, and no telemetry (telemetry = a program quietly sending usage data home). The free tool is the whole product at launch. Its first job is to learn cheaply whether anyone wants this (section 0). Money comes later, only against a measured signal, and only from work that is worth paying for: first by doing the integration by hand for two teams (design partners), then a team server and a compliance pack if demand shows up. One person with a day job must be able to run all of it in about six hours a week.

**The one measure: minutes from landing on the site to the first reminder shown as due.** Target: 5 minutes or less for the middle (median) person, on a Mac that already has Claude Code.

Why this one: every competitor in section 2 gets a new user to a first result with one or two commands. If FAUNA takes twenty minutes, nothing else in this document matters.

How it is measured without spying on anyone:

| Method | What it gives | Cost |
|---|---|---|
| Stopwatch run by the owner on a clean Mac user account, before launch and before every release | The best-case number, and a check that the written steps still work | 15 minutes per release |
| Five watched first runs before launch (a volunteer shares their screen and follows the site; the owner says nothing and times it) | The real number, and where people get stuck | About 3 hours once |
| A local "doctor" printout (proposed command, section 4.6) that shows install time, first reminder time, and first due time from the user's own file. Nothing is sent. A user may paste it into an issue if they choose | Self-reported numbers from real users | One small build step |
| Public counts GitHub already keeps: release downloads, repository views and clones | Whether anyone is arriving at all | $0, nothing added to the product |

One honest limit on the measure. In the v0.1 design a reminder that fires is shown at the *next* session start, not in the middle of a session ([`../intentions-v1.md`](../intentions-v1.md) §11). So "first reminder shown as due" needs the user to start a new session or clear the current one. The onboarding in section 5 is written around that.

---

## 2. What the research found

### 2.1 How the leading agent-memory products are delivered (as of 2026-11-15)

Prices and limits below come only from each product's own page, fetched live on 2026-11-15, unless a cell says otherwise. Stars, licences, and release dates come from the GitHub API (`gh api`, live, same day). Install commands come from each project's README through the GitHub API (live, same day). "Not on the page read" means the page did not say; it does not mean the answer is no.

| Product | Free | Paid tiers and what is metered | Self-host or cloud; licence | Install path | Support | Enterprise items | Open-core line (free vs paid) |
|---|---|---|---|---|---|---|---|
| **Mem0** ([pricing](https://mem0.ai/pricing), live) | 10,000 adds and 1,000 retrievals a month for 30 days with model calls paid by Mem0; then 50,000 adds and 10,000 retrievals a month with your own model key | Only "Custom" is listed. Metered by add and retrieval requests; usage billing past the limits with a monthly cap the user sets | Both. Library Apache-2.0, 69,009 stars | `pip install mem0ai` or `npm install mem0ai`; self-hosted server with `docker compose up -d`; README says an agent can get an API key "in under five seconds" | Free: "Community support" (Discord in README). Custom: "Private Slack + SLA" | Custom: SSO, audit logs, SLA, on-prem deployment. SOC 2 and HIPAA not on the page read | Library and server are open. Graph memory, user profiles, consolidation ("Dream"), analytics, SSO, audit logs sit in Custom |
| **Zep / Graphiti** ([pricing](https://www.getzep.com/pricing/), live) | 10,000 credits a month, 2 projects, lower priority | Flex "$125/ month" with 50,000 credits, then $25 per 10,000. 1 credit per Episode up to 350 bytes. Retrieval, storage, and users are unmetered | Zep is cloud (or inside your own cloud on Enterprise). Graphiti library Apache-2.0, 32,822 stars | `pip install graphiti-core` plus a graph database (the README starts one with `docker run`) | Not on the page read | SOC 2 Type II, HIPAA BAA "with the Enterprise plan", your own encryption keys, your own cloud | The graph library is open. The managed service, speed, and compliance papers are paid |
| **Supermemory** ([pricing](https://supermemory.ai/pricing), live) | $0 with $5 of credits a month | Pro $19, Max $100, Scale $399 a month, Enterprise custom. Metered by tokens and searches through credits | Cloud; a free local binary "for up to 10,000 stored documents ... not open source"; own cloud on Scale and Enterprise. Repository MIT, 31,629 stars; "The memory engine is not open source" | `curl -fsSL https://supermemory.ai/install \| bash` or `npx supermemory local` | Pro: "Priority support". Scale: "Dedicated support". Enterprise: "Priority Slack channel", "Forward-deployed engineer". Discord in README | Scale: "SOC 2 · HIPAA BAA · self-hosted option". Enterprise: SSO, "Uptime SLA", air-gapped | SDKs, plugins, MCP server are open. The engine itself is closed, free only as a capped local binary |
| **Letta** ([pricing](https://docs.letta.com/pricing), live) | $0: 3 stateful agents, 5 MiB per memory repository | Pro "$20 /month" with $20 of model credits, 20 agents, 50 MiB. A Teams tier exists; price not on the page read | Both. Apache-2.0, 25,448 stars; last tagged release 2026-05-14 | Server: one `docker run` of the letta/letta image. Coding tool: `npm install -g @letta-ai/letta-code` | Email address and Discord named in the pricing FAQ | Not on the page read | Server is open. Hosted agents, credits, and team sharing are paid |
| **Cognee** ([pricing](https://www.cognee.ai/pricing), live) | 1M tokens, 1 workspace, unlimited users and API calls | "+ $5 per additional workspace" a month. A higher tier adds a dedicated Slack channel, a support engineer, "BYO cloud supported", "Support SLA"; price not on the page read | Both. "Cognee is open source. Run the full memory engine locally or on your own stack — free, forever." Apache-2.0, 33,329 stars, release 2026-11-12 | `pip install cognee`; Docker Compose for the API | Discord (README); Slack and an engineer on the higher tier | Own cloud and support SLA on the higher tier | Whole engine open. Hosting, workspaces, and human support are paid |
| **Hindsight** by Vectorize ([pricing](https://vectorize.io/pricing), live) | Self-hosted: free, "no usage limits, no telemetry, and no restrictions" | Cloud, pay as you go: Retain $10.00 per million tokens, Recall $0.75 per million tokens, Reflect $0.05 per call, storage $0.25 per million tokens a month after 30 days. Enterprise: contact | Both. MIT, 61,183 stars, release v1.2.1 on 2026-11-10 | One `docker run`; coding agents with `npx @vectorize-io/hindsight-coding-agents install claude-code` | Self-hosted: "Community support via GitHub" (Slack community in README). Cloud: "12×5 email". Enterprise: shared Slack, up to 24×7, 30-minute response | SSO and enforced MFA, audit logs and SIEM, own cloud or on premises, custom SLA "up to 99.95%". SOC 2 and HIPAA not on the page read | Same engine everywhere. Hosting, team features, and enterprise controls are paid |
| **Memro** ([pricing](https://memro.co/pricing), live) | $0: 100,000 stored tokens, 5,000 queries a month | Builder $29, Pro $99, Scale $299 a month. Metered by stored tokens, queries, and ingest size | Both. Source-available under PolyForm Noncommercial (free only for non-commercial use) | "~60s via `docker compose`" (pricing page); `npx memro-cli connect` wires coding agents ([its blog](https://memro.co/blog/memro-vs-mem0-vs-zep.html), index copy taken 2026-10-28) | "CLI & MCP support" on Free; others not on the page read | Not on the page read | Code is readable but commercial use must go through the cloud |
| **Graphon** ([pricing URL](https://www.graphonlabs.ai/pricing), live) | Not on the page read | No public prices on the page read | Sold as Enterprise, Developer, and On-Device products ([The Register](https://theregister.com/ai-ml/2026/11/13/graphon-labs-raises-35m-for-persistent-graphon-intelligence-memory-it-hopes-will-accelerate-progress-towards-agi/5309682), index copy taken 2026-11-13). Licence not verified | Not verified | Not verified | Hosted, customer cloud, or on premises (same press source) | Not verified |

What the table says, in plain words:

1. **The engine or a free tier is given away by everyone.** What people pay for is hosting, higher limits, and the things a company needs to pass its own security review: single sign-on, audit logs, an uptime promise, running inside the company's own cloud, and compliance papers.
2. **Install is one command, and wiring a coding agent is one more.** Hindsight and Memro each have a single `npx ... install` or `connect` command for Claude Code. This is the bar FAUNA is measured against.
3. **Free support is a public community channel. Paid support is a private channel with a response promise.** Nobody offers private help for free.
4. **Self-serve prices cluster at $19 to $125 a month; team tiers at $99 to $399 a month; enterprise is always "contact us".** Hosted products charge per token, call, or credit. FAUNA has no meter and should not add one (section 9), so a flat price per organisation fits better. Sidekiq (below) is the working example of that.
5. **Reminders are not on these pricing pages, but they are not unserved either.** The pricing pages read here do not list reminders or follow-ups. That says nothing about the wider market: section 0 records that platforms and small open-source projects already ship them. Do not read this table as "nobody does reminders".
6. **Telemetry is a visible choice in this market.** Hindsight advertises "no telemetry" for self-hosting. Supermemory's local binary has it on unless the user sets `SUPERMEMORY_DISABLE_TELEMETRY=1` (README, live).

### 2.2 How small teams run an open-source developer tool

| Topic | What was found | Source |
|---|---|---|
| A one-person paid tier on an open core | Sidekiq: open-source edition has support "None"; Pro is "$99/mo or $995/yr Unlimited Usage" with email support; Enterprise "Starting at $269/mo per 100 threads"; "two week, 100% money back guarantee". The founder runs it alone, does all support himself, and writes documentation to keep support small. His README asks people not to email maintainers directly because "a community is best served when discussions are held in public" | [sidekiq.org](https://sidekiq.org/), live. Founder's own words: [interview](https://coss.community/cossc/ocs-2020-breakout-mike-perham-492d), index copy taken 2021-05-10; [2013 notes](https://mikeperham.com/2013/06/23/sustainable-oss-meeting-notes), index copy taken 2026-05-19 |
| Why a support plan alone is a weak product | Same founder: "Selling a 'support plan' is a disincentive to product quality: if your product is easy to use and well documented, you suffer financially." He sells extra features plus guaranteed email replies instead | [2013 notes](https://mikeperham.com/2013/06/23/sustainable-oss-meeting-notes), index copy taken 2026-05-19 |
| Issue triage that one person can keep up with | Ghostty: every open issue is meant to be actionable; a new report starts as an "Issue Triage" discussion and becomes an issue only when a maintainer confirms it | The contributing guide in the ghostty-org/ghostty repository, GitHub API, live |
| Where the open line sits | dbt: the part that defines the user's own logic stays open; the proprietary product is what makes teams work together on it | Lenny's podcast with Julia Schottenstein, 2023-07-13 (Lenny's Data archive, read 2026-11-15) |
| Homebrew tap (a tap = your own small Homebrew catalogue in a GitHub repository) | Repository name should start with `homebrew-`. Users run `brew install user/repository/formula`. Updates arrive with `brew update` and `brew upgrade`. No fee is mentioned | [Homebrew docs](https://docs.brew.sh/How-to-Create-and-Maintain-a-Tap), live |
| Release automation for Rust programs | `dist` (formerly `cargo-dist`) turns a pushed version tag into built archives, installer scripts, and a Homebrew formula. Version 0.34.0 was released 2026-11-01 and the repository had commits on 2026-11-15 | GitHub API for the axodotdev/cargo-dist repository, live |
| Apple signing | Apple Developer Program: "99 USD per membership year"; individuals can enrol | [Apple enrol page](https://developer.apple.com/programs/enroll/), live |
| Apple notarization (notarization = Apple scans your program and issues a ticket so macOS will open it without a scary warning) | Requires: valid code signatures on all executables, a "Developer ID" certificate, the Hardened Runtime "for your app and command line targets", and a secure timestamp. The page read did not state what macOS does with a program that is not notarized | [Apple notarization page](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) (page dated 2026-11-10), live |
| Proof of where a download was built | GitHub artifact attestations: the "actions/attest" action signs a build; a user checks it with `gh attestation verify <file> -R <owner>/<repo>`. The page read did not state a price | [GitHub docs](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations), live |
| Sponsorship | "GitHub Sponsors does not charge any fees for sponsorships from personal accounts"; "up to 6%" from organisation accounts | [GitHub docs](https://docs.github.com/en/sponsors/sponsoring-open-source-contributors/about-sponsorships-fees-and-taxes), live |
| Telemetry done carefully | Go's toolchain: the first design was on by default. After a long public discussion the designer wrote: "By far the most common suggestion was to make the system opt-in (default off) ... I have revised the design to do that." Go 1.23 shipped it with upload off unless the user turns it on. The stated cost: a constant campaign to ask people to opt in, and a skewed sample | [Russ Cox, "Opting In to Transparent Telemetry"](https://research.swtch.com/telemetry-opt-in), index copy taken 2026-05-16; [go.dev blog](https://go.dev/blog/gotelemetry), index copy taken 2026-11-10 |
| Name collisions on package registries | The crate name `fauna` on crates.io, the package `fauna` on npm, and `fauna-shell` in Homebrew all belong to the Fauna database, not this project | `cargo search fauna`, `npm view fauna`, `brew search fauna`, run live |

### 2.3 How Claude Code extensions are distributed (as of 2026-11-15)

All from the official docs at code.claude.com, fetched live on 2026-11-15.

| Fact | Source page |
|---|---|
| A plugin is a folder that can carry hooks, MCP servers, skills, and commands. Its hooks live in a file named "hooks/hooks.json" inside the plugin and "merge with your user and project hooks". A SessionStart hook's plain output is added to the model's context | [hooks](https://code.claude.com/docs/en/hooks.md), [plugins reference](https://code.claude.com/docs/en/plugins-reference.md) |
| A marketplace is just a repository with a ".claude-plugin/marketplace.json" file. Anyone can host one on GitHub at no stated cost | [plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces.md) |
| **One-command install exists.** From a shell: `claude plugin install <plugin> --marketplace <owner>/<repo>`. Inside a session: `/plugin install <plugin> --marketplace <owner>/<repo>` | [discover plugins](https://code.claude.com/docs/en/discover-plugins.md), [publish](https://code.claude.com/docs/en/plugins/publish.md) |
| Anthropic's own directory (`claude-plugins-official`) is added for every user by default. Submitting to it goes through the page claude.ai/directory/manage, needs a paid claude.ai plan, and a local `claude plugin validate ./your-plugin --strict`. Review time is not stated on the page read | [publish](https://code.claude.com/docs/en/plugins/publish.md) |
| Third-party marketplaces do **not** auto-update by default; the official one does | [discover plugins](https://code.claude.com/docs/en/discover-plugins.md) |
| A plugin's "bin" folder is put on the path of the model's shell, "so Claude runs them as bare commands" | [plugins reference](https://code.claude.com/docs/en/plugins-reference.md) |
| "Claude Code runs hooks, monitors, MCP servers, LSP servers ... outside the sandbox." Users are warned: "Plugins can run code on your computer, with access to your files and shell." | [plugin security](https://code.claude.com/docs/en/plugins/security.md) |
| A local MCP server is registered with `claude mcp add [options] <name> -- <command> [args...]` and removed with `claude mcp remove <name>`. A plugin can declare its own MCP server, started when the plugin is enabled | [mcp](https://code.claude.com/docs/en/mcp.md) |
| Uninstalling a plugin deletes its data folder by default | [plugins reference](https://code.claude.com/docs/en/plugins-reference.md) |

Two things follow for FAUNA:

- **The plugin should carry the wiring only, never the program.** If the program sat in the plugin's "bin" folder, the model's shell could run the owner's close commands as bare commands. That is the opposite of the trust design in [`../intentions-v1.md`](../intentions-v1.md) §11. So: the program is installed by an installer into its own folder; the plugin only tells Claude Code which hooks to run and which MCP server to start.
- **Two readings disagree on one detail.** The F-51.5 ticket (read 2026-11-13) records that in exec form "`~` is not expanded, so the path must be absolute". The hooks page read today says "Claude Code expands `~` and relative paths before hooks run". Both are reported here; the plugin spike in section 12 must test it, not assume it.

### 2.4 How early teams structure design-partner programmes

A design partner is an early customer who gets real influence and hands-on help in exchange for real commitment.

| Finding | Source |
|---|---|
| Sierra aimed for four partners from a list of 40 and ended with six. All paid. "10-20% of your total contract value feels right." Fixed end date. A weekly meeting and a shared chat channel. Their rule against drift: never allow "try this and give us feedback when you are ready" | [First Round Review](https://review.firstround.com/sierra-design-partnership), published 2025-09-23, index copy taken 2026-11-10 |
| "Most startups start with five or fewer design partners." What matters most is "an agreement on what pricing will look like in the future" | [Common Paper](https://commonpaper.com/blog/design-partner), index copy taken 2026-11-14 |
| Typical length is a few months, "no more than 6 months"; one respondent used 30 to 60 days. Push toward a formal programme | [Garuda Ventures](https://garuda.substack.com/p/design-partner), index copy taken 2026-11-14 |
| "Two is the exact right number of design partners, because it's the minimum number that's more than one." (Hex's founder.) Gong gave 12 partners the software in January and started charging in May | Lenny's Newsletter, "How to validate your B2B startup idea", 2023-08-15 (Lenny's Data archive, read 2026-11-15) |
| The warning: partners who buy into a vision "give a bunch of feedback and never buy from you". And Segment's founders found that people who simply found the launched product had almost no overlap with the partners they had courted | Lenny's podcast with Rob Snyder, 2026-10-25; same B2B newsletter as above (Lenny's Data archive, read 2026-11-15) |

What follows for FAUNA: two partners at a time, a fixed six-week window, a price said out loud before the first call, a weekly 30-minute meeting, and the public launch running alongside so that strangers can find the product too.

---

## 3. The user journey as a service blueprint

A service blueprint is a table of what the user does, what they see, and what must quietly work behind it. n8n analogy: the user sees the form and the success message; the blueprint also lists every node behind the form and what happens when one fails.

"Frontstage" = what the user sees. "Backstage" = what must work that they never see.

| Stage | What the user does | What they see (frontstage) | What must work behind it (backstage) | Where it can fail | How we notice and recover |
|---|---|---|---|---|---|
| **1. Discover** | Lands on the site or the repository from a post, a search, or a friend | One sentence, one 30-second demo, one install command, and a built / in progress / planned tag on every claim | Site is up; repository is public; README matches the site; status table is current | Claim on the site that the program does not do; dead install link; repository still private | Owner's pre-release stopwatch run follows the site word for word. A weekly 5-minute check of the links. A wrong claim is fixed the same day and noted in the changelog |
| **2. Install** | Pastes one command in a terminal, then one more to connect Claude Code | "FAUNA 0.1.0 installed", where the program and the data file are, and the next command | Release archive for their Mac exists; checksum matches; installer puts the program in the FAUNA folder; plugin registers three hooks and one MCP server | Unsupported machine (Linux, Windows, old macOS); macOS blocks the program; Claude Code missing or too old; plugin install prompt declined; another plugin's hooks collide | Installer prints one plain line saying what is wrong and what to do (section 5.3). `doctor` shows each part as ok or not. Install bug reports use a template that asks for the `doctor` printout |
| **3. First reminder set** | Asks the agent in plain words to remind them of something, with a cue | A permission prompt for the create tool, then the reminder's id and cue words, and a note that its text is hidden until they adopt it | MCP server starts; create is stored as agent-made (`untrusted`); cue words pass the engine's rules (not a common word, at most five, all must match) | Model does not call the tool; cue word refused as too common; duplicate refused; user confused that the text is hidden | Refusals come back as one plain sentence the model can relay. The docs explain the adopt step before the user meets it. Watched first runs show whether people stall here |
| **4. First reminder fires** | Mentions the cue words in a later prompt, or waits for the time. Starts a new session or clears the current one | At session start the agent has the due list and mentions it. `fieldjay-coding due` in a terminal shows the same list | Recorder hooks store the prompt (redacted) and tool output (as a word set); the engine matches words with no model call; the session-start hook prints the list; on any error it prints nothing and the session goes on | Recorder hook not installed, so word cues never fire; the client does not pass hook text to the model (unverified for the VS Code extension until F-51.5's live check); the user expects it mid-session | `doctor` checks that all three hooks are registered. The docs say plainly "shown at the next session start". A per-client results table (proposed `../coding-agent-setup.md`) says which Claude Code clients are confirmed |
| **5. Habit** | Sets a few reminders a week; closes them from a terminal with `ack` | Due items at each session start until closed; nothing when nothing is due | The file stays healthy across weeks; closes need a terminal device and the id typed again; upgrades do not lose the file | Reminder spam (too many or too vague cues); the close step feels like a chore; an upgrade cannot read the old file | Issues labelled "noise" and "close friction" are counted monthly. The version stamp refuses a mismatched file without touching it (section 4.6). The habit signal is self-reported: a pinned discussion asks "still using it after two weeks?" |
| **6. Tells a teammate** | Sends the link, or the teammate sees it in a shared screen | The same site; a short "how it works and what it stores" page they can forward | The README answers the three questions a careful teammate asks: what is stored, where, and how to remove it | Teammate is on Linux or Windows; teammate's security person asks about the hooks | Platform support is stated above the install command. A one-page "what FAUNA stores and what it does not" (proposed) is linked from the README |
| **7. Team needs** | Asks for shared reminders, a way to see a teammate's open follow-ups, or one place to erase a person's data | An honest answer: "planned, not built", and an invitation to say what they need | A labelled place to collect these asks (a "team" label and one pinned discussion); the interview script | The owner builds a server on the strength of two enthusiastic messages | Asks are counted, not acted on, until the trigger in section 7 is met. Each asker is invited to a 20-minute interview (section 8.6) |
| **8. Paid** | A team wants hands-on help or a team feature and asks what it costs | A short page with the design-partner offer and a named price; later, a flat price per organisation | A one-page agreement; a way to send an invoice; the owner's time actually available | No legal entity or invoice path; the owner's employer objects; the owner over-promises time | Paid work starts only after the owner decisions in section 13 on entity, employer, and hours. The design-partner cap (two at once) protects the weekly budget |

---

## 4. Packaging and distribution for v0.1

### 4.1 What is in the box

| Piece | What it is | Name today (proposed in the F-51 tickets, not built) |
|---|---|---|
| The program | One Rust program with the engine inside. It prints due reminders, records events, serves the model's three tools, and runs the owner's close commands | `fieldjay-coding`, kept in a `bin` folder inside the user's FAUNA folder (`~/.fieldjay` on the user's machine) |
| The data | One SQLite file per audience on the user's own disk. Folder readable only by the user | A file named coding.db inside the same FAUNA folder |
| The wiring | Three Claude Code hooks (session start, prompt, tool output) and one local MCP server named `fieldjay` with three tools: create, list, get | Set by hand in the tickets (F-51.5, F-51.8c, F-51.9); proposed here as a plugin |

Supported at v0.1: **macOS only** (Apple Silicon and Intel). The tickets record that tests were run on macOS only, Linux was not run, and the program cannot build on Windows. The site must say this next to the install command. Linux moves to "supported" when the full test suite passes on Linux in CI.

### 4.2 The install paths to ship first, and why

**Path A (default): an install script.** One line that downloads the right archive from the GitHub release, checks its SHA-256 checksum (a fingerprint that proves the download was not altered), and puts the program in the FAUNA folder.

```
curl -fsSL https://<site>/install.sh | sh
```

Why first: it is one command, like Supermemory, OpenClaw, and Hindsight's CLI (section 2). And it puts the program inside the FAUNA folder, which is what the trust design needs: the F-51.5 ticket chose that folder so one sandbox rule can protect both the data file and the program the hook runs. Cost: $0 (GitHub Releases, and GitHub Actions on a public repository). The script itself must be short enough to read in one screen, because careful users read before they pipe to a shell.

**Path B (for people who build things themselves): from source.** This is the path the F-51.5 ticket already uses.

```
git clone https://github.com/<owner>/<repo> && cd <repo>
cargo install --path engine --bin fieldjay-coding --locked --root ~/.fieldjay
```

Why: zero trust in a download, and it is the audit path for a security-minded reader. Cost: $0. Needs the Rust toolchain. The release build must also turn on the MCP switch that F-51.9 leaves off by default; the exact flag name comes from that ticket.

**Path C (the wiring): a Claude Code plugin from the project's own marketplace.** One command, no hand-editing of settings files.

```
claude plugin install fieldjay --marketplace <owner>/<repo>
```

Why: section 2.3 shows this is the official one-command path today, it costs $0, and uninstalling the plugin removes the hooks and the MCP server cleanly. The plugin holds only the wiring. It must **not** contain the program (section 2.3 explains why). **This path is not proven.** It ships only if the spike in section 12 passes. The fallback is the hand-applied setup with backup and rollback that the F-51.5, F-51.8c, and F-51.9 tickets already specify, written up in a proposed `../coding-agent-setup.md`.

**Not first, and why:**

| Path | Why it waits |
|---|---|
| Homebrew tap | $0 and familiar, but Homebrew puts the program outside the FAUNA folder, so the sandbox recipe (F-51.7) would have to protect a second place. Add it after launch if people ask, with the recipe updated |
| crates.io (`cargo install <name>`) | The crate is marked `publish = false` in [`../../engine/Cargo.toml`](../../engine/Cargo.toml); the name `fauna` is taken; and a plain `cargo install` lands in the Cargo folder that the F-51.5 ticket rejected for the hook's program |
| An `npx` wrapper | The npm name `fauna` is taken. It adds Node as a requirement and a second place where a download could be tampered with |
| Docker | A session hook needs a local program that starts in milliseconds, not a container |
| A signed, notarized installer package | Costs $99 a year (section 4.4). Not needed for a terminal install |
| Anthropic's official plugin directory | Worth applying for after launch: it is on by default for every user and auto-updates. It needs a paid claude.ai plan and passes a review whose length is not stated. Owner decides |

### 4.3 What each piece costs

| Item | Cost | Needs the owner's go? |
|---|---|---|
| GitHub Releases, Actions on a public repository, Discussions, Issues | $0 | Yes: making the repository public |
| Install script hosted on the site or served from the repository | $0 | Yes: publishing |
| Own plugin marketplace (one JSON file in the repository) | $0 | Yes: publishing |
| Checksums and GitHub build attestations | Checksums: $0. Attestations: the page read did not state a price; **verify before relying on it** | No |
| Apple Developer Program | 99 USD a year | Yes: a named paid item. Recommended **not** at launch |
| A domain for the site | Not priced here; the website PRD owns it | Yes |

### 4.4 Signing and notarization

Recommendation: **launch without an Apple Developer ID, and prove on a clean Mac that it works.**

- What Apple requires for notarization is in section 2.2: a Developer ID certificate (so the $99 membership), signatures on every executable, the Hardened Runtime, and a timestamp.
- The Apple page read today does not say what macOS does to a program that is not notarized. It is widely reported that files fetched with `curl` or built from source are not held back by macOS the way browser downloads are. **That was not confirmed from a primary source today, so it is low confidence.** The clean-Mac stopwatch run in section 12 is the test.
- If the clean-Mac run shows macOS blocking the program: either pay the $99 and notarize, or launch with Path B (from source) only. Owner decides.
- In place of Apple's ticket, every release carries a `SHA256SUMS` file and a GitHub build attestation, and the docs show the one command that checks it: `gh attestation verify <file> -R <owner>/<repo>`.
- Pay the $99 later when one of these is true: a download-in-the-browser installer exists, or Light Harness needs it anyway (it is a Mac app, and its own PRD asks for a "clean-Mac installation proof"). One membership covers both products.

### 4.5 Licence and third-party notice

Three files must exist before the first archive is published. None exists today (checked 2026-11-15).

| File (all proposed) | What it holds | Why |
|---|---|---|
| `LICENSE` at the repository root | The full Apache-2.0 text | [`../../engine/Cargo.toml`](../../engine/Cargo.toml) says Apache-2.0, but a licence a user cannot read is not a licence they can rely on |
| `THIRD-PARTY-NOTICES` at the root and inside every archive | The Snowball stop-word list's BSD 3-clause text with its two copyright lines (the list is compiled into the engine; the notice is already in [`../../engine/src/lib.rs`](../../engine/src/lib.rs) as a comment), plus the licence of every crate compiled into the program | The BSD licence asks that binary copies reproduce the notice in the materials shipped with them. The engine also bundles SQLite and, after F-51.3, F-51.8b, and F-51.9, the `regex`, `serde_json`, `rmcp`, and `tokio` families |
| `NOTICE` at the root | The project's own name and copyright line | Normal Apache-2.0 practice |

The crate list should be generated from the lock file by a tool, not typed by hand, so it cannot drift. A licence-listing tool is a build helper, not a crate inside the program; adding one is still the owner's go under the project's dependency rule. This is not legal advice.

### 4.6 Versioning, upgrade, and the missing migration

**Version numbers.** `0.1.0` at launch. While the first number is 0, the format of the data file may change between `0.x` versions. Fix releases (`0.1.1`, `0.1.2`) never change it.

**What "no data migration yet" means.** A migration is the step that upgrades an old data file to a new layout. n8n analogy: opening last year's workflow file in this year's n8n and having it convert itself. The engine does not have one. Its tickets say "no migration of older files" again and again, the tables are made with "create if missing", and the file carries no version stamp (checked: no `user_version` in [`../../engine/src/lib.rs`](../../engine/src/lib.rs)).

For a user this means: **a future version might not be able to read a file made by today's version.** Without care, the failure would be silent or confusing. So four things must exist before launch:

| Must exist before launch (all proposed) | Acceptance in one line |
|---|---|
| A layout number stamped into the file when it is created | A new file made by 0.1.0 carries the number; a test fails if the stamp is removed |
| A refusal when the program and the file disagree | Opening a file with a different number changes nothing in it and prints one plain line: which version made the file, which version is running, and what to do |
| An export command that writes every reminder to a plain text file | After export and a fresh install, the user can read every open reminder's text, cue, and state in the export |
| A written promise in the README | "0.1.x never changes the file layout. A later version that does will ship with a migration or an export-and-import path, and will never delete your old file." |

One thing already helps: the log is the source of truth, and `rebuild_intentions` (built, F-50) replays it to rebuild the reminder tables. So a change to the reminder tables can be handled by a rebuild. A change to the log table itself needs a real migration.

**How a user upgrades.** Run the install script again; it replaces the program and never touches the data file. Update the wiring with Claude Code's own plugin update. Third-party marketplaces do not auto-update (section 2.3), so the release notes must say when the wiring changed.

**Release rhythm.** At most one feature release every two weeks. Security and data-loss fixes ship as soon as they are tested. Every release has a changelog entry (proposed `CHANGELOG.md`) written for users, not for the builder.

**Two small commands that make support possible (proposed).** A version printout, and `doctor`: a read-only check that prints each part as ok or not ok (program, data file and its permissions, the three hooks, the MCP server, the file's layout number, and the local timings from section 1). It sends nothing.

### 4.7 Uninstall and "delete my data"

Everything is on the user's machine, so removing it is three steps. They must be on the site, not buried.

1. Remove the wiring: uninstall the plugin (or, for a hand-applied setup, run the rollback the tickets provide and `claude mcp remove fieldjay`).
2. Delete the FAUNA folder in the home directory. That removes the program and every reminder and recorded event.
3. Nothing else exists. There is no account and no server copy.

Honest limits to state next to those steps: the user's own backups (Time Machine and the like) may still hold an old copy of the folder, and Claude Code keeps its own session transcripts, which are not FAUNA's to delete. Erasure receipts are **planned**, not built; v0.1 offers only "delete the folder".

---

## 5. Onboarding: the first five minutes

Program output quoted from a ticket is marked *(ticket)*. Everything else is proposed wording; once the program is built, its real text governs and this section is updated to match.

### 5.1 The steps

**Minute 0. On the site, above the install command, the user reads:**

> Your agent forgets what it promised. Fieldjay doesn't.
> Reminders for Claude Code that fire on a word or a time. No model call. Nothing leaves your Mac.
> **Built today:** reminders, on macOS. **Planned:** everything else on this page that carries a "planned" tag.

**Minute 1. Install.** The user pastes the Path A command. They read:

> FAUNA 0.1.0 installed.
> Program: in the FAUNA folder in your home directory.
> Your data: one file in the same folder. It stays on this Mac. FAUNA sends nothing anywhere.
> Next, connect Claude Code: `claude plugin install fieldjay --marketplace <owner>/<repo>`

**Minute 2. Connect and check.** The user runs the plugin command, approves Claude Code's own install prompt, then runs `fieldjay-coding doctor` and reads:

> program: ok (0.1.0)
> data file: ok (private to you)
> session-start hook: ok. Due reminders are given to Claude at the start of each session.
> recorder hooks: ok. Word cues can fire.
> model tools: ok (create, list, get). Claude can make reminders. Only you can close them.
> All set. In Claude Code, try: "Remind me to check the migration when I mention staging deploy."

**Minute 3. Set the first reminder.** In Claude Code the user types that sentence. Claude Code asks permission to use the create tool; the user approves. They read, through the agent:

> Reminder saved. Cue words: staging, deploy (both must appear).
> I made this reminder, so its text stays hidden until you adopt it. In your own terminal, run: `fieldjay-coding adopt <id>`

Why the extra step exists, in one line on the site: *text written by an agent could have been written under someone else's instructions, so FAUNA shows it only after you say so.*

**Minute 4. Adopt it.** In a terminal the user runs the adopt command. They see the reminder's text and are asked to type the id again. They read:

> Adopted. This reminder's text will now be shown when it is due.

**Minute 4, continued. Make it fire.** Back in Claude Code the user types anything with both words, for example "ok, starting the staging deploy". Nothing visible happens yet. That is by design, and the docs say so:

> A reminder that fires is shown at the start of your next session. To see it now, type `/clear`, or run `fieldjay-coding due` in a terminal.

**Minute 5. See it due.** After `/clear`, Claude has the due list, whose first line starts with `Fieldjay:` *(ticket)*, and mentions the reminder. The list ends with: `Only the owner closes a reminder, from a terminal outside this session.` *(ticket)*

**Then close it.** In a terminal: `fieldjay-coding ack <id>`, typing the id again when asked. They read:

> Closed. It will not be shown again.

A faster variant for the demo video: ask for a reminder "due one minute ago". It needs no cue and is due at the very next session start. The F-51.9 ticket uses this as its own live check.

### 5.2 Where this first run is rough, said honestly

- It is seven steps, and two of them are in a second window. Competitors' first result takes two commands.
- The hidden-text-until-adopt rule protects the user, but it will surprise them in minute 3.
- A fired reminder is not shown until the next session start.
- Whether the user *sees* the due list on screen depends on the Claude Code client. The hook adds it to the model's context; the model then mentions it. Delivery in the VS Code extension is unverified until F-51.5's live check.

Section 13 asks the owner whether v0.1 should add a way for the owner to type a reminder directly in the terminal, which would be trusted and visible at once, and would cut the first run to four steps.

### 5.3 Failure messages

Rule for every message: say what happened, say that nothing was harmed, say the one thing to do next. No codes without words.

| When | What the user reads |
|---|---|
| Installer on Linux or Windows | "FAUNA 0.1 supports macOS only. Linux is in progress; Windows is not planned yet. Nothing was installed." |
| Checksum does not match | "The download does not match its published fingerprint, so it was not installed. Try again; if it repeats, please open an issue." |
| macOS blocks the program | "macOS blocked FAUNA from running. See <link> for the two ways to fix this (build from source, or allow it once)." |
| Claude Code not found | "FAUNA is installed, but Claude Code was not found. Install Claude Code, then run the connect command again." |
| Session-start hook hits any error | `fieldjay-coding due: no reminders shown: <reason>` *(ticket)*. Shown to the user as a hook notice. The session continues and the model sees nothing |
| Data file was made by a different version | "This data file was made by FAUNA <x>. You are running <y>. Nothing was changed. See <link> to export your reminders or install the matching version." |
| Cue word is too common | "'the' is too common to be a cue, because it would fire on almost every message. Pick a more specific word." |
| The same reminder already exists | "You already have this reminder (id <id>). Nothing new was saved." |
| 200 open reminders reached | "You have 200 open reminders, which is the limit. Close some from your terminal with `fieldjay-coding ack <id>` first." |
| A close command whose input or output is not a terminal device (for example one the agent runs in its own shell; this does not stop one run under `script`, see [`../intentions-v1.md`](../intentions-v1.md) §11, honest limit) | `fieldjay-coding: acknowledge needs a terminal for its input and its output; nothing was stored` *(ticket)*. The program prints the command's verb in place of `acknowledge`: `acknowledge`, `cancel`, `re-arm`, `adopt` or `unadopt` |
| The retyped id does not match | "The id you typed does not match. Nothing was changed." |
| `doctor` finds a missing hook | "recorder hooks: missing. Word cues will not fire. Run the connect command again." |

---

## 6. Support

### 6.1 Channels at launch (all on GitHub, all $0)

| Channel | For | Why this and not a chat room |
|---|---|---|
| GitHub Discussions, category "Help and triage" | Questions, install trouble, "is this a bug?" | Public, searchable, and answered once for everyone. A chat room (Discord or Slack) creates an expectation of an answer in minutes, which one person with a day job cannot meet. Mem0, Cognee, and Hindsight all have Discussions switched on (GitHub API, live) |
| GitHub Issues, with two forms: bug report and install problem | Confirmed, actionable problems only | Following Ghostty's rule that every open issue is something that can be worked on (section 2.2). The forms ask for the `doctor` printout and the macOS and Claude Code versions |
| GitHub private vulnerability reporting, named in a proposed `SECURITY.md` | Security problems | So a trust-boundary flaw is not first announced in public |
| One pinned discussion: "What do you need for a team?" | Team and compliance asks | It is the counter for the triggers in section 7 |

No Discord, no Slack, no support email, no phone at launch. Design partners get a private channel as part of their programme (section 8), which is what the paid tiers of every vendor in section 2 also do.

### 6.2 The response promise, stated honestly

These words go in the README and on the site:

> FAUNA is maintained by one person alongside a full-time job. I read new discussions and issues twice a week, on Tuesday and Friday (India time). Security reports get a first reply within three working days. I do not promise a fix date for anything. If FAUNA loses or damages your data, that goes to the front of the queue. There is no private support for the free tool; please ask in public so the answer helps the next person.

### 6.3 Triage rules

Triage = sorting incoming reports. The owner does it in two fixed 45-minute sittings a week.

| Rule | Detail |
|---|---|
| Everything new lands in Discussions first | It becomes an issue only when the owner can reproduce it or it is a clear, small request |
| Four labels only | `data-loss`, `trust-boundary`, `install`, `everything-else` |
| Order of work | `data-loss` and `trust-boundary` first, always. Then `install` (it blocks the one measure). Then the rest, oldest first |
| A report with no `doctor` printout | Gets one reply asking for it. Closed after 14 days of silence, politely, with "reopen any time" |
| A feature request | Answered with its tag: built, in progress, planned, or "not doing, and why". No promises of dates |
| A request that crosses a PRD "not doing" line (cloud service, running actions, storing transcripts) | Closed with a link to the line in [`../../PRD.md`](../../PRD.md) §0 |
| A bug | Reproduced as a failing test before any fix, per the project's working rules |
| Team and compliance asks | Not built. Counted in the pinned discussion; the asker is invited to a 20-minute interview |

### 6.4 A public status of what is built, in progress, and planned

One short file (proposed `STATUS.md` at the repository root), copied onto the site, updated in the same change as any release:

| Capability | Tag | Evidence |
|---|---|---|
| Each row of the claims table in [`positioning.md`](positioning.md) §4 | built / in progress / planned | The ticket number or test name that backs it |

Rules: a row moves to "built" only when its code is merged and its test is named. Nothing is removed from "planned" silently; if it is dropped, the row says "dropped" and why. The same file carries the supported platforms and the confirmed Claude Code clients.

---

## 7. The delivery ladder, with a real open-core line

"Open core" means part is free and open and part is paid. The line proposed here: **everything one person needs on their own machine is free and open source, forever. What an organisation needs in order to share memory across people, or to prove something to an outside party, is where paid begins.** This is the same line Mem0, Cognee, and Hindsight draw (engine open; sign-on, audit logs, and response promises paid) and close to dbt's (section 2).

Every price is a starting proposal from the live anchors in section 2 and is **owner decides**. No price has been tested with a buyer ([`../research.md`](../research.md) R-2 is open, confidence 0.25). Section 0 applies to every row: no step is built on the belief that the market is unserved.

| Step | Who it is for | What they get | What it costs them | What triggers building it (a measured signal, not a date) | What we refuse to do |
|---|---|---|---|---|---|
| **1. Free and open source** | A developer using Claude Code on a Mac | The program, the local data file, the Claude Code wiring, export, public support twice a week. Apache-2.0 | $0. An optional GitHub Sponsors page as a tip jar (no fee on personal sponsorships, section 2.2) | Already the plan. Ships when the must-exist list in section 12 is green | No account, no telemetry, no cloud, no "free for now". No private support. No claim of being first or alone (section 0) |
| **2. Design partners (done for you, by hand)** | A team whose agents make promises to people (callbacks, follow-ups), or a small engineering team that lives in Claude Code | Six weeks. The owner sets up and runs the reminder ledger by hand, installs FAUNA where it fits, sends a weekly digest of kept, missed, and expired commitments, and takes their needs straight into the plan. A private channel. Detail in section 8 | A named fee of **$500 for the six weeks**, about 17% of the yearly price below, which is inside the "10-20%" rule from Sierra's programme (section 2.4). **Waived for the first two partners** in return for the four commitments in section 8.3. The follow-on price is said before the first call | Starts at launch, by hand, with at most two at once. It is the cheap test, so it needs no trigger. It stops if the stop conditions in section 0 are met | No free-forever pilots. No custom fork per partner. No work on a partner's production system without a written scope. No personal data in the owner's own files |
| **3. Team plan (team server plus a response promise)** | An organisation that wants reminders and, later, facts shared across people | A self-hosted server (the Postgres profile in [`../../PRD.md`](../../PRD.md) §4.3, **planned, not built**), a page to inspect, correct, and erase, company sign-on and roles, and email support with a first reply in two working days | **$299 a month or $2,990 a year per organisation, flat.** No per-seat, per-call, or per-reminder charge. Anchors read live: Sidekiq Enterprise "Starting at $269/mo", Memro Scale $299, Supermemory Scale $399, Zep Flex "$125/ month". Flat because FAUNA has no meter and adding one would need telemetry | **All four**: (a) 3 or more separate organisations ask for shared memory in the pinned discussion or in interviews, unprompted; (b) at least 2 of them put a yes to the price in writing, or pay a deposit; (c) the buyer interviews pass the thresholds the owner sets under R-1; (d) the owner has kept the weekly budget in section 10 for 8 straight weeks | No hosted cloud run by the owner. No uptime promise for software the customer runs. No building it on enthusiasm alone. No feature that makes the free local tool worse |
| **4. Compliance pack** | An organisation with a named outside requirement: an auditor, a regulator, a customer's security review | Signed erasure receipts, an audit export, a retention policy template, written answers for a security questionnaire. **All planned, none built** | By quote. Starting point for the conversation: **$1,000 a month per organisation**. There is no public anchor: every vendor in section 2 lists this tier as "Custom" or "Contact us" | **All three**: (a) a named buyer shows their written requirement; (b) they sign a letter of intent or pay a deposit; (c) a qualified person has reviewed the legal points in R-6. Section 0 notes that signed erasure certificates already exist in small open-source projects, so this is sold on fit to a buyer's requirement, not on being unique | No use of "compliant", "certified", "HIPAA", "SOC 2", or "GDPR-ready" before the evidence exists (PRD §0). No legal advice. No signing of a health-data agreement the owner cannot honour |

Why not a support plan alone at step 3: the founder of Sidekiq warns that selling only support rewards a product for being hard to use (section 2.2). So the Team plan is features an organisation needs plus a response promise, not a helpline.

---

## 8. The design-partner programme in detail

### 8.1 What it is for

It is the manual version that [`../../TRIAGE.md`](../../TRIAGE.md) asks for before any paid feature is built: "Intention ledger BY HAND for 2–3 design partners ... weekly human-produced digest of fired/missed/expired. Zero build cost; directly measures whether follow-through visibility is something people check twice." After section 0 its job is sharper: find out whether missed follow-ups hurt enough that someone would pay to see and fix them, given that platforms and small projects already offer reminders.

n8n analogy: before building the workflow, do the task by hand in a spreadsheet for two clients and see whether they open the spreadsheet a second time.

### 8.2 Who to approach first, and how to choose

Two kinds of partner, one of each:

| Partner type | Why | How well FAUNA v0.1 fits |
|---|---|---|
| **A. A team whose voice or chat agents make promises to customers** ("I'll call you back Thursday", "we'll send the quote tomorrow"). The owner's day job is deploying exactly these agents, so he knows the people and the failure | It is where a missed follow-up costs real money, and where the owner's done-for-you skill is strongest | **Poorly, and that is fine.** v0.1 is for coding agents. For this partner the ledger is run by hand from their call logs. FAUNA's software is not installed in their system |
| **B. A team of 3 to 10 engineers who use Claude Code every day** | It matches v0.1 exactly, so it also tests install, the adopt step, and the habit | Directly |

Choose a partner only if all five are true:

1. Their agent or team makes at least 20 promises or follow-ups a week (so six weeks gives enough to count).
2. One named person owns follow-through and will give 30 minutes every week.
3. They can share the promises (logs, transcripts, or their own export) and say in writing what may be shared.
4. They are not doing the owner a favour. A friend's praise is not evidence.
5. They will answer yes or no to the named price at week 3 and week 6.

Start with a list of ten and expect two. Sierra listed 40 to land four (section 2.4).

**One gate before any approach:** day-job clients are the employer's relationships. Approaching them needs the employer's agreement in writing first. This is owner decision 3 in section 13. Without it, approach only people outside the day job.

### 8.3 The offer

What the partner gets, for six weeks:

- The owner reads their agent's promises, builds the ledger, and keeps it current.
- A one-page digest every week: promises made, kept, missed, expired, and the three worst misses with what would have caught them.
- For type B: FAUNA installed and set up with them, and their problems fixed first.
- A private channel to the owner, answered within one working day.
- A direct say in what gets built next.

What the partner gives, in writing, before week 1 (the four commitments):

1. A 30-minute call every week, same slot.
2. Access to the promises, with a written note of what may leave their systems.
3. Honest answers to a yes-or-no at week 3 and week 6: "At $299 a month, would you keep this?"
4. Two or three introductions to people in similar roles, for a 20-minute interview each.

Price: $500 for the six weeks, waived for the first two partners in return for those four commitments. The follow-on price ($299 a month, or the owner's number) is said before the first call, because "we'll figure out pricing later" is how a programme becomes a permanent free trial (section 2.4).

### 8.4 Length, and what happens each week

Six weeks, with the end date written down. It sits inside the range found in section 2.4 (30 to 60 days up to six months) at the short end, because one person runs it.

| Week | What happens |
|---|---|
| 0 | Kick-off, 60 minutes: agree the three kinds of promise to track, what counts as kept, what may be shared, and the weekly slot. Baseline: how many promises did they think they missed last month? |
| 1 | Ledger built from the first week of data. First digest |
| 2 | Digest. First interviews with their engineers or operations people |
| 3 | Digest. **First price question.** Mid-point note to the partner: what was learned so far |
| 4 to 5 | Digest. For type B: watch one first run of a new teammate. Introductions followed up |
| 6 | Final digest with six-week totals. **Second price question.** One of three written outcomes: convert to a paid plan, extend once by four weeks at the fee, or stop with a short written summary both sides can keep |

Never more than two partners at once. A third waits until one finishes.

### 8.5 The manual "intention ledger" and what we measure

An intention is a promise to do something later. The ledger is a shared spreadsheet or document that lives **in the partner's own workspace**, not the owner's, so their data stays with them.

| Column | Meaning |
|---|---|
| Promise id | A running number |
| When it was made, and by whom | The agent or the person |
| What was promised | In the fewest words that still make sense, with personal details left out where possible |
| The cue | A time ("Thursday 3pm") or an event ("when the customer replies", "after the deploy") |
| Who must act | Agent, a named role, or unclear |
| State | Waiting, fired (cue arrived), kept, missed, expired, cancelled |
| How it was found out | By the ledger, by the customer complaining, by luck |
| Cost of a miss, if known | The partner's own words or number |

What is measured, per partner, and written into the weekly digest:

| Measure | Why it matters |
|---|---|
| Promises a week, and the share with a clear cue | Whether word-and-time cues (what FAUNA v0.1 can do) cover real promises at all |
| Share kept, missed, expired | The size of the pain |
| Share of misses first found by the customer | The embarrassment cost |
| **Did the partner open the digest, and did they act on it?** | TRIAGE's own test: "something people check twice" |
| Owner hours spent that week | Whether one person can deliver this, and what a fair price is |
| The answer to the price question at week 3 and week 6 | The only willingness-to-pay evidence the project will have |
| For type B: minutes to first reminder, reminders set per person per week, reminders closed versus left to pile up | Section 1's measure, and the habit signal |

### 8.6 How the ten buyer interviews are folded in

The ten interviews are the open half of the "fatal fact" in [`../../TRIAGE.md`](../../TRIAGE.md) and are parked under R-1 as of 2026-11-15. They cannot be run until the owner reopens R-1, approves who is on the panel, and fixes the kill thresholds **before** the first conversation.

Once reopened, they cost almost no extra time, because the programme already creates the meetings:

| Where the interview comes from | Count |
|---|---|
| The named owner of follow-through at each of the two partners | 2 |
| One engineer or platform person at each partner | 2 |
| Introductions from the partners (commitment 4) | 4 to 6 |
| People who post in the "What do you need for a team?" discussion after launch | The rest |

Rules for every interview: 20 minutes; ask about what they did last month, not what they would do; ask what they already use (a platform's built-in tasks, a small open-source tool, a spreadsheet, nothing) and why; ask the price questions last. The draft kit recorded under R-1 in [`../research.md`](../research.md) (a screener, a 12-question script, four price questions, a scoring sheet) is the starting point and is "not adopted" until the owner approves it.

The answers feed three decisions directly: TRIAGE's K1 and K6, the fresh triage that section 0 says is now due, and the Team plan trigger in section 7.

---

## 9. Telemetry and privacy policy for a local-first tool

"Local-first" means the user's data lives on the user's machine and the tool works with no server. The policy, in words that can go on the site as they are:

> **FAUNA collects nothing.** The program has no account, no usage reporting, no crash reporting, no update check, and makes no network connection. Your reminders and the events FAUNA records stay in one folder on your Mac. Delete the folder and they are gone.

What backs each sentence:

| Promise | What backs it today | What must be added before the promise is published |
|---|---|---|
| No model call, no cloud | PRD §0 "Not doing" and §4.2; ADR-015 | Nothing |
| No network connection | The design has no network feature. But F-51.9 adds an async runtime for the local MCP server, which *could* open a connection if misused | A test that runs the program through install, create, due, and close with networking blocked and passes; and a check that the release build pulls in no HTTP client. Until that test exists, the site says "FAUNA is designed to make no network connection" rather than a flat "makes none" |
| What is stored | [`../intentions-v1.md`](../intentions-v1.md) §11: typed prompts are stored as redacted text; tool output as a de-duplicated word list; listed secret formats are removed before storing | A plain page: "What FAUNA stores and what it does not" (proposed). It must repeat the spec's own honest limits: secrets in unlisted formats may be stored, and personal data in a typed prompt is not redacted |
| Who can read the file | Folder and file are private to the user (F-51.4) | The page must also say that any program running as the user can read the file, and that without Claude Code's sandbox the agent's own shell can too (the "honest limit" in the spec) |

Why no opt-in telemetry either, at least for v0.1:

- Go's team, with far more trust and staff, had to change its design to opt-in after a public backlash, and then found that opt-in needs a permanent campaign and gives a skewed sample (section 2.2). One person cannot run that campaign.
- "No telemetry" is a selling point a competitor already uses (Hindsight, section 2.1), and a local tool that records prompts must be beyond suspicion.
- The questions telemetry would answer can be answered in other ways at this size: watched first runs, the `doctor` printout a user chooses to paste, GitHub's own download and traffic counts, and the design-partner numbers.

If the owner ever wants telemetry, the rule to adopt then: off by default; a separate, visible command to turn it on; counts only, never text, ids, paths, or cue words; the exact payload printed locally before anything is sent; and the collected numbers published. That is a new owner decision, not part of this design.

The site itself is a separate matter and belongs to the website PRD. Recommendation from here: no third-party trackers and no cookies; if a visit count is wanted, a cookieless one. **Owner decides.**

---

## 10. Operating rhythm for one person

### 10.1 Weekly hours budget

The owner has a full-time job. The steady budget after launch is **6 hours a week**. No engineering-time budget has been approved in the PRD, so this number is itself owner decision 12.

| Block | When | Hours | What happens |
|---|---|---|---|
| Triage sitting 1 | Tuesday | 0.75 | Read new discussions and issues, label, reply, reproduce the top one |
| Triage sitting 2 | Friday | 0.75 | Same, then update the status file and the scoreboard |
| Design partners | Two fixed slots | 2.0 | Per partner: a 30-minute call and 30 minutes to write the digest |
| Build and release | One weekend block | 2.0 | The top bug as a failing test and a fix; a release at most every second week |
| Numbers | Friday, after triage | 0.5 | Fill the scoreboard below |

Honest exceptions: launch week needs about 10 hours. The first two weeks of each design partner need about 3 hours per partner, because the ledger has to be built. If two partners start in the same week as launch, the budget breaks; start the first partner two weeks after launch.

### 10.2 The weekly scoreboard (proposed file `scoreboard.md` beside this one)

Seven numbers, filled every Friday, so that the stop conditions in section 0 are decided by a table and not by mood.

| Number | Where it comes from |
|---|---|
| Release downloads this week | GitHub release page |
| New install problems reported | Issues with the `install` label |
| Minutes to first due reminder, latest watched or self-reported runs | Watched runs; pasted `doctor` printouts |
| People who say they still use it after two weeks | The pinned discussion; direct replies |
| Team asks, from how many separate organisations | The pinned "team" discussion; interviews |
| Interviews held, out of 10 | The interview log |
| Owner hours actually spent | The owner's own note |

### 10.3 What is automated

| Automated | How |
|---|---|
| Tests on every change | A CI workflow (none exists today: the repository has no GitHub workflows folder) |
| Building the archives, the checksum file, and the build attestation when a version tag is pushed | A release workflow; `dist` is the maintained tool for this (section 2.2), or a short hand-written workflow |
| Generating the third-party notices from the lock file | A step in the release workflow |
| Collecting the right facts in a bug report | Issue forms and the `doctor` printout |
| Checking that links on the site and README still work | A weekly CI job |

Deliberately **not** automated: closing old issues by a bot. The project's own research found a real Claude Code bug closed by an inactivity bot (R-7 in [`../research.md`](../research.md)). Old reports are closed by hand, with a sentence.

### 10.4 What is dropped first when time runs out

In this order, top dropped first:

1. New features.
2. Answers to general questions in Discussions (a pinned note says replies are delayed).
3. The release rhythm (skip a release; never rush one).
4. A third design partner, then the second.

Never dropped: security and data-loss reports, a running design partner's weekly call, the Friday scoreboard, and keeping the status file true.

---

## 11. Risks to the service, and the stop or narrow condition for each

| Risk | What we watch | Stop or narrow condition |
|---|---|---|
| **Nobody wants it enough** (section 0: platforms and small projects already offer reminders) | Scoreboard rows 4 and 5; the price answers at weeks 3 and 6 | Eight weeks after launch: fewer than 3 people outside the owner's circle using it weekly **and** no design partner says yes to the price → stop the business track; keep the tool for the owner and Light Harness |
| **The interviews say platforms are enough** | K1 and K6 in [`../../TRIAGE.md`](../../TRIAGE.md), with thresholds the owner fixes first | K1 or K6 met → no Team plan, no compliance pack; open-source library only |
| **The first run takes too long** | Minutes to first due reminder | Median over 10 minutes in the five watched runs → do not launch publicly; fix the top stall first (the adopt step and the next-session display are the likely ones) |
| **v0.1 is not built in time.** As of 2026-11-15 the program, the hooks, and the model's tools are tickets, not code | The must-exist list in section 12 | Anything in section 12 marked "blocks launch" still red on 2026-12-13 → move the date. Never ship without the licence files, the layout stamp, or the no-network check |
| **An upgrade strands someone's reminders** | Issues labelled `data-loss` | One confirmed case → stop releasing until the export and the refusal message are proven on that case |
| **A trust-boundary flaw** (an agent closes or reveals a reminder it should not). The spec itself says the terminal gate is only a speed bump until the sandbox is set up | Issues labelled `trust-boundary`; the F-51.7 sandbox check | Any confirmed flaw beyond the limits already written in the spec → pull the release, publish a plain note, fix, then re-release (PRD §12) |
| **Claude Code changes under us** (hook or plugin behaviour) | The stopwatch run before each release; Claude Code's changelog | The session-start hook stops reaching the model in the main client → mark that client "not confirmed" in the status file the same day; if it is the terminal client, pause the install page |
| **macOS blocks the unsigned program** | The clean-Mac run | Blocked on a clean account → pay the $99 and notarize, or ship source-only. Owner decides |
| **The owner's time runs out** | Scoreboard row 7 | Over 8 hours a week for three weeks running → drop in the order of section 10.4; if still over, pause new design partners |
| **Day-job conflict** | The employer's written agreement | No agreement → no approach to day-job clients; type-B partners and outside contacts only |
| **Name collision** with the Fauna database on crates.io, npm, and Homebrew (section 2.2) | A trademark look by the owner or a lawyer | A real conflict found → rename packages before launch, not after |
| **Reminder noise makes people uninstall** | Issues labelled noise; reminders left open versus closed at type-B partners | More open than closed after four weeks at a partner → narrow the default to time cues and exact multi-word cues before adding anything |
| **Scope creeps into a second product** (a hosted service, an agent runner) | Requests that cross PRD §0 "Not doing" | Stop the task; FAUNA stays memory only (PRD §12) |

---

## 12. Build and prepare slices before 2026-12-15

One slice = one pull request or one checklist item. They are in order. "Blocks launch" means the public launch does not happen without it. Every code slice still needs its own full ticket in [`../steps.md`](../steps.md) under the project's rules; this list does not replace that. All file names here are proposed.

| # | Slice | Blocks launch? | Acceptance line |
|---|---|---|---|
| 1 | **Owner decisions sitting.** Answer decisions 1 to 8 in section 13 | Yes | Each has a dated written answer in the project memo |
| 2 | **Build the F-51 tickets** (F-51.1 to F-51.10) as written. This is what creates the program and the hook at all; today the engine folder is a library only. F-51.9 cannot be built before 2026-11-20 (its dependency cooldown) | Yes | Every ticket's own acceptance passes, and the owner has used the result in daily work for 14 days with counts of reminders created, fired, missed, and closed (the same gate as PRD v3.2 §4.0 and [`launch-plan.md`](launch-plan.md) §3; changed from 7 days by the main session on 2026-11-15 so the three documents agree) |
| 3 | **A public identity.** The tickets fix the stored principal to the owner's own id in the program. A stranger's file should not carry the owner's name | Yes | A fresh install on a second user account stores no reference to the owner; a test fails if the old constant returns |
| 4 | **Layout stamp, refusal, and export** (section 4.6) | Yes | The four acceptance lines in section 4.6 |
| 5 | **Version printout and `doctor`** | Yes | On a clean install `doctor` prints every part as ok; with one hook removed it names the missing hook; it writes nothing and sends nothing |
| 6 | **No-network check** (section 9) | Yes | With networking blocked, install, create, due, adopt, and ack all pass; the release build contains no HTTP client |
| 7 | **`LICENSE`, `NOTICE`, `THIRD-PARTY-NOTICES`** (section 4.5). None exists today | Yes | All three are at the repository root and inside the release archive; the Snowball notice text matches the comment in the engine source; every crate in the lock file is listed |
| 8 | **Release workflow.** Tag → archives for both Mac chips, checksum file, build attestation. There is no install path of any kind today | Yes | Pushing a test tag on a scratch repository produces both archives; the checksum matches; `gh attestation verify` passes |
| 9 | **Install script and uninstall steps, proven on a clean Mac account.** Includes the test of whether macOS blocks the program | Yes | On a new macOS user account with Claude Code installed, the owner follows only the written steps and reaches a due reminder; the stopwatch time is recorded; the uninstall steps leave no FAUNA folder, hooks, or MCP entry |
| 10 | **Plugin spike.** A wiring-only plugin in the repository's own marketplace | No (the hand-applied setup from the tickets is the fallback, written up in `../coding-agent-setup.md`) | With only the plugin installed: the session-start text reaches the model in the terminal client (the model quotes a random code word); the home-folder path resolves in both hook forms (settling the disagreement in section 2.3); uninstalling the plugin removes all three hooks and the MCP server; the plugin has no `bin` folder |
| 11 | **Public pages.** README (the repository's ignore file blocks one today, and the project rule says none until the product works; lifting that is the owner's go), `STATUS.md`, `SECURITY.md`, `CHANGELOG.md`, "What FAUNA stores", two issue forms, Discussions switched on with the two pinned posts, the support promise from section 6.2 | Yes | A stranger can answer from the README alone: what it does, what it does not do yet, how to install, what it stores, how to remove it, how to get help. No claim of being first, only, compliant, or production-ready |
| 12 | **Five watched first runs** | Yes | Five people outside the project each follow the site unaided; the median time and the top stall are written down; the top stall is fixed or documented |
| 13 | **Design-partner kit.** A one-page offer, the four commitments, the ledger template, a list of ten candidates, the interview script approved under R-1 | No (it can follow launch by two weeks) | The one-pager fits on one page and names the price; the ledger template has the columns in section 8.5; the list has ten names with the five criteria checked |
| 14 | **Go or no-go on 2026-12-10** (changed from 2026-12-13 by the main session on 2026-11-15 to match [`launch-plan.md`](launch-plan.md) §3; fallback date 2027-01-12) | Yes | Every "blocks launch" row above is green, or the date moves. Written down either way |

The five that matter most, if only five can be remembered: the program and hooks actually built and used for a week (2); the licence and notice files (7); a real install path proven on a clean Mac (8 and 9); the layout stamp, refusal, and export, with the owner's id out of the public build (3 and 4); and the public pages with an honest status and support promise (11).

---

## 13. Open owner decisions, each with a recommendation

**Decided 2026-11-15 (22:48 IST), recorded in [`launch-plan.md`](launch-plan.md) §10:** launch-or-not is decided on 2026-12-10 with the daily-use and interview numbers; the name stays FAUNA and everything is published as `fauna-memory`, never the bare name (a trademark look is still owed); the stop rule in section 0 is accepted. **Update 2026-11-15 (23:33 IST): the trademark look found live registrations for FAUNA in software ([`../audits/2026-11-15-trademark-look.md`](../audits/2026-11-15-trademark-look.md)); the name is reopened, and no package, program, or plugin is published until the public name is settled.** **Settled 2026-11-15 (23:56 IST): the public name is Fieldjay ([`launch-plan.md`](launch-plan.md) §10, decision 8). The program, plugin, MCP server, and folder names in this document were renamed on 2026-11-16 to match the tickets: `fieldjay-coding`, `fieldjay`, and `~/.fieldjay`.** The rows below on those names are kept as written for the record.

| # | Decision | Recommendation |
|---|---|---|
| 1 | **Reopen R-1 and run a fresh triage.** K5 is triggered (section 0), and the ten interviews are parked | Reopen now. Approve the panel and fix the K1 and K6 thresholds before the first conversation. Run the fresh triage when the six-week design-partner block ends. Treat the launch as a learning launch until then |
| 2 | **Launch date and scope.** Nothing in F-51 is built as of 2026-11-15, and the must-exist list is long | Keep 2026-12-15 as the target, decide on 2026-12-10 against section 12 (fallback 2027-01-12, per [`launch-plan.md`](launch-plan.md) §3), and move the date rather than drop a "blocks launch" row. A quieter fallback: publish from-source only (Path B) on the date and add the install script when it is proven |
| 3 | **Approaching day-job clients as design partners** | Ask the employer first, in writing. If the answer is no or slow, start with a type-B partner and contacts outside the day job |
| 4 | **Names.** The bare name `fauna` is taken on crates.io and npm, and `fauna-shell` exists in Homebrew, all for the Fauna database | Have a trademark look done (owner or a lawyer; this document gives no legal view). Do not publish any package under the bare name. Decide the program and plugin names before slice 8 |
| 5 | **The principal stored in a public build** (slice 3) | Use one neutral fixed value for every local install, not a person's name |
| 6 | **A way for the owner to type a reminder directly in the terminal** (trusted, text visible at once). The tickets give the owner only close commands; every reminder today starts life as agent-made and hidden until adopted | Yes, if it fits in one small reviewed ticket: it cuts the first run from seven steps to four (section 5.2). If not, launch with the adopt path and say so on the site |
| 7 | **How the wiring is delivered** | The plugin from the project's own marketplace if the spike passes; otherwise the hand-applied setup. Apply to Anthropic's directory after launch, not before |
| 8 | **Apple Developer Program, 99 USD a year** | Not at launch. Pay it only if the clean-Mac run shows macOS blocking the program, or when Light Harness needs it |
| 9 | **Making the repository public, and lifting the no-README rule** | On launch day, after slice 11 is green. One item at a time, as positioning §7 requires |
| 10 | **Prices**: $500 for a six-week design partnership (waived for the first two), $299 a month or $2,990 a year for the Team plan, compliance by quote from $1,000 a month | Use them as the numbers said out loud in the design-partner offer and tested in the interviews. Change them on evidence, not on instinct. Publish no price page until a partner has said yes to one |
| 11 | **A way to take money** (a legal entity or an invoice path, and tax) | Not before a partner says yes. Then get proper advice; this document gives none |
| 12 | **The weekly time budget of 6 hours** | Accept it as a ceiling for eight weeks, then review against scoreboard row 7 |
| 13 | **Homebrew tap, GitHub Sponsors, a chat community** | All after launch and only on request. Sponsors when someone asks how to say thanks. No chat community until there are regulars answering each other in Discussions |
| 14 | **Telemetry and site tracking** | None in the program (section 9). On the site, no third-party trackers; a cookieless count at most |
| 15 | **Two places where this document disagrees with [`positioning.md`](positioning.md)** | (a) §2's longer form says FAUNA "starts with the part everyone else skips". After section 0 that is no longer safe; reword it to say what FAUNA does and how it was tested. (b) §8 sets design partners as "launch to +8 weeks" and the later steps as "only after measured demand" and "last". This document replaces the dates with six-week blocks of two partners and gives every later step a named, countable trigger (section 7) |
| 16 | **The team server's code: open or closed?** | Open, like the engine, with the paid part being the organisation features and the response promise. It keeps one codebase for one person and matches what Mem0, Cognee, and Hindsight do. Decide only when the Team plan trigger is met |


---

## 14. Checks run for this document (2026-11-15)

Only what was actually done:

- Every relative link was checked to exist on disk from this file's folder (a small script; 0 missing). Backticked names that are not on disk are either labelled proposed, are commands, or are locations on the user's machine.
- Competitor prices and limits: each pricing page in section 2.1 was fetched live on 2026-11-15. Mem0's "Free and Custom only" was re-checked directly. Graphon's page showed no prices.
- Stars, licences, release dates, READMEs, and Ghostty's contributing guide: GitHub API, live, same day.
- Apple fee and notarization requirements, Homebrew tap rules, GitHub Sponsors fees, attestations, and seven Claude Code documentation pages: fetched live, same day.
- Registry name checks: `cargo search fauna`, `npm view fauna`, `brew search fauna`, run live.
- Repository facts: no licence, notice, or readme file at the root; no workflows folder; no version stamp in the engine source; the GitHub repository is private. Checked on the worktree and with the GitHub CLI.
- Design-partner and telemetry write-ups (First Round, Common Paper, Garuda, Russ Cox, Sidekiq's founder): read as search-index copies with the dates shown, not fetched live. Sidekiq's prices were fetched live.

Not done: no install, build, or packaging test of FAUNA (the program is not built). No hands-on trial of any competitor. The plugin path, the macOS quarantine behaviour, and the price of attestations are unverified and marked so. No legal review. The market audit in section 0 was done by the main session; this document read its summary, kill-criteria table, and two gap sections, and re-checked only the Mem0 pricing point itself.
