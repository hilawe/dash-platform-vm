# Direction Decision 0, discovery manifest, version 6 (DRAFT, SHELVED)

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan.

Dated 2026-09-01. Companion to `docs/DIRECTION_DECISION_0_METHOD.md` version 10. This names WHERE to
search, WITH WHAT, HOW, and WHAT COUNTS AS ENOUGH, before any searching happens.

Version 6 folds the four-review round on version 9 and the owner amendments. A1 is the permanent
baseline, so the relationship axis is split into RESEARCH CONFLICT and ECOSYSTEM ROLE, matching the
amended executable `need_establishes_demand`, and the Freeze One materials still outstanding are named
in the method's final section.

Version 5 folded the remaining findings of the two-family review of version 8. Each corpus entry records
separate demand attributes matching the executable `need_establishes_demand`. Inaccessible developer
channels fail the community floor unless an archived
equivalent covering the frozen window is obtained. Named out-of-window needs are routed back through
outreach to test whether they remain current. The coverage floors are restated for a resolved result
now that the scalar capability headlines are gone. A concrete outreach question set is committed.

STATUS: DRAFT, and SHELVED on 2026-12-14 with the method by decision D-38. No searching has begun.
Freeze One would require the method and the outstanding materials named in its section on them.

Version 4 folds a two-family independent review of version 3. Conflicting sources are preserved as
branches rather than resolved to the weaker reading. The community channels gain an accessibility floor
so recording the developer chat inaccessible no longer passes a negative finding. Enumeration is
validated against an independent count. The search strings gain Platform-native vocabulary. And the
numeric coverage rules stop being restated in divergent prose. The OUTREACH coverage rule now has ONE
home, the executable `outreach_coverage_ok` in `tools/dd0/decision.py`, which this manifest points at as
CO-NORMATIVE rather than paraphrasing, because paraphrasing it is exactly how version 2's vacuous floor
and version 3's unsatisfiable floor each slipped in.

Its purpose is narrow and worth stating. A claim that demand is absent is only as strong as the search
behind it, and a search described afterwards cannot be distinguished from a search shaped to its result.
So the search is written down first, and departures from it become visible.

Version 3 folds the reproducibility findings of the independent review of version 2. The corpus it
produces feeds the method's classification matrix, where each entry becomes a sourced need with a
requirement vector.

## Identifier resolution, a precondition of FREEZE ONE

Every source carries an exact identifier and a RESOLUTION state.

| State | Meaning |
| --- | --- |
| **RECORDED** | The identifier appears in this project's committed record and is verified against it |
| **ASSERTED** | Written from knowledge and NOT confirmed to exist or to be current |
| **TO DISCOVER** | The identifier itself is not known and must be established before it can be searched |

FREEZE ONE DOES NOT COMPLETE UNTIL EVERY ENTRY IS RECORDED. Resolving means confirming the named
location exists, is reachable, and is the thing intended. It is a SOURCE-LIST VALIDATION pass. It reads
no content for evidence, records no corpus entry, and applies no search string, so it is not discovery.

**A CATEGORY IS NOT AN IDENTIFIER.** Version 2 marked rows such as quarterly recordings, published
minutes and client crates as sources while naming a class rather than its members. Changing such a row
to RECORDED requires ENUMERATING ITS MEMBERS as an explicit list committed with the manifest. A row
naming a container is resolved only when the container's contents are listed, and thereafter the list,
not the container, is the source. Where a container's contents change after freeze, the addition is an
amendment.

Any identifier that cannot be resolved is corrected or recorded INACCESSIBLE with its reason, and it
counts against coverage under the floor below.

**ENUMERATION IS VALIDATED, not asserted.** A reviewer noted that the 80 percent accessibility floor is
computed over the enumerated members, so under-enumerating a container silently shrinks the floor's own
denominator. For every container row, the committed member list is checked against an INDEPENDENT count
of the container's contents, meaning the number the source itself reports, for example the proposal
portal's own count of budget proposals in the window, or the repository's own count of matching issues.
The independent count and the enumerated count are both recorded, and a shortfall is reconciled or
recorded as a coverage limit before freeze. A list that names fewer members than the source reports is
not a resolved enumeration.

