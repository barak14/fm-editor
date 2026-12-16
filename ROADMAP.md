# fm-exporter Roadmap

High-level feature backlog. Prioritize finding and browsing the save's entities over player templates; there is no fixed order among the new entity types below.

Scope expanded on 2026-10-30 using the [FMLE26 advertised feature overview and release history](https://www.fmscout.com/a-fm-live-editor-26.html) as a capability checklist, not a UI specification. New entries describe target coverage, not verified support. Existing checkmarks are historical; this update does not re-verify mappings or certify parity. Partially implemented areas list the remaining scope. Licensing, distribution, performance claims and patch-support promises are not feature requirements.

Scope expanded again on 2026-10-31 from FMRTE 27 screenshots (club information, kits, tactics, player information and statistics pages), also as a capability checklist. Field values shown by another editor can be recorded with their source and marked not checked here.

New memory fields need a recorded source (our own research, a contributor or another editor's published offsets), paired schema/layout documentation, and live verification where the build is available here. Every write, including bulk actions and recurring freezes, must pass through the acknowledged-write/undo path. FM24/FM26/FM27 coverage must be stated explicitly rather than assumed.

---

## UI / UX

### Workspace direction and remaining work

The current UI groups the sidebar, separates connection controls, places Undo/history in the editing toolbar, uses bordered identity/attribute sections and aligns shared profile fields. Staged Apply, richer change review, new entity types and the broader visual-system work below remain backlog, not implemented features.

- **Grouped left navigation** — Retain the left sidebar as a useful, familiar navigation pattern. Group destinations into Browse (players, staff, clubs and future nations/stadiums), Workspace (future shortlists/comparisons) and Tools; keep connection status in a compact, separate block. Show only implemented destinations. Differentiate through grouping, hierarchy and styling rather than removing conventional navigation.
- **Task-focused profiles** — Give identity and key facts a clear summary, then group editing into focused sections such as Attributes, Career & Contract, and Relationships. Keep tabs and dense attribute grids where useful, but develop our own section hierarchy, spacing and field presentation instead of reproducing another editor's form arrangement.
  *Progress:* player attributes now stack category cards independently to reduce empty row gaps. Positions & Traits uses a viewport-sized pitch beside scrolling traits on wide views and stacks on narrow views; the broader profile hierarchy remains backlog.
- **Change-review panel** — Show entity, field, original value, proposed value and write state in one dedicated review surface. Review, Apply and Undo belong here rather than in a left-hand stack of global actions. Use text/state icons as well as colour, not red/green field borders alone.
- **Own visual system** — Develop typography, spacing, neutral surfaces, a restrained accent palette and consistent icons together. Give tables, row selection, filter chips, section headers and editable controls a coherent identity. Differentiate through hierarchy and interaction, not merely a replacement accent colour; include light/dark themes, keyboard access and readable contrast.
- **Prototype before replacing** — Review player search → inspect → edit → apply → undo and club → finances at desktop and narrow widths, retaining grouped left navigation. An adjacent inspector is an optional layout to evaluate, not a requirement; full-width profiles and entity tabs remain valid. Agree the layout before implementation; keep the existing live-write behaviour explicit until staging is built.

### Workflow and preferences

- ✓ **UI scale slider** — Replace the 3 discrete scale settings with a slider on the main UI. Controls window content scaling, with an optional mode to scale the whole screen.
- **Navigation shortcuts on human manager screen** — Extra buttons to jump directly to the club or nation the manager belongs to.
- **Integrated advanced search** — Keep filters and results together within each entity's browsing workspace rather than a separate destination; the exact layout follows the workspace prototype.
- **Lock screens during DB load** — Prevent any screen from being selected or edited while the database is loading.
- ✓ **Reload on tab switch** — Option to refresh screen data (player/staff/club info) when switching between tabs.
- **Enhanced settings screen** — Rework the settings UI for clarity and extensibility.
- **Staged edits / explicit Apply** — Buffer proposed edits locally and write to the attached game's process memory only on Apply, with validation and undo. This is not writing a save file: saving the game to disk remains FM's responsibility. Current editing is immediate; see [the UI guide](docs/ui-guide.md).
- **Global entity search / quick switcher** — Find players, staff, clubs and, once supported, nations and stadiums from any view, with keyboard navigation.
- **Navigation continuity** — Preserve result selection, scroll position and profile section when moving between entities; build on existing Back/Forward and retained filters.
- **Theme refinement** — Carry existing Dark, Light and Dark Blue choices into the new visual system; preserve UI scaling and display preferences.
- **Session change history** — *Progress:* structured in-memory audit rows show entity/field identity, human before/after values, attempts, warnings and pending/applied/refused/unconfirmed/undone states. Logical date/mirror actions support chronological Undo with partial-failure reporting. Closed-session reports have no reusable Undo or navigation authority. Redo, export, and pending-edit discard with staged Apply remain future work; history is not persisted across editor restarts.

## List Views / Columns

- **Reload future transfers on open** — Option to re-fetch future transfer data each time that screen is opened.
- **Multi-select players and staff** — Allow multi-selection in list views for bulk actions.
- **Right-click context menu** — Context menu on players, staff, and clubs in the main list view to run actions (e.g. edit, add to shortlist, navigate to club/nation) without opening the detail panel.
- ✓ **CA/PA rating columns for players** — Add Current Ability and Potential Ability as visible columns in the player list.
- **Resizeable columns with auto-size** — All list view columns should be resizeable, with a double-click or button to auto-fit column width to content.
- ✓ **Fixed column widths** — Prevent long names or values from pushing columns out of alignment; enforce a max width with truncation/tooltip.
- **Customisable columns per view** — Let the user choose which columns are shown and in what order for each list view (players, staff, clubs).

## Localisation

- **UI language** — Allow the editor interface to be displayed in different languages.
- **Currency format** — Let the user choose their preferred currency and display format for wages, transfer values, and finances (e.g. £, €, $, with regional formatting).
- ✓ **Wage period display** — Show wages as weekly, monthly, or yearly — user preference. FM stores weekly internally; the editor converts for display.

## Data Entry / FM Binary

- ✓ **FM binary version dialog** — If the FM path is non-standard, prompt the user for the binary version. Alternatively, decode the version automatically from the DLL if not already done.

## Player Data

- **Nationality / international eligibility** — Edit primary and secondary nationality and which national team a player can represent. *Progress:* primary nationality name is shown read-only on FM24/FM27 (`p_nationality`); FM26 has only the nation pointer. FM27 Steam shows other nationalities read-only. Editing, eligibility and "declared for nation" status remain.
- **Injury management** — View active injuries, heal them instantly, set injury type and estimated recovery time. *Progress:* FM27 Steam lists injuries and has **Heal** (write and Undo verified live on 2026-10-31). Setting injury type or recovery time remains.
- **Player condition** — Show and restore fitness, match sharpness and jadedness. *Progress:* the FM27 schema maps fitness (`+0x25C`, also known as match exercise), sharpness (`+0x258`) and signed jadedness (`+0x25A`), not checked here. FM24 has a sharpness lead at `+0x1F4` (0–10000; FM's bands step with it across 24 Brighton players).
- **Player morale** — Set morale for individual players or an entire squad. *Progress:* FM27 Steam edits individual morale (`+0x26C`, level 1–20; all 20 Spurs witnesses matched FM's Morale column; write and Undo verified live). FM24 Steam edits individual morale too (`+0x25F`, same 1–20 level; 24 Brighton witnesses; write and Undo verified live). Squad-wide changes and FM26 remain.
- **View and remove player unhappiness concerns** — Inspect active concerns (for example, wanting a new contract or more first-team football) and remove a selected concern without having to satisfy the demand. This is separate from boosting morale or changing squad status. Investigate related promises and teammates supporting a complaint separately; do not assume removing the original concern clears the squad reaction. Require per-build verification and undo for every removal. FM's profile "Happiness" box is a different measure from morale. *Not started.*
  FM27 maps signed contract and playing-time happiness scores, not checked here. The scores do not identify individual concerns.
- **Promises** — View promises made to a player (playing time, signings, future squad status) and their deadlines; consider removing or fulfilling them. *Not started.*
- **Market value / transfer value** — View and edit what the game thinks a player is worth. *Progress:* FM27 Steam shows and edits transfer value (`+0x234`, six witnesses within FM's displayed range; write verified live on 2026-10-31). FM27 Steam also edits the asking price (`+0x238`, -1 = Unspecified; read and write verified live on 2026-11-01). FM24 is unmapped.
- **Squad numbers** — Extend existing player contract shirt-number editing to the squad workflow. *Progress:* per-player editing works on FM24/FM27; FM26 squad number and squad status are mapped and editable (read and write with Undo verified live on 2026-11-01); no squad-level workflow yet.
- **Contract details** — Extend existing wage, expiry, squad-status and squad-number editing with release/bonus clauses, loyalty bonuses and transfer status; show interested clubs and transfer proposals where verified. *Progress:* FM27 Steam edits transfer/loan listing (with listing date) and bonus/fee clause amounts (all verified live on 2026-10-31). Loyalty bonuses (FM's contract page shows "Remaining Loyalty Bonus"), release clauses, interested clubs and transfer proposals remain.
- **International record** — View caps and goals for national teams (read-only to start). *Progress:* read-only caps/goals shown on FM24 and FM27 (plus U21 caps/goals on FM27); FM26 is unmapped. International retirement and "remove international withdrawal" remain.
- **Ban / suspension removal** — Clear active bans and suspensions. *Progress:* FM27 Steam lists suspensions and holidays and has **Lift ban** for date-based suspensions (verified live on 2026-10-31). Once a game day passes, FM deletes the expired entry, so the lift cannot be undone; the UI should say so before writing.
- **Complete player profile coverage** — Extend current attributes, CA/PA, positions, traits, personality, reputation and personal details with happiness, career plans, languages and favourite/disliked clubs and people. *Progress:* height, date of birth, appearance (ethnicity, skin tone, hair) and, on FM27 Steam, favoured clubs (reason labels corrected 2026-11-01) and languages (read-only) are covered. FM27 Steam edits first, last and common names by picking an existing name (shared name records; save/reload verified). Still missing: names that do not yet exist in the save, full-name and shirt-name editing (the shirt-name string at `+0xF0` is a lead), body type, days in country, career plans, language editing, disliked clubs/people, preferred moves and scout knowledge.
- **Registration and work permits** — Player registration (including continental competition registration), trained-in-club/nation status, work-permit eligibility and nation-specific rules such as Italy's non-EU treatment; distinguish these from nationality rules and club registration limits. *Not started.*
- **Attribute freeze** — Optional player/staff attribute maintenance, with explicit scope, stop controls, undo semantics and safe detach/reconnect behaviour; never an invisible background writer. *Not started.*
- **Role ratings and recommended CA** — Show how well a player suits a selected role (key/preferable attributes highlighted), a role-suitability rating, and the CA his attributes imply. Read-only analysis first; any "set role attributes" preset is a bulk write under the bulk-edit safeguards. *Not started.*
- **Player attribute comparison** — Read-only comparison selected from player profiles, with named columns, coloured grouped attributes and available age, CA/PA, wage and expiry context. *Progress:* first comparison implemented using existing build schemas; no list multi-selection, season statistics, role-weighted comparison or automatic refresh.
- **Player statistics** — Season statistics by competition (appearances, minutes, goals, clean sheets, ratings), with comparisons against players in the same position and league rankings per statistic. Read-only. *Not started.*

## Human Managers & Staff

- **Human-manager actions** — Unsackable status, registration outside normal windows, manager stats and relationships, and moves to another club or a national team. Expose only operations whose effects and undo can be verified.
- **Staff profile coverage** — Extend current attributes, CA/PA, reputation, personal information and contracts with coaching licences, roles, scouting knowledge, tendencies, preferred formations and relationships; handle player/staff hybrid records explicitly. *Progress:* FM27 Steam shows staff role ratings again (read-only; pointer +0x1D0 checked against every employed staff member's job and FM's Preferred Jobs icons) and has DOB checked against FM profiles; staff CA/PA and reputation are memory-checked only, because FM27 shows no staff CA/PA and only reputation words. FM's separate Preferred Jobs list is unmapped. FM27 Steam also shows, read-only, each staff member's languages, coaching licence and preferred in/out-of-possession formations (14 witnessed formation IDs; unknown IDs show as "Formation #N"); tactical style, tendencies and relationships remain.
  FM27's standard coaching, data analysis and tactical-style coverage now includes additional source-mapped ratings; human-manager-only ratings still need a dedicated read path.

## Club Data

- **Finances** — View and edit bank balance, transfer budget, and wage budget. *Progress:* FM27 Steam edits balance and transfer budget (both writes verified live); wage budget and current wage total are read-only because which of two equal budget fields is this season's is unsettled. FM24 Steam maps balance, transfer budget and wage budget as editable (transfer budget writes verified in game on Spurs and Brighton; balance and wage budget writes not yet checked) and shows current spending and next season's minimum transfer budget read-only.
  FM27 also shows the signed season transfer budget read-only (`finance+0x7C8`), not checked here.
- **Facilities** — Training ground rating, youth facilities, stadium capacity. *Progress:* FM27 Steam edits training, youth facilities, academy coaching (both copies; write verified live), youth recruitment and corporate facilities. Youth importance is source-mapped in FM27 but not shown; stadium capacity is read-only.
  FM27 27.1 uses the source-mapped corporate facilities byte at `finance+0x8AD`, not checked here.
- **Board expectations** — Set what the board wants from the current season.
- **Squad registration** — Manage FFP squad slots (affects European competition eligibility).
- **Affiliations** — Set up and edit feeder club relationships.
- **Club finances and income depth** — Extend budget editing with income streams, debts/loans, ticket and season-ticket data, scouting budget and range, initial season budget, and transfer clauses.
  FM27 now has schema mappings for transfer revenue share, maximum wage, stadium rental and embargo details, not checked here or shown in the UI.
- **Ownership and staffing** — Ownership type/status, chairperson title and status, benefactor settings, takeover controls and extra staff allowances (coaches, physios, sports scientists, analysts, scouts per senior/U23/U19 team).
  FM27 now has schema mappings for ownership type, chairperson title, chairman status and rich benefactor, not checked here or shown in the UI.
- **Club relationships and identity** — Favourite/rival club and person relationships, supporters, attendance (average/minimum/maximum), season-ticket holders, social-media followers, club status (professional/semi-pro), club morale, club colours and custom-logo permission; kit editing is tracked under Entities. *Progress:* FM27 Steam shows the club's nation, supporter profile/attributes, season tickets and social followers read-only.
  FM27 club morale is source-mapped but not shown; club status and colours lack consistent coverage across the imported Windows profiles.
- **Club vision and tactics** — Extend board expectations with club vision and tactical attributes/preferred formations.
- **Club tactics view** — Show a club's current tactic: in-possession and out-of-possession shapes, the player and role in each slot with a suitability rating, starting eleven and substitutes. Read-only first; complements the existing Best XI planner. *Not started.*
- **Regional divisions** — View and edit the regional division a club is placed in, where the league system uses them. *Not started.*

## Entities

**Priority: entity discovery and browsing.** Add **Nations, Competitions, Awards,
Officials and Stadiums** as searchable entity types before reusable player
templates. Start read-only: enumerate records from the attached save, expose
verified names/UIDs and basic profiles, and resolve related links by object
identity. Aim for complete entity lists, not just records reachable through the
currently loaded players or clubs; label incomplete coverage honestly. Editing
comes later, field by field, with the per-build evidence and Undo requirements
above. These are planned capabilities, not currently supported pages.

- **Nation discovery** — Enumerate and search nations, with identity-backed profiles and links from existing nationality/club-nation data. Currently displayed nation names are not a complete nation entity model. Broader nation rules and national-team coverage are tracked below.
- **Competition discovery** — Enumerate and search leagues, cups and other competitions; add basic profiles and participant/related-entity links where verified. Competition browsing is separate from the match-result and table editing backlog below.
- **Award discovery** — Enumerate and search award definitions; show recipients and history only where separately mapped and verified. No award entity model is currently implemented.
- **Official discovery** — Enumerate and search referees and other match officials, with supported profile details. Verify their record types and relationships rather than assuming ordinary staff records provide an officials model.
- **Stadium discovery and support** — Start with a read-only, searchable directory of independent stadium records, including grounds not linked to a currently loaded club. Existing club-ground details and FM24/FM26 stadium schemas are a foundation, not a complete browser. FM27 now has source-mapped pitch fields, dates and other stadium details, not checked here; the club Stadium tab adds only the environment code. Directory discovery, stands and further UI work remain.
- **Team kit editing** — Change kit colours, types and styles, with previews, for clubs and national teams. Cover home, away, third and goalkeeper kits; each item (shirt, shorts, socks, text, icon) has a style, foreground, background, outline and number colours, and may be specific to a competition or season. Allow adding, duplicating and removing items, and allowing or disallowing licensed kits. *Not started:* no kit data is mapped on any build.

## Nations & National Teams

- **Nation profiles and rules** — Nationality waiting periods, dual-nationality rules, reputation, FIFA ranking points, FA settings and youth rating.
- **Nation environment and relationships** — Attendance, languages and rival nations; national kits are tracked under Entities.
- **Men's and women's national teams** — Expose and distinguish both sets of data where supported, including national-squad selection for bulk actions. Do not assume the same record layout.

## Search

- **Advanced staff search** — Expanded search for staff with filterable attributes.
- **Advanced club search** — Expanded search for clubs with filterable attributes.
- **Advanced player search coverage** — Extend existing live Name/UID and attribute filters with verified profile/contract criteria and useful sortable result data.
- **New entity search** — Live Name/UID filtering for nations, competitions, awards, officials and stadiums as their loaders and identities become supported. Add verified advanced filters incrementally and use the same interaction rules as existing player/staff/club searches.

## Shortlists & Transfers

- **Shortlist export** — Build shortlists of players and export them for import into FM24/FM26.
- **Shortlist loading** — Load existing FM shortlist files into the editor.
- **View future transfers** — Button/screen to browse scheduled future transfers.
- **View player retirements** — Button/screen to browse players due to retire.
- **Contract and transfer operations** — Move players, staff and human managers to clubs; arrange player loans, sign free agents, cancel loans/future transfers and release on a free. Verify linked records and reversible effects, not just a club-pointer change; manager national-team moves are tracked above.
- **Retirement controls** — Inspect and edit retirement plans/status, including international retirement where verified.

## Competition & World State

- **Match result editing** — Change the score of a completed match. For researchers and the morally flexible.
- **League table manipulation** — Add/remove points and adjust goal difference for any club.
- **Media predictions** — Set or change pre-season expected league finish.
- **Advance season date** — Skip to a specific date in the game calendar.

## Power User / Bulk Actions

- **Bulk edit** — Select search results or a club/national squad, preview affected entities and apply selected field changes. Report partial failures individually and support undo for confirmed writes.
- **Comparison view** — Open two players side by side for direct attribute comparison.
- **Player history** — View career stats, clubs, and loan history (read-only); consider adding a history entry where FM supports it.
- **Hidden attributes in search columns** — Expose consistency, important matches, etc. as filterable/sortable columns in the player list.
- **Clone player profile** — Copy selected attributes, CA/PA, personality, hidden attributes, positions and traits to one or many players. Preview the copied fields; do not clone identity or contracts implicitly.
- **Swap players** — Exchange two players' clubs or national-team call-ups as one reversible operation; verify every linked record. *Not started.*
- **Reusable player templates (low priority)** — Save named sets of attributes, positions and traits, then apply them across players and saves; validate against the target version's supported fields. A "wonderkid" template (high PA, young-player attributes) is one preset. Defer until the higher-priority entity-discovery/browser coverage above.
- **Instant player and squad actions** — Heal injuries, restore fitness, remove bans, boost morale and inspire players; maximize team cohesion and tactical familiarity. Support individual, club-squad and national-squad scope where appropriate, using the same preview/undo safeguards as bulk editing. *Progress:* individual Heal, Lift ban and morale exist on FM27 Steam; squad scope, fitness, inspire, cohesion and tactical familiarity remain.
- **Favourites** — Pin players, staff and clubs for quick access across sessions of the same save. *Not started.*

## Image / Face Support

- ✓ **Player face image in editor** — Show the player's face pack PNG in the player panel when a player is selected. UID is already mapped (`p_uid` at `+0x0294`). Needs: `egui_extras` image loader, a configurable face pack directory in settings, and a silhouette fallback when no image exists. Low effort.
- **Regen face packs (NewGAN, NG_Regens)** — Assign faces from a regen pack to generated players and staff, for FM24, FM26 and FM27 (Windows and Proton). Read each regen's UID, nationality, ethnicity/skin tone and DOB from memory, pick a face from the matching pack category, and write the UID→face `config.xml` in the pack's own folder (never edit the user's other graphics configs). Needs:
  - **Per-version folder layout** — Packs ship faces in per-region subfolders (e.g. European, South American). FM24 loaded subfolder faces from one pack-root `config.xml` with relative paths (NewGAN: `from="Central European/GER833"`). FM26 was reported to have trouble with this; the working FM26 install (NG_Regens, Dec 2025) wrote every mapping twice — a pack-root config with `Sub/File` paths *and* a `config.xml` in each region folder with bare, category-unique file names (`PP5CentralEurope3231`) — while an earlier root-level config with bare NewGAN names (`IRN34`, no files beside it) appears to be a failed attempt. Which form FM26 actually honours is unconfirmed: test one face per form on FM26 (root path, per-folder bare name) before choosing; check FM27 the same way. Every form maps to `graphics/pictures/person/r-<UID>/portrait`.
  - **Category mapping per pack** — Map FM's ethnicity, skin tone and nationality to each pack's categories as data, not code.
  - **Regen detection** — Research how to tell generated people from real ones (UID range, missing real face, a record flag).
  - **Recycled UIDs** — FM reuses UIDs (aggressively in FM26). Store UID + DOB + nationality per assignment and reassign when they change.
  - **Rescan workflow** — New youth intakes may only appear in memory after the save is reloaded; guide the user through reload → rescan → reload skin.
  - **Field coverage** — FM27 has UID, nationality, ethnicity and skin tone mapped; FM26 lacks ethnicity/skin tone; FM24 lacks nationality and appearance (FM27€0 leads exist).

## Release & Distribution

Release work is complete (2026-10-30); see [the packaging guide](docs/releases.md) and [native packaging](docs/native-packages.md).

- ✓ **Windows/Linux CI** — Native x86-64 workflow runs locked compile/tests and release builds, plus disconnected startup checks. Hosted job results are the evidence for each platform, not a Linux build alone.
- ✓ **Portable test archives** — Windows ZIP and Linux tar.gz packaging includes the editor, tracked documentation, matching application source and SHA-256 checksums. The Linux baseline is Ubuntu 22.04; no system permissions are changed automatically.
- ✓ **Native Windows/Arch packages** — A per-user, unsigned Windows installer and pinned Arch `fm-exporter-bin` recipe wrap existing portable release binaries. See [native packaging](docs/native-packages.md).
- ✓ **GitHub release workflow** — Manual test builds as Actions artifacts, then a version-tagged release checked against Cargo's version with archives/checksums attached.
- ✓ **Distribution and source compliance** — Bundled dependency notices and corresponding source for the released version; local settings, MCP configuration, debug binaries and private research kept out of release archives.
- ✓ **Packaged-app smoke tests** — Extract/install and launch the packages on Windows/Linux, then check attachment, one edit and Undo against supported builds. State untested coverage, especially Game Pass, in release notes.
- **Automatic updates and code signing** — Future work.

## Export

- **Export to JSON or SQLite** — Dump the loaded database (or a selection) to JSON or a SQLite file.

---

*Last updated: 2026-10-31*
*Historical completion markers retained; expanded scope is not a new completion audit. Player Data progress notes reflect a code review on 2026-10-30, not live verification.*
