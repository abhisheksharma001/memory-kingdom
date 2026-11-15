# Trademark look for the name FAUNA, 2026-11-15

Status: finding, 2026-11-15 (23:33 IST). Done by the main session at the owner's request ("look for the trade mark as well"). This is a records search, not a legal opinion. A trademark lawyer decides what the records mean for this project.

## Result in one paragraph

The word FAUNA is a live registered trademark in the United States for database software and for online data-storage software services. Both registrations belong to Fauna, Inc., the company that ran the Fauna database. One was renewed for ten years in April 2025, weeks before the service ended. The name is not free to use for a public data product, and adding the word "memory" after it does not change the word that is registered. The main session's earlier decision to keep the name for the public launch ([`../launch/launch-plan.md`](../launch/launch-plan.md) §10, decision 8) rested on the service having shut down; that reason does not hold up against these records, so the decision is reopened.

## What the records say

| | Registration 4645662 | Registration 6890143 |
|---|---|---|
| Mark | FAUNA, standard characters | FAUNA, standard characters |
| Serial number | 85770920 | 90033992 |
| Owner | Fauna, Inc. | Fauna, Inc. (Delaware; owner address last updated 2024-12-30) |
| Registered | 2014-11-25 | 2022-11-01 |
| Class | 9 (software), plus software services | 42 (software services) |
| Covers, in the register's words | "Computer software for creating searchable databases of information and data related to contact information, chat features, email, other means of communication, distributing digital content, coordinating multiplayer video games, and web search; computer database management software ..." | Includes "providing online non-downloadable software for data processing, namely, storing, saving, updating, and syncing data for online and offline use", "software as a service (SAAS) services featuring software for use in database management and cloud storage management", "database as a service (DBAAS)", and "providing online non-downloadable software for programming applications to process natural language queries" |
| Status | "REGISTERED AND RENEWED (FIRST RENEWAL - 10 YRS)", 2025-04-12. Sections 8 and 15 accepted and acknowledged on 2020-09-08 | "LIVE/REGISTRATION/Issued and Active" |
| Source | [USPTO status page](https://tsdr.uspto.gov/statusview/sn85770920), read live 2026-11-15 (history table only); goods text from [Justia's copy](https://trademarks.justia.com/857/70/fauna-85770920.html), read live 2026-11-15, whose status line is older (2020) | [USPTO status page](https://tsdr.uspto.gov/statusview/sn90033992), read live 2026-11-15; the page says it was generated on 2026-11-15 13:02:36 EST |

Other facts read the same day:

- The service ended on 2025-05-30 (already recorded in the launch plan). Its code was then published as open source: the repository `fauna/faunadb` was created on 2025-04-29 and last pushed on 2025-05-03 (191 stars; `gh api repos/fauna/faunadb`, 2026-11-15). The page [faunadb.org](https://faunadb.org/) is up and describes "the open source FaunaDB project" (read live 2026-11-15). So the name is still in public use for a database.
- Other parties hold or have applied for FAUNA in unrelated fields (pet care, cosmetics, audio hardware). They were seen in search results and not checked one by one.

## What this means, in plain words

- FAUNA the memory layer stores, updates, and returns data for software agents. That sits close to "storing, saving, updating, and syncing data" and "database management", which the second registration lists.
- A registration stays on the register whether or not the service runs. As a general rule in United States law, a mark can be treated as abandoned after three years without use, and the owner can answer that with evidence of use or of intent to resume. On these dates that question could not even be raised before mid-2028, and the open-source project is a possible answer to it. Whether any of that applies is a lawyer's question.
- The rule "publish as `fauna-memory`, never the bare name" protects package-registry names. It does not answer a trademark on the word itself.

## Not checked

- The Indian register (the official search needs a captcha), the European Union register, and the international (Madrid) register. No search result showed a filing by Fauna, Inc. there; that is not the same as a clean result.
- Unregistered (common-law) rights, domain names, and app stores.
- Candidate replacement names. The one free copy of the register that lists results by word blocks automated reads, and the block was respected. The official search at [tmsearch.uspto.gov](https://tmsearch.uspto.gov/) takes a few minutes by hand.

## Recommendation (the owner decides)

1. **Do not make anything public under the name FAUNA** (site, repository, package, post) until this is settled. The private repository, the code, and the internal documents can keep the name: nothing is offered to the public under it.
2. **Choose a different public name before the coming-soon page.** The launch plan already says the name changes before launch if this look says no. Earlier package-name checks found these free on npm on 2026-11-15: `fieldmark`, `cuemark`, `nutcache`, `jaycache`. None has had a trademark search yet. The field-notebook design does not depend on the word FAUNA; it depends on the notebook and the species plates.
3. **Or pay for one hour of a trademark lawyer** if keeping the name matters. That is new spend, so it needs the owner's approval under the $0 ceiling in PRD §0.
4. Either way, the coming-soon page planned for 2026-11-16 to 2026-11-22 waits for the name.