## The cutoff, frozen

CORRECTED in version 3. Version 2 recorded the cutoff when discovery began, so two executions of the
same approved manifest had different eligible universes.

**THE CUTOFF DATE IS SET AT FREEZE ONE** and committed with this manifest. The 24-month window runs
backwards from it. Anything discovered after the cutoff goes to an addendum and does not silently join
the corpus.

**Snapshot rule.** Search services change results retroactively, so a hit count taken today is not
reproducible tomorrow. Every result set is captured at retrieval as a stored artifact, meaning the query
issued, the retrieval timestamp, the full result list, and the hit count. Where a source offers a stable
archive or permalink, the archived form is captured. Where an item is later edited or deleted, the
captured form governs and the change is noted. The stored artifacts, not the live services, are the
corpus's evidentiary basis.

**Tool versions** used for retrieval are recorded, including client versions and any API version, since
a query's behavior depends on them.

## The age window, and the actively-pursued rule

The window is 24 MONTHS BACK FROM THE FROZEN CUTOFF for every source that carries dates.

An item OLDER than the window is IN SCOPE when it is STILL ACTIVELY PURSUED, meaning any of the
following occurs inside the window.

- A substantive comment, reopening, status change, commit, or linked pull request on the item.
- A later item referencing it as live rather than as history.
- A party naming it as current when approached under the outreach rule.

TIGHTENED in version 3. The review found the version 2 form over-included, since any in-window activity
qualified even when it recorded abandonment. The following do NOT establish active pursuit.

- Automated or bot activity, including stale-bot comments, automated closures, and dependency bumps.
- Activity whose content states the item is abandoned, obsolete, superseded or will not be done.
- Purely administrative relabeling, milestone moves, and transfers with no substantive content.

**Older and inactive is not the same as absent.** A need that went quiet because the platform could not
serve it is evidence, not noise, and excluding it by date would let the window manufacture an absence.
An out-of-window item whose content records a need is recorded in an OUT OF WINDOW register with its
date and provenance, reported alongside every finding so a reader sees what the window excluded. Where
the register is large, that is itself reported as a limitation of the window.

**Named out-of-window needs are routed back through outreach.** A review found that leaving a
still-relevant quiet need inert while a negative-leaning result issued was itself a manufactured
absence. So every out-of-window item that names a party is added to the outreach selection and asked,
under the same fixed question set, whether the need remains current. A party who confirms it current
brings the need into the corpus with a discovery mode of outreach. Silence does NOT reactivate it, the
old need and the failed revalidation both stay visible in the register, and a nonresponse is never read
as the need being gone.

## Sources, named individually

### Dash governance and proposals

| Source | Exact identifier | What is searched | Resolution |
| --- | --- | --- | --- |
| Dash governance objects, on-chain | `dash-cli gobject list`, then `gobject get <hash>` per object | Titles and payload bodies | ASSERTED |
| Dash proposal portal | `https://www.dashcentral.org/budget` and per-proposal pages | Titles, bodies, comment threads | ASSERTED |
| Dash Improvement Proposals | `https://github.com/dashpay/dips` | All DIP files, issues, pull requests | ASSERTED |
| Dash Core Group public reporting | Enumerated list of quarterly call recordings and summaries, committed at resolution | Reports and roadmaps | TO DISCOVER, enumeration required |
| Dash blog | `https://www.dash.org/blog/` | Development and roadmap posts | ASSERTED |
| Dash Trust Protectors reporting | Enumerated list of published minutes and reports, committed at resolution | Published reports | TO DISCOVER, enumeration required |

### Code and issue trackers

| Source | Exact identifier | What is searched | Resolution |
| --- | --- | --- | --- |
| Platform | `https://github.com/dashpay/platform` | Issues, pull requests, Discussions, and repository documents | ASSERTED |
| Core | `https://github.com/dashpay/dash` | Issues, pull requests, Discussions, and repository documents | ASSERTED |
| DIPs | `https://github.com/dashpay/dips` | Issues, pull requests, and DIP files | ASSERTED |
| GroveDB | `https://github.com/dashpay/grovedb` | Issues and pull requests | RECORDED |
| SDK dependants | Per the dependency-search queries below | Repository purpose and README | ASSERTED |

### Community channels

| Source | Exact identifier | What is searched | Resolution |
| --- | --- | --- | --- |
| Dash forum | `https://www.dash.org/forum/`, with the development and proposal section slugs enumerated at resolution | Threads in the enumerated sections | ASSERTED, enumeration required |
| Dash Discord | Invite target and the enumerated developer channel names, committed at resolution | Text search where history is accessible | TO DISCOVER, enumeration required |
| Dash subreddit | `https://www.reddit.com/r/dashpay/` | Posts flaired or titled for development | ASSERTED |

## Search strings

Each comma-separated term below is a SEPARATE QUERY, issued and recorded independently. A line groups
related terms for reading only and is never issued as one query.

- smart contract, smart contracts
- programmability, programmable
- scripting, script
- virtual machine, VM, WASM, WebAssembly
- custom logic, business logic, on-chain logic
- escrow, vesting, subscription, recurring payment, streaming payment
- multisig policy, spending policy, spending limit
- DAO, treasury automation, automated payout
- conditional transfer, atomic swap
- oracle, price feed
- token rules, transfer restriction, allowlist, denylist
- marketplace, order book, auction

The last group is deliberately application-shaped rather than technology-shaped, because a party
describing a need rarely names a virtual machine.

**Platform-native dialect**, added in version 4. A reviewer noted the first-pass strings were generic
and a need voiced only in Dash's own vocabulary could be missed entirely before the one-shot vocabulary
expansion ever ran, since expansion is seeded only after a listed term hits. These terms are searched
from the first pass, not left to expansion:

- data contract, document schema, document type
- state transition, special transaction
- DPNS, name registration, username
- DashPay, contact request, payment address
- credit pool, platform credits, top-up
- masternode voting, trigger, data trigger
- withdrawal, credit withdrawal

This list is not exhaustive of the dialect, and the vocabulary expansion pass still runs. It exists so a
cold miss on the local vocabulary cannot by itself manufacture an absence.

### Vocabulary is a known limit, with two mitigations

Exact-phrase searching misses needs expressed in unlisted vocabulary. Two rules reduce that, and neither
eliminates it, which is stated in every finding as a limitation.

**Reference following.** Every item retrieved is scanned for references to other items, meaning linked
issues, cross-referenced proposals, named projects, and cited discussions. Every referenced item is
retrieved and assessed even when no search string matches it. Following continues to a depth of two from
any retrieved item, and the depth reached is recorded.

**Vocabulary expansion, once and recorded.** After the first full pass, the terms actually used by
retrieved items to describe application needs are extracted, and any term appearing in two or more
independent items and not already listed is added as an amendment, then applied to every source. This
runs ONCE, its additions are recorded with the items that motivated them, and it may not be repeated
selectively on sources that gave unwelcome results.

## Exact query procedures

Recorded so a second searcher issues the same queries rather than an equivalent-sounding set.

**GitHub, per repository and per search string S.** Three scopes, since version 2 claimed issues and
discussions while specifying issues and pull requests.

    repo:<owner>/<repo> is:issue "S"
    repo:<owner>/<repo> is:pr "S"
    repo:<owner>/<repo> "S"        (code and document scope)

Discussions are not covered by the search qualifiers above and are retrieved separately through the
repository's Discussions listing, paginated in full and searched in the captured text.

**Repository documents.** DIP files and specification documents are retrieved in full and searched
locally rather than through the hosted search, since hosted code search omits some file types.

**Date filtering is NOT applied in the query.** The full result set is retrieved and the window is
applied afterwards, so the actively-pursued rule and the out-of-window register can see items a
date-filtered query would hide.

**Pagination.** Every query is paginated to exhaustion. A truncated result set is recorded as
INACCESSIBLE for that query with the limit encountered, never silently accepted as complete.

**Non-GitHub sources.** Each requires its own recorded procedure, produced at identifier resolution and
committed with the manifest, covering how the source is queried, how results are paginated, how the
captured artifact is stored, and what the source's own search cannot reach. Sources needing this are the
governance objects, the proposal portal, the blog, the enumerated reports and recordings, the forum,
Discord, Reddit, the package registries and the dependency graphs. A source whose procedure is not
written before freeze is recorded INACCESSIBLE rather than searched improvisationally.

## Dependency-search queries

| Ecosystem | Package identifier | Query | Resolution |
| --- | --- | --- | --- |
| npm | `dash`, the official JavaScript SDK, version 7.0.0 used by this project's Phase 0 load harness | Registry dependants listing, paginated in full | RECORDED |
| npm | `dash-platform-sdk`, the community SDK at `https://github.com/pshenmic/dash-platform-sdk` | Registry dependants listing | ASSERTED |
| GitHub | `dashpay/platform` | Dependency graph "Used by" listing, paginated in full | ASSERTED |
| Rust | Dash Platform client crates, enumerated at resolution | crates.io reverse dependencies | TO DISCOVER, enumeration required |

A dependant repository enters the corpus only on its own recorded purpose. Depending on an SDK is not a
statement of need for programmability.

Private and unpublished work is invisible to every query above. That is a stated limit of the dependency
route, and the outreach rule is the only partial mitigation.

## Corpus construction rules

NEW in version 3. The review found that classification, splitting, merging and confidence assignment
were entirely at the searcher's discretion, so two searchers could produce different corpora from the
same material.

**What counts as a need.** An item yields a corpus entry when it describes an APPLICATION OR CAPABILITY
SOMEONE WANTS TO EXIST, with enough detail to record at least one mandatory requirement-vector property.
The following do NOT yield entries and are recorded as assessed-and-excluded with the reason. General
advocacy with no application described. Questions about whether a capability exists, unless the asker
states a use for it. Commentary on other platforms. Restatements of an entry already recorded, which are
attached to it as corroboration instead.

**Splitting.** One item yields MORE THAN ONE entry when it describes applications with DIFFERENT
mandatory requirement vectors. Applications differing only in subject matter, while sharing their
requirement vector, are ONE entry with the variants listed.

**Merging.** Two entries merge when their mandatory requirement vectors are identical AND they describe
the same application. Merged entries retain every source and take the HIGHEST provenance and the
HIGHEST confidence among them, with the basis recorded.

**Conflicting sources.** Where sources disagree about a need's requirements, BOTH readings are preserved
as separate BRANCHES on the entry, and neither is discarded. Version 3 said the entry takes the WEAKER
reading, which a reviewer showed is a downward bias, since a low-confidence source describing an
application trivially could strip a mandatory property a stronger source established. Version 4 removes
that rule. The finding procedure carries the branches through classification, and if the competing
readings would produce different minimal configurations the result is INCONCLUSIVE rather than resolved
toward either. Where confidence and provenance clearly distinguish the readings, the stronger is
reported as primary and the weaker retained as the alternative, but a low-confidence source never erases
a mandatory property supported by stronger evidence.

**Three demand attributes, recorded separately.** Version 4 recorded independence as a single axis and
tied it to how a need was found, which the review showed made outreach unable to establish demand.
Version 5 records three separate attributes per entry, matching the method and its executable
`need_establishes_demand`.

- DISCOVERY MODE, either a search result or direct outreach. This is how the entry was found and never
  by itself disqualifies it.
- RESEARCH CONFLICT, whether the source has a direct tie to this research, its author, funder or
  sponsor. A need with a research conflict requires corroboration OUTSIDE that relationship before it
  may alone change the result. This is the anti-capture axis.
- ECOSYSTEM ROLE, the source's role in the wider Dash ecosystem, recorded and NEVER disqualifying, so
  the developers and organizations most likely to have real needs are not discounted. Version 5's
  single "adjacent" value is replaced by these two axes, since a reviewer showed that treating every
  non-independent source like a sponsor conflict would discount genuine ecosystem demand.
- COMMITMENT, either building, requesting, or opinion only. A building claim requires evidence such as
  code, funding, an existing project, or a concrete on-record commitment.

Confidence follows the method's definitions and is recorded with the SPECIFIC UNCERTAINTY, never a bare
label. Whether a single entry may alone change the configuration result is decided by the executable
`need_establishes_demand` over these attributes, co-normative with it. A need with a research conflict
needs corroboration outside that relationship before it alone changes the result, while an ecosystem
participant with no such conflict is not discounted.

## Outreach mechanics

NEW in version 3, since version 2 named a selection rule and left every mechanic open.

**Selection**, applied mechanically.

1. Every party with a Dash governance proposal in the window mentioning any search string.
2. Every party with a public repository depending on a Dash Platform SDK with ACTIVITY in the window,
   where activity means a commit, release, or issue authored by the repository's maintainers. Automated
   commits and dependency bumps do not count.
3. Every party named in a DIP as an INTERESTED IMPLEMENTER, meaning named in the DIP text or its pull
   request as intending to build, deploy or operate what the DIP describes. Reviewers, commenters and
   authors acting only as specification writers are not selected on this ground.

The actively-pursued rule applies to selection, so a party whose proposal predates the window but who
remains active on it inside the window is selected.

**Party identity.** A party is an organization, or an individual where no organization is named. Several
accounts belonging to one party are one party, and the basis for treating them as one is recorded.
Duplicates are consolidated before the response rate is computed.

**Contact method.** The public channel the party themselves used, in this order of preference: the
repository or proposal thread where they are active, then a publicly listed contact address. No private
channel is used and no third party is asked to relay.

**The question set is FIXED and identical for every party**, committed here so two executions ask the
same thing. It does not describe any capability family, does not name an engine, and does not ask
whether they want programmability, since that question supplies its own answer. The questions:

1. What are you building or planning to build on Dash Platform, or what would you build if you could?
2. What does that application need the Platform to do that it does not do today? Describe the behavior,
   not a technology.
3. Who must be able to create, run, change, or stop that behavior, and how quickly must new behavior
   reach production once you decide on it?
4. Does anything about it have to be guaranteed impossible or forbidden by construction?
5. Is there code, a funded plan, a running deployment, or a public commitment we can point to?
6. Does the current Platform already serve this need, and if not, what specifically blocks it?

Question 5 establishes the commitment attribute, question 3 the authority and deployment-timing
requirements, question 4 the exclusion properties. The wording is frozen with the manifest and any
change is a versioned amendment.

**Response period and follow-up.** One approach, then one follow-up after 14 days, then a final wait of
14 days. A party who has not responded 28 days after first contact is recorded NO RESPONSE. Response
periods run against the frozen cutoff and are reported.

**A nonresponse is never an absence of need.** Silence is not an answer.

## Minimum coverage for a NEGATIVE finding

Any RESOLVED result that asserts an upper bound on required capability, meaning its minimal covering set
contains a cover using no more than the current Platform or a finite native catalog, or more generally
any claim that no adequately sourced need requires capability beyond some family, requires ALL of the
following. Coverage is required for every RESOLVED result that makes such a claim, since there is no
scalar headline to gate on.

1. Every source in the governance and code sections searched, or recorded INACCESSIBLE with a reason.
2. Every search string applied to every ACCESSIBLE source, with hit counts recorded including zeros.
3. Reference following applied to depth two, and the vocabulary expansion pass completed.
4. The outreach rule applied in full, with every selected party approached and given one follow-up.
5. The community channels searched or recorded inaccessible.
6. **THE GOVERNANCE-AND-CODE ACCESSIBILITY FLOOR.** At least 80 percent of the enumerated sources in the
   governance and code sections, counted individually after enumeration, actually searched rather than
   recorded INACCESSIBLE. Both trackers for Platform and Core must be among those searched.
7. **THE COMMUNITY ACCESSIBILITY FLOOR.** At least half of the enumerated community-channel sources
   actually searched rather than recorded INACCESSIBLE, and the developer chat specifically must EITHER
   be searched OR be covered by an ARCHIVED EQUIVALENT spanning the frozen window, meaning a stored or
   third-party archive of that channel's developer discussion over the same dates. A review found the
   version 4 form left a loophole, since a trivial excuse such as a lost password or a rate limit passed
   the floor without anyone reading where developers talk. An inaccessibility reason no longer passes on
   its own. Either the channel is searched, or an archive covering the window is obtained and searched,
   or the coverage is inadequate for an absence claim.
8. **THE OUTREACH FLOOR**, defined by the executable `outreach_coverage_ok` and CO-NORMATIVE with it.
   In intent: where the selection rule yields zero parties, the frame counts only if the accessibility
   floors and every selection procedure were completed; one to four parties require every one to respond
   or explicitly decline; five or more require at least 60 percent. This scales to the enumerated frame,
   so a genuine census of a small population reaches a finding while a thin sample of a large one does
   not. The exact behavior is the code, and any divergence between this description and the code blocks
   a finding until reconciled.

CORRECTED across versions. Version 2's conditions could all be met vacuously, by marking every source
INACCESSIBLE and approaching nobody. Version 3 added hard floors but stated the outreach floor as a flat
five-party minimum, which made a negative finding impossible for an ecosystem that genuinely holds
fewer, converting a fact about the world into an artifact of the method. Version 4 moves the outreach
numeric rule into the executable function so it has one home, adds the community floor, and keeps the
principle that an unperformed check never yields an affirmative result.

## What thin coverage does and does not weaken

The asymmetry applies to EXISTENCE claims, not to comparative or minimality ones.

- **An existence claim** says a need is real. One good instance establishes it, and unsearched territory
  does not undo it.
- **A minimality claim** says a particular family is the minimum sufficient one. It rests on the whole
  corpus, because a frontier depends on which needs exist. An unsearched source can add a need that
  raises the frontier.

Every finding except a bare existence record is a minimality claim, so every named finding except
INCONCLUSIVE requires adequate coverage. A well-sourced need found under thin coverage is recorded as an
established need, and the finding is INCONCLUSIVE until coverage is adequate. Proving presence needs one
good instance. Establishing a frontier needs a thorough search, and so does proving absence.

## Comparable applications elsewhere, DEFERRED UNTIL AFTER FREEZE TWO

No external application catalog is consulted before FREEZE TWO. Browsing catalogs of what other
platforms host, while assembling the corpus, seeds it with need shapes from those platforms, and such a
shape is indistinguishable afterwards from one a Dash party raised. A label does not prevent that.

After FREEZE TWO, external comparables may be consulted for ONE purpose, which is to characterize the
maturity and implementation requirements of needs ALREADY IN the frozen corpus. They cannot add an
entry, change a provenance, or introduce a need. Every consultation is recorded against the frozen entry
it characterizes.

## Amendment

Adding a source, a search string, or an outreach criterion after freeze requires a versioned amendment
stating what was missed and why. The vocabulary expansion pass is a pre-authorized amendment of this
kind and is recorded as one. Amending is expected and fine. Amending silently is what this document
prevents.

## What this manifest does not do

It does not say what the corpus will contain, and it does not anticipate the finding. It does not rank
sources by expected usefulness, since ranking by expectation is how a search finds what it went looking
for.
