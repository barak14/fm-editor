# FM27 Memory Layout

Bring-up started 2026-10-30 against a fresh FM27 save (day 1 of the first
season) under Proton. The code is the source of truth (`src/fields/fm27/`);
this file holds the discovery context, witnesses and what is still unverified.

`src/fields/fm27/` began as a copy of the FM26 (2026-10 patch) schema. Only the
items listed under "Verified" below have been checked against FM27; every other
offset is inherited from [FM26](../fm26/memory-layout.md) and unverified.

## Module

FM27 is a Unity build like FM26: game logic lives in
`fm_Data/Plugins/x86_64/game_plugin.dll`, and every entity RVA is relative to
its base. The DLL is wrapped (non-standard sections `.srdata`/`.arch`/`.sdata`/
`.code`, a 337 MB RWX `.code`); the entity-array cluster sits in `.sdata`
(RVA 0x566F000, ~1 MB).

Under Proton, Wine maps only the DLL's PE header page file-backed and loads the
sections into anonymous memory (file alignment 0x200 < page size), so
`/proc/<pid>/maps` shows a single 4 KB mapping for `game_plugin.dll`. The Linux
backend takes the module size from the PE header's `SizeOfImage` (0x19E69000)
instead of the file-backed span.

Version gate: `FM27_STEAM.fingerprint` is 0 (not calibrated); attach reports the hash.

### Windows contract inspection and policy trial, 2026-10-31

Windows Steam **27.0.0+2486695**, Steam build ID **26227640**. Module size is
433,986,560 bytes; SHA-256 is
`bc940e472418fc5c214208d7cf30fecf600f689b6f9d71c11ba19a2df0fe057f`.
The existing editor header fingerprint is **0x74A331ED3E28B06C**. Its historical
multiplier differs from standard FNV-1a and was not changed. `FM27_STEAM.fingerprint`
remains zero: this narrow evidence does not calibrate or verify the whole schema.

**Current contracts:** existing player +0x330 -> contract; contract +0x08 ->
embedded person at player +0x288. Both are little-endian 64-bit pointers.
The witnessed contract vtable RVA is **0x4B00AE8**. The type is **one byte +0xC3**,
with exact read-only labels:

| Byte | Independently labelled witnesses | Context |
|---|---|---|
| 0 | Sam Hutchinson 5131229, Jack Dean 2000544627; Roman Charles-Cook 2000144100 | Farnham/Farnham/Dover Part Time, 8 Sep 2026; recaptured later |
| 1 | David Raya 29111433, Jurri?n Timber 37063644 | Arsenal Full Time, user-confirmed, 8/13 Sep 2026 |
| 4 | Brad House 28106526, Aaron Williams 2000445820; Roman Charles-Cook 2000144100 after joining | Farnham Non-Contract, 8/12/13 Sep 2026 |

Labels came from FM/user, not wage, expiry or club status. Aaron is the younger
Farnham player, not same-name UID 29072222. Roman's later contract is a different
allocation created through gameplay by the user. Its wage is 0, expiry
`02 00 6C 07` (no genuine fixed term), with type 4.

Bounded code reads establish width 1: setter store RVA **0x2342E73** writes
`byte ptr [rdi+0xC3]`; serializer **0x2337E0A/0x2337E33** takes that address and
passes length 1. No masks, default type or write encoder are provided.
Additional exact labels come from [FMLibreEditor](#corroboration-from-fmlibreeditor).
**Contract +0x26 is a job code.** +0x57 is 0x40 in both Full Time and Non-Contract
witnesses and is not a reliable type discriminator.

Metadata is `src/fields/fm27/contract.rs`; generic writable `p_contract_type`
stays **None**. Current-contract inspection validates fingerprint, class,
UID/array membership, owner and repeated buffers. Game Pass/player-coach coverage
and direct type conversion remain unsupported. Wages are GBP/week, bonuses
GBP/event; packed date flags must be preserved, with no present-day FX conversion.

**Negotiation drafts are separate:** native `CONTRACT_DETAILS_EDIT_SESSION`
vtable RVA **0x4E03A08**, component type +0x603 and wage +0x5EC, are research-only
findings. After Use Existing Contract, Roman's working draft changed 4/0 to
0/500 GBP/week while the baseline stayed 4/0 and FM still rejected salary/length.
The current Dover contract remained unchanged. Acceptance paths also coordinate
wage/no-expiry state for type 4; a one-field conversion is not verified. See
[open-offer evidence](contract-type-investigation.md#open-negotiation-research-evidence-not-a-supported-mapping).

**Club permitted-type inputs:** existing club +0x100 -> info. Ordinary option
builder RVA **0x2330300** reads seven byte inputs at info **+0xE0..+0xE6**;
property dispatch **0x10A20D5** and byte store **0x10A3330** identify
Ccsp/Ccsk/Ccsf/Ccsr/Ccsb/Ccsh/Ccsy respectively. Bucket labels, special-case
rules and initial-data intent remain unverified. They are not generic editable
club fields.

| Club UID | 8 Sep original and 13 Jul fresh-career policy |
|---|---|
| 8325096, Farnham | 4/4/4/4/4/4/4 |
| 647, Dover | 0/0/0/0/4/4/4 |
| 602, Arsenal | 1/1/1/1/1/1/1 |

The fresh standard-database Farnham career reproduced disabled salary/length on
Sam Rak-Sakyi (2000108696): null current contract, type-4 draft. An independent
Dover offer for Jay Emmanuel-Thomas (28010572) showed Part Time and type 0/wage
617 GBP/week. Both human-manager owned-contract/employer chains were rechecked.
This distinguishes club policy from current-contract status and demonstrates
the restriction predates Roman's transfer; it does not determine data intent.

**Experimental policy trial:** `src/fields/fm27/policy.rs` gates Windows FM27
Steam, exact hash and club class RVA **0x4CDA1F8**. For any selected human-managed
club with all seven inputs 4, it proposes **Ccsp +0xE0 only: 4 -> 0**, preserving
the other six inputs. Unsupported identities/patterns remain disabled. Apply
requires an explicit trial startup, matching preview and test-copy confirmation.
The acknowledged-write/Undo guard checks PID/epoch, original info bytes/date,
array identities, manager class/UID/contract and ownership. Mutable negotiation
state between manager identity fields is excluded. Only one byte may change;
readback and staged failures preserve honest completion/Undo reporting.

A user-triggered Apply/readback produced 0/4/4/4/4/4/4 on 13 July 2026. FM then
showed a Farnham Part Time offer for Ryan Shotton (5129388), $1,400/year and 12
months; the user confirmed changeable salary/length. Working draft type was
0/wage 20 GBP/week, baseline 4/0. Ryan's player-coach class remains excluded from
production current-contract inspection. The first Undo was refused before
writing; the entire independently captured club prefix/info/date stayed
unchanged. A regression reproduced the overbroad old manager-prefix guard;
the user then confirmed Undo with the corrected build after opening/changing an
offer, followed by successful reapplication, saving and reloading. Independent
read-only checks confirmed 0/4/4/4/4/4/4 at a new club address after reload on
13 July and after a day advance on 14 July (days 194/195). The restored
intermediate buffer was not separately captured before reapplication; that Undo
result relies on user confirmation and the writer's guarded readback. A later FM screenshot shows Matthew Bondswell (29210513) at Farnham on a Part
Time Contract, $8K/year, signed 25 July 2026 to 30 June 2028. Repeated current-
contract snapshots confirm byte 0, owner/person match, both club pointers to
Farnham 8325096 and wage 114 GBP/week. Signed raw `CE 46 EA 07` and expiry
`B6 00 EC 07` match those dates without discarding flags. FM shows 0.9% payroll
inclusion; salary payments and post-contract save/reload/day survival remain
unverified. This is an accepted contract created by FM, not a direct editor
conversion. Achievement compatibility remains unconfirmed.

See [investigation, Windows usage and acceptance gates](contract-type-investigation.md).

## Current game date

The editor reads today's date from **`game_plugin.dll+0x56AD378`**
(`rva_current_date`), a static DateDayYear: a 1-based day of the year with
flag bits above bit 8, then the year (FM stores 8 Jul 1991 as 189). It read
raw 0x07EA1AC2 (day 194) on Mon 13/7/2026, and 195/2026 after one day of
holiday on Tue 14/7/2026 (2026-10-31).

A pointer path holds the same date: `game_plugin.dll+0x56F1A18` points at a
game object (vtable +0x4C8C858) with the date at **+0x7F4**. A scan of
writable mappings for 194/2026 on 13/7 (49,446 matches) left only this heap
copy reading 195/2026 after the holiday. The scan did not report the static,
although it reads the same date. The four bytes after the heap copy read
244/2026 (1 Sep 2026) and are unmapped.

The editor reads the date on attach and on each two-second status poll. It
calculates ages from it and uses it for Heal, Lift ban and transfer listing.
Other recorded builds use their own addresses; see [Imported builds](#imported-builds)
and [Game Pass build](#game-pass-build).

## Entity arrays (RVA relative to game_plugin.dll)

The FM26 array cluster is intact, moved as one block by **+0x8BA158**.

| Entity | Count (this save) | data / end | FM26 data |
|--------|-------------------|------------|-----------|
| Players | 106,868 | 0x57037D0 / 0x57037D8 | 0x4E49678 |
| Staff | 51,466 | 0x5703818 / 0x5703820 | 0x4E496C0 |
| Clubs | 33,570 | 0x5703988 / 0x5703990 | 0x4E49830 |
| Stadium root | — | 0x5703750 | 0x4E495F8 |

Found by sampling elements of every heap `(data, end)` pair in `.sdata` and
decoding names at FM26 offsets: players at `p_name` 0x2C8 / subs 0x2D8/0x2E0,
staff at `s_name` 0x140 / subs 0x150/0x158, clubs at `c_full_name` 0xC0 /
`c_name` 0xC8. The stadium root is the same shift applied and is unverified.

Other pairs in the cluster:
- 0x57037B8 (157,943) — points 0x128 into person objects (players + staff);
  names at +0x28/+0x30 there. Not an entity array the editor uses.
- 0x57037E8 — same count as the player array (106,868).
- 0x57039A0 (5,116), 0x57039E8 (30,771), 0x5703A90 (2,799) — club subsets.

Three entries in the club array are not clubs: UIDs 2000000000, 2000000002
and 2000000003 use their own class (vtable +0x4F65538; real clubs use
+0x4CDA1F8), have no name strings and no players (2000000000 has six empty
teams). The club list skips entries with no name. One real club, "C.D.
35600" (UID 2000567841), has a full name but no short name and is listed
under its full name.

`Tools/scan-arrays.sh` scans every writable, non-executable section from the
module's PE section table (`.sdata`, `.tls$`, `.debug` on this build), so it
reaches the FM27 cluster. Re-run 2026-10-30 against a later save in the same
Steam build: players 0x57037D0 (103,517), staff 0x5703818 (49,197) and clubs
0x5703988 (33,471) all listed.

## Verified

### Player

- Erling Haaland: DOB 21 Jul 2000, height 195, left foot 20, finishing 19,
  CA 187 / PA 195, joined 2022 — all at FM26 offsets. Confirmed in-game by the
  user.
- Name subs: first 0x2D8, last 0x2E0 (Kylian / Mbappé; full name FmString
  0x2C8 "Kylian Mbappé Lottin").
- **Common name sub 0x2E8** (new): Lamine Yamal (first "Lamine Yamal", last
  "Nasraoui", common "Lamine Yamal"), Cristiano Ronaldo (last "Aveiro", common
  "Cristiano Ronaldo"), Vinícius Ciganha Marques Gouvêa (common "Vinícius").
- +0xF0 holds a direct FmString that looks like the shirt name ("Mbappé",
  "E.Mbappé", "Ronaldo", "Jobe"); not mapped.

Display name order (`player::read_player_name`): common name, then first +
last subs, then the full-name FmString.

### Staff

- Name subs first 0x150, last 0x158 (FM26 offsets).
- **Common name sub 0x160** (new): Luis Enrique Martínez García ("Luis
  Enrique"), Joaquim Silva ("Quim"), Jon Pérez Alonso ("Bolo").

### Human manager — +0x340 shift

Still the last entry of the staff array, with the FM26 hybrid layout, but the
identity block shift is **0x340** (FM26: 0x350). Witness: the test save's human
manager, located by searching the heap for his name FmString and tracing
the single pointer to it (manager+0x480 = 0x140 + 0x340):

| Field | Standard | At +0x340 | Value |
|-------|----------|-----------|-------|
| staff id | 0x10C / 0x110 | 0x44C / 0x450 | 2002106549 |
| name FmString | 0x140 | 0x480 | the manager's name |
| personality | 0x170 | 0x4B0 | 14,10,10,10,10,10,10 |
| DOB | 0x188 | 0x4C8 | matches the in-game profile |

The human manager is an object of its own staff class (vtable +0x4CC086C;
AI staff use +0x4D8BE08, player-coach staff +0x4F759F0). The staff array holds
two of them: the manager, and the entry FM creates for the player's Steam
profile (named "(<account name>)", staff id 2002106548, no club). Both keep
their identity block at +0x340, including the name sub-records at
+0x150..+0x167 (the Steam entry has only a last-name record), and listed as
nameless ID-0 staff until the staff reader patched the shift back for this
class (`human_manager_vtable_rva`).

The Steam profile entry is not a person in the game world: its DOB is FM's
empty date (1 Jan 1900; the manager's is 1980), and its nation (+0x4A8),
birth city (+0x4C0), contract (+0x4E8) and name FmString (+0x480) pointers are
null where the manager's are set (compared 2026-10-30). The staff list leaves
out any human-manager-class entry with an empty DOB
(`staff::is_account_placeholder`).

At +0x350 the same slots read zeros and unrelated data. The role sub-record
pointer is at +0x510 (0x1D0 + shift); see "Staff identity, ability and role
ratings" below.

### Stadium (home stadium via club → senior team → +0x78)

The FM26 chain and entity offsets hold. Names are FmStrings, shown on the
club Stadium tab:

| Club | `st_name` +0x40 | `st_name2` +0x48 | `st_capacity` +0x7C |
|------|-----------------|------------------|---------------------|
| Spurs | Tottenham Hotspur Stadium | (null) | 62,850 |
| Arsenal | Emirates Stadium | Arsenal Stadium | 60,704 |
| Man City | Etihad Stadium | City of Manchester Stadium | 60,450 |

Spurs' capacity also matches the editor's Stadium tab. The training ground
(club+0x140) resolves too: Hotspur Way, London Colney, The City Football
Academy. The stadium array root (`rva_stadium_base`) is still unverified.

### Club

- **Gender flag moved to club+0xB9** (FM26: +0x161, which reads 10 for every
  club on FM27). 0 = men, 1 = women; it splits the club array 30,771 /
  2,799, exactly the two club sub-arrays at gp+0x57039E8 / gp+0x5703A90.
  Witness pairs (men 0 / women 1): Spurs, Arsenal, Man City, Liverpool.
- **Info sub-record (club+0x100): everything after the abbreviations is FM26
  +8.** Abbreviations at +0x00/+0x08/+0x10 are unchanged.

| Field | FM26 | FM27 | Spurs | Arsenal | Man City | Liverpool |
|-------|------|------|-------|---------|----------|-----------|
| Season tickets (u32) | 0xB8 | 0xC0 | 50,000 | 42,000 | 36,000 | 30,000 |
| Year founded (u16) | 0xD0 | 0xD8 | 1882 | 1886 | 1894 | 1892 |
| Social media (u32) | 0xF0 | 0xF8 | 6.8M | 26.2M | 59.0M | 42.7M |
| Supporter % ×6 | 0xFE | 0x106 | 10/37/15/19/5/14 | 7/26/24/17/4/22 | 6/32/18/22/3/19 | 7/30/26/15/4/18 |
| Supporter traits ×6 | 0x10C | 0x114 | 18/14/7/14/7/14 | 16/9/12/17/15/15 | 18/10/10/9/11/8 | 19/18/14/12/17/16 |
| Training facilities | 0x123 (labelled youth) | 0x120 | 20 | 19 | 20 | 20 |
| Youth facilities | 0x118 (labelled training) | 0x12B | 20 | 16 | 20 | 20 |
| Academy coaching | 0x124 | 0x12C | 16 | 17 | 19 | 17 |
| Youth recruitment | 0x125 | 0x12D | 16 | 15 | 20 | 16 |

Supporter percentages sum to 100 for every witness; Spurs' and City's
supporter traits are identical to the FM26 witnesses. Year founded is a u16:
Liverpool's following u16 is non-zero, so a u32 read gave 119,932,772. Women's
sides read 1985/1987/1988/1989.

FM26's "owner status" (+0xD6, now +0xDE) reads 10000 (Spurs, City), 9000
(Arsenal, Liverpool) and 0 for every women's team. That is not an owner
status; the field is unmapped on FM27 until its meaning is known.

Facility labels were checked against FM27's Club Info > Facilities screen for
Arsenal: Training "Superb" = +0x120 (19), Youth "Excellent" = +0x12B (16),
Academy Coaching "Excellent" = +0x12C (17), Youth Recruitment "Good" = +0x12D
(15). The FM26 schema had Training and Youth swapped. Academy coaching and
recruitment have a second copy in the finance object (+0x8A6 / +0x8A7, equal
to the info copy for all four witnesses), and corporate facilities live only
there (+0x8A9 on the witnessed 27.0 build; Arsenal 19 = "Excellent"). The
editor writes both coaching and recruitment copies; that write shows in game
(see "Live write verification" below). FM26's "youth improvement" (+0x126) and "youth academy"
(+0x121) match nothing on the screen and are unmapped.

Cross-reference: the GPL-3 FM27€0 editor by Anze Alexander
(sortitoutsi.net) publishes an FM27 profile. Its "person" object is our
player base + 0x288 (staff: our base + 0x100), and every offset we had
mapped independently matches it. It was used only as a source of leads for
the facility order above; no code was taken from it.

### Player and finance fixes (checked through the fm-debug MCP server)

| Field | FM26 schema | FM27 | Witnesses |
|-------|-------------|------|-----------|
| Club | `p_club_ptr` +0x128 (no club) | team ptr +0x130 → club at team+0x30 (`p_team_ptr`) | Haaland → Manchester City, Yamal → Barcelona, Mbappé → R. Madrid |
| International caps / goals | "senior apps/goals" +0x3BC / +0x3BE | u16 +0x3BC / u16 +0x3BE | Haaland 55 / 62 (confirmed in game), Yamal 33 / 7, Mbappé 106 / 66 |
| U21 caps / goals | — | u8 +0x3C0 / u8 +0x3C1 | Haaland 3 / 0 |
| Secondary name | `p_name2` +0x3C0 | does not exist (+0x3C0 is U21 caps) | reads an invalid pointer for every player |
| Club balance | finance+0x14 | finance+0x0C | Spurs £173.9M (confirmed in game), Arsenal £333.1M, Man City £478.5M, Liverpool £185.6M |
| Avg ticket price | finance+0x18 (f32) | f32 finance+0x864 | Spurs 65, Arsenal 49, Man City 50, Liverpool 49 (+0x18 reads 0.6-1.4) |

### Second pass: contracts, names, budgets, reputation

Leads from the FM27€0 profile, each checked in this save on several
witnesses (Python /proc reads and the fm-debug MCP server). "Person" below is
player base + 0x288, staff base + 0x100.

**Player** (witnesses Haaland / Yamal / Mbappé / Saka / Ronaldo):

| Field | Location | Values |
|-------|----------|--------|
| Contract pointer | +0x330; contract+0x08 → person (validates the chain) | all five |
| Contract wage (i32 £/week) | contract+0x20 | 472,500 / 343,612 / 576,610 / 300,000 / 3,413,698 |
| Expiry | contract+0x48 (date) | 30 Jun 2034 / 2031 / 2029 / 2031 / 2027 |
| Signed | contract+0x44 (date) | Haaland 17 Jan 2025, Mbappé 1 Jul 2024 |
| Squad status (u8) | contract+0x54 (FM26 +0x24 reads 11 for all) | 1 Star / 2 Important / 1 Star / 2 Important / 5 Impact Sub |
| Squad number (u8, 255 = none) | contract+0x5D | 9 / 10 / 10 / 7 / 255 |
| Listing flags | contract+0x57 (bit 0 transfer, bit 1 loan) | all five unlisted; Mikel Merino (Arsenal, 67211760) reads 1 and FM shows Transfer status "Listed", Loan status "Not set" (2026-10-31) |
| Job code | contract+0x26 (FM26 "contract type") | 1 = Player for all five |
| Asking price (i32 £, -1 = "Unspecified") | +0x238 | -1 for all five and for listed players whose Transfer Status page reads "Asking Price: Unspecified" (Merino, Austin, Bentancur). Verified 2026-11-01 by setting it in FM: Austin £5M -> 5,000,000, Bentancur £7.5M -> 7,500,000. Write verified: the editor set Austin to 2,500,000 and, after one day of holiday, FM's squad Transfer view showed Asking Price £2.5M (Tue 14 Jul 2026). Undo restored 5,000,000; both were then set back to -1 (Unspecified) through the editor. While an asking price is set, FM's profile header shows it in place of the transfer value |
| Transfer value (i32 £) | +0x234 | Bentancur 37,620,000 = "£38M"; Tonali 183,492,624 in "£183M - £200M"; Davies 8,878,733 in "£8.8M - £10.5M". 2026-10-31: Merino 45,315,000 = "£45M", Van Dijk 8,408,400 in "£8.4M - £10M", Rice 145,800,016 in "£117M - £146M" |
| Listed since (date) | contract+0x50 | packed 1 Jan 1900 (0x076C0001) = not listed |
| Listing code (u8) | contract+0x58 | 5 for club-listed Bentancur and Brandon Austin; 0 for loan-listed Aaron Maguire and unlisted players |
| Club name | team (+0x130) → club (team+0x30) → +0xC0 | Manchester City / Barcelona / R. Madrid |
| Nationality | nation (+0x2F0) → +0x18 | Norway / Spain / France / England / Portugal |
| Place of birth | city (+0x308) → +0x18 | Leeds / Esplugues de Llobregat / Bondy / London / Funchal |
| UID (u32) | +0x294 (FM26 read it as u16) | Haaland 29179241, Mbappé 85139014 |
| Weekly wage | Not mapped. +0x248 equals the contract wage (contract+0x20) for Haaland, Mbappé, Bentancur, Austin and Tonali, and for 8,100 of 34,407 sampled players, but reads -1 or another value for the rest (Litmanen 0 / -1, Pelupessy 1,096 / 3,436). Its meaning is unknown, so the panel keeps using the contract wage, which matches FM's contract screen | |

**Staff** (Arteta / Flick / Xabi Alonso / Maresca / the user's manager):

| Field | Location | Values |
|-------|----------|--------|
| Contract pointer | +0x1A8 (manager +0x1A8+0x340); contract+0x08 → person | all five; Guardiola, Slot, Ancelotti have none |
| Job code | contract+0x26 | 16 for all five; FM27 titles the job "Manager" (the user's profile, 2026-10-30) |
| Employer | contract+0x10 → team → +0x30 club | Arsenal / Barcelona / Chelsea / Manchester City / Tottenham Hotspur |
| Wage (i32 £/week) | contract+0x20 | 375,000 / 99,218 / 210,000 / 150,000 / 120,000 |
| Expiry | contract+0x48 | 2030 / 2028 / 2030 / 2029 / 2028 |
| Nationality | +0x168 → +0x18 (manager shifted) | Spain / Germany / Spain / — / England |
| Place of birth | +0x180 → +0x18 | San Sebastián / Heidelberg / Tolosa |
| Attributes | all 23 staff attribute offsets match FM27€0's | |

The human-manager validator skips the role-ratings check when a schema leaves
the pointer unmapped. FM27 maps it again (see below), so the check applies.

### Staff identity, ability and role ratings (2026-11-01, Steam, Spurs save)

Read-only pass on the Spurs test save at Mon 13 Jul 2026 (staff array 49,197).
Memory was read through `/proc/<pid>/mem`; FM's profiles were viewed on the
headless display. Code: `fields::fm27::staff`.

| Field | Location | Witnesses |
|-------|----------|-----------|
| DOB | +0x188 (day-of-year u16, year u16) | FM profile dates match memory for Guardiola 18/1/1971 (day 18), Flick 5/3/1965 (64), Cudicini 6/9/1973 (249), Bruno Saltor 1/10/1980 (275, leap year), Thorrington 17/10/1979 (290). Andrew Crofts 29/5/1984 (150) matches his real DOB. |
| CA / PA | u16 +0xDA / +0xDC | FM27 does not display staff CA/PA, so these are checked in memory only. All 49,195 AI staff read 1..=200 with CA <= PA; Guardiola 190/200, Arteta 173/180, Slot 164/175, Flick 165/165, Cudicini 110/149. |
| Reputation | u16 +0xD4 home / +0xD6 current / +0xD8 world | FM shows one word. For AI staff it ranks with world rep: Bruno (world 1250), Bajković (2000) and Thorrington (2250) "Obscure"; Cudicini (3260) "Local"; van der Gragt (5159), Reiziger (5000), Bjelica (5250), Chapuisat (5500) and Conceição (5750) "Regional"; Nedvěd (6250) "National"; Flick (8100) "Continental"; Guardiola (9500) "Global". Your manager (home 9125, current 9500, world 5500) shows "Global", and players use other words ("Worldwide" for Mbappé at 9600; Keisuke Honda "Continental" at world 4650). So the word is not world rep alone, and the editor shows the numbers only. |
| Role-ratings pointer | +0x1D0 → 15 × u8 (1–20) | See below. |

**Role-ratings pointer.** The earlier "unaligned, so not a pointer" reading
was wrong: FM27 packs the 15-byte role records back to back, so most pointers
are not 8-byte aligned. Consecutive staff point 15 bytes apart (René Henriksen
0x12E44004F, the next staff member 0x12E44005E). Of 49,197 staff, 46,384 point
at a record whose 15 bytes are all 1..=20; 2,812 are null. The remaining one is
the human manager, whose slot at +0x1D0 holds other data. His pointer is at
+0x510 (0x1D0 + 0x340) and reads Manager 20. The Steam-account placeholder has
one too.

The byte order is the same as on FM26. For every employed staff member, the
index rated 18 or more was tallied against the contract job code (contract
+0x26):

| Job code (FM27 title) | Staff | Index rated 18+ |
|------|------:|------|
| 16 Manager | 4,542 | 0 Manager (3,377) |
| 20 Assistant Manager | 1,794 | 1 Asst Manager / 2 Coach |
| 2 Coach | 2,700 | 2 Coach (2,267) |
| 12 Physio | 2,514 | 3 Physio (all) |
| 14 Scout | 1,864 | 4 Scout (all) |
| 34 GK Coach | 1,874 | 5 GK Coach (all) |
| 26 Fitness Coach | 1,960 | 6 Fitness Coach (all) |
| 22 Set Piece Coach | 60 | 7 Set Piece Coach (58) |
| 4 Chairperson | 542 | 8 (all) |
| 10 Director of Football | 653 | 9 DoF (all) |
| 64 Head of Youth Development | 625 | 10 HoYD (all) |
| 86 Loan Manager | 93 | 11 Loan Manager (all) |
| 58 / 60 / 62 analysts | 437 / 1,539 / 288 | 12 Data Analyst (all) |
| 40 / 48 sports science | 282 / 764 | 13 Sports Scientist (all) |
| 88 Technical Director | 371 | 14 Technical Director (all) |

Index 8 is 20 for every job-4 staff member (Khaldoon Al Mubarak at Man City,
Joan Laporta as Barcelona's president, code 70) and for Spurs' Peter
Charrington. Guardiola reads 15 there. The editor leaves it unlabelled as
on FM26.

FM's profile "Preferred Jobs" list is a separate field: it can leave out
highly rated roles (Thorrington's Coach 20, Cudicini's Scout 20). Its icon
colour does follow these ratings. Roles rated 10 or more are green, and roles
rated 1 are grey:

| Staff | Memory (idx: value) | FM Preferred Jobs |
|-------|---------------------|-------------------|
| Guardiola | 0:20 1:12 2:12 | Manager, Assistant Manager, Coach all green |
| Flick | 0:20 1:1 2:1 9:15 | Manager green; Assistant Manager, Coach grey |
| Cudicini | 0:13 1:10 2:20 4:20 5:17 9:10, rest 1 | Coach, GK Coach, Asst Manager green; Loan Manager, HoYD, Fitness, Set Piece grey |
| Bruno | 0:10 1:20 2:20 6:12, rest 1 | Asst Manager, Coach, Fitness Coach green; Loan Manager, HoYD, GK Coach, Set Piece grey |
| Thorrington | 2:20 4:18 9:20, rest ≤13 | DoF, Scout green; TD, HoYD, analyst roles grey |

Ratings stay read-only in the editor (`staff_panel`: "Roles (read-only)").

### Staff languages, coaching licence and preferred formations (2026-11-01, Steam, Spurs save)

Read-only, shown in the staff Identity column (and languages in the player
Identity column). Code: `fields::fm27::staff::PERSON_PROFILE`,
`LICENCE_LABELS`, `FORMATION_LABELS`, `src/person.rs`.

**Person block.** Staff +0x100..+0x240 and player +0x288.. (player-coach
+0x288+0xF8) hold the same person layout: player nation +0x2F0 and staff
nation +0x168 are both person +0x68. The human manager's person block is
at +0x100+0x340, like his other identity fields.

**Languages.** Person +0xF0 is a `(begin, end)` vector of pointers to
16-byte entries {language pointer, u32 level}; the language name is an
FmString at language +0x18. FM's Personal tab shows:

1. the nation's native language as Fluent, unless the vector already lists
   it. The nation's languages are a vector at nation +0x48 of 16-byte
   {language pointer, u32 share} entries, and only the first is shown (USA:
   English then Spanish; Thorrington shows English but not Spanish);
2. then the vector's languages by level, highest first, keeping vector order
   for equal levels.

| Level | FM word | Witnesses |
|------:|---------|-----------|
| 0, 1 | not shown | van der Gragt Macedonian 0; Conceição Dutch 1 and Arabic 1; Bajković Slovenian 1 |
| 2-4 | Basic | Thorrington German 2, Bjelica Macedonian 3, Reiziger German 4, Litmanen Estonian 3 |
| 5, 6 | Good | Guardiola German 5, Bjelica Serbian 6, Mbappé Arabic 6 / Spanish 5 |
| 7-10 | Fluent | Nedvěd English 7, Breitenreiter English 8, Conceição Spanish 9 |

Full lists matched FM exactly, in order, for Guardiola, Flick, Cudicini,
Thorrington, Bjelica, Reiziger, Nedvěd, Breitenreiter, Conceição, van der
Gragt, Bajković, Chapuisat, André Webster (your manager, shifted block) and the
players Mbappé, Haaland, Litmanen and Keisuke Honda (player-coach). The editor
checked the same lists through its own reader for Webster, Flick, Guardiola,
Mbappé, Litmanen and Honda.

**Coaching licence.** u8 at staff +0x23C (person +0x13C); the human manager's
is at +0x23C+0x340, so it was added to `MANAGER_SHIFTED_FIELDS` (his standard
slot reads 2, but FM shows "Continental Pro Licence", which matches the
shifted 1).

| Code | FM "Coaching Qualifications" | Witnesses | Staff |
|-----:|------------------------------|-----------|------:|
| 0 | No Qualifications | Fearghal Kerin (physio) | 16,744 |
| 1 | Continental Pro Licence | Guardiola, Flick, Cudicini, Bjelica, Reiziger, Breitenreiter, Conceição, van der Gragt, Webster | 6,841 |
| 2 | Continental A Licence | Bruno Saltor, Boban Bajković | 9,252 |
| 3 | Continental B Licence | Stéphane Chapuisat | 6,882 |
| 4 | Continental C Licence | Stefano Castellani | 2,556 |
| 5 | National A Licence | Alberto Benito | 2,387 |
| 6 | National B Licence | Frank Baumann | 2,176 |
| 7 | National C Licence | Dustin Heun | 2,022 |
| 8 | No Qualifications | Pavel Nedvěd | 335 |

Codes 3-7 have one witness each, but the ladder order is fixed by FM's
Qualification Ladder and fits 0-2 and 8. The "Active Study" marker on the
ladder is not mapped.

**Preferred formations.** u8 formation IDs in the 8-byte block at
+0xDF..+0xE6 (FM26 order: preferred, second, defensive and attacking in
possession, then the same four out of possession). FM's Overview "Preferred
Formations" shows +0xDF with the in-possession icon (green) and +0xE3 with the
out-of-possession icon (red); the other six bytes are not shown. FM shows the
row only for coaching staff (not for physios or scouts), and shows "Custom"
for your manager, whose block reads zero.

| ID | Formation | Witnesses |
|---:|-----------|-----------|
| 3 | 4-4-2 | Ferguson-Dillon, Behlau, Tumani |
| 4 | 4-3-3 DM Wide | Guardiola, Flick, Cudicini |
| 7 | 4-4-2 Diamond Narrow | Lourenço, Kono, Mark Robson, David Head |
| 22 | 4-4-2 2DM | Cudicini, Simeone, Behlau, Tumani |
| 27 | 4-3-2-1 DM AM Narrow | Mark Robson, David Head |
| 28 | 4-2-4 DM Wide | Simeone, Carminati, Eibenberger |
| 29 | 4-2-3-1 DM AM Wide | Flick, Tapalović |
| 30 | 5-3-2 DM WB | Pintus, Carminati |
| 32 | 4-1-4-1 DM | Guardiola, Ferguson-Dillon |
| 33 | 4-4-1-1 2DM | Tapalović, Eibenberger, Sambade |
| 35 | 5-2-3 DM Wide | Bruno Saltor, Giráldez |
| 62 | 4-2-2-2 DM AM Narrow | Bitcon, Sambade |
| 63 | 5-2-2-1 DM AM | Bruno Saltor, Kovač, Giráldez, Jurić |
| 64 | 5-2-1-2 DM AM | Filippi, Jurić, Kono |

IDs 0, 65 and 68 also occur (95, 17 and 10 staff) but no witness showed them:
Grégory Proment (65 in) is a manager, yet FM showed no formation row for him.
The editor shows unknown IDs as "Formation #N". A 14-entry list of formation
objects (stride 0x7B0, name FmString at +0x00) exists in the heap, but it has
no ID field and is not the ID table.

Not mapped: FM's "Tactical Style" word (Tiki-Taka, Control Possession, Wing
Play, Route One) and "Tendencies", which FM probably derives from the tactical
attributes, and the "Preferred Jobs" list.

**Club** (Arsenal / Spurs / Man City / Liverpool):

| Field | Location | Values |
|-------|----------|--------|
| Reputation (u16) | senior team (club+0x18 → [0]) + 0xA8 | 8950 / 7650 / 9150 / 8850 |
| Transfer budget (i32 £) | finance+0x7C4 | 152.7M / 25.9M / 48.9M / 43.3M (Spurs confirmed in game; write confirmed, see "Live write verification") |
| Current wage total incl. bonuses (i32 £/week) | finance+0x814 | 4,440,326 / 4,355,776 / 5,352,976 / 5,404,502. FM's Club > Finances > Wages screen reads "£4,362,011 / £4,559,136 — Current wage total (incl. bonuses) / Wage budget (incl. youth grant income: £1.15K)" for Spurs (2026-10-31 save). It is spending, not a budget; FM's Portal calls it "Spending Wage". The editor shows it read-only (`c_wage_spend`); FM27 has no editable wage budget row |
| Wage budget (i32 £/week) | finance+0x808 and +0x834 (equal for every witness; which is the wage budget and which "Next season's budget" is unsettled) | 4,940,326 / 4,505,776 / 5,852,976 / 5,754,502. Spurs' wage budget and next season's budget both show £4,559,136 in FM (2026-10-31 save; both offsets read 4,559,136). Shown read-only from +0x808 (`c_wage_total`) |
| Nation | club+0xE8 → nation object (vtable +0x4CDF658), name FmString +0x18 | Spurs England, Swansea Wales, Toronto FC Canada; FM's search lists Swansea WAL and Toronto FC CAN (2026-10-31). +0xD8 is the league's country (Swansea England, Toronto FC United States, Berwick Scotland), +0xF0 matches neither |
| Youth grant income (i32 £) | finance+0x7DC | 180 / 900 / 720 / 990 (Spurs £900 in game) |
| Corporate facilities | finance+0x8A9 | 19 / 20 / 14 / 16 (Arsenal 19 = "Excellent" in game) |

FM26's finance+0x48 budget pointer is null on FM27. The finance sub-record
is read to +0x8B0.

**Two finance classes.** Only 885 clubs (Spurs, Arsenal, Man City,
Liverpool, Argentinos Jrs, …) have the full finance object, vtable
game_plugin+0x4CF0CC8 (FM27€0's FinanceVtRva). The other 32,682 use a
smaller class (vtable +0x4CF07F8) where +0x7C4/+0x808/+0x814 read packed
dates and floats. `full_finance_vtable_rva` gates the finance sub-record on
the full class, so minor clubs show no finance rows (their balance at +0x0C
is unverified). Editing Youth Coaching or Youth Recruitment also writes
the finance copy (two undo entries).

Not decoded: sponsorship deals (club+0x130 vector did not parse), morale /
condition / sharpness / injuries (FM27€0 also leaves these read-only), cup
prize money.

### Player appearance

Bytes at person +0x8D..+0x90 (player +0x315..+0x318), shown in the 3D match:
ethnicity, hair colour, hair length, skin tone. Checked on nine players:

| Player | Ethnicity | Hair colour | Skin tone |
|--------|-----------|-------------|-----------|
| Haaland | 0 Northern European | 7 | 2 |
| De Bruyne | 0 Northern European | 7 | 4 |
| Ronaldo | 1 Mediterranean/Hispanic | 15 | 6 |
| Kubo | 10 East Asian | 15 | 7 |
| Salah | 2 North African/Middle Eastern | 15 | 9 |
| Mbappé | 3 African/Caribbean | 15 | 13 |
| Yamal | 2 North African/Middle Eastern | 9 | 14 |
| Vinícius Júnior | 9 Mixed Race | 15 | 17 |
| Saka | 3 African/Caribbean | 12 | 19 |

Hair length is 1 for all nine. Ranges (FM27€0's survey of every person):
ethnicity 0-10, hair colour 0-18, hair length 0-6, skin tone 0-19, 255 = not
set. Edits are not yet confirmed in a match.

### Dates carry flags

A date's u16 day-of-year word keeps flags above bit 8: Saka's contract-signed
date stores 7019 = 0x1A00 | 363 (29 Dec 2025). Readers mask the low 9 bits and
the date editor keeps the flag bits when it writes.

### Player status, medical, ties and clauses (FM27 Steam, 13 Jul 2026 save)

Code: `fields::fm27::player` (`FM27_PLAYER_LISTS`, `MORALE_LABELS`). Game
Pass inherits these struct offsets (unverified); FM24/FM26 have none.

- **Morale** level byte at +0x26C, range 1-20 across the database. Labels
  shown only for witnessed levels: 2 Extremely Poor, 3 Very Poor, 5 Quite
  Poor, 6 Fairly Poor, 7 Slightly Poor, 8 Fair, 9 Fairly Okay, 10 Okay, 11
  Fairly Good, 12 Quite Good, 13 Good, 14 Really Good, 20 Perfect. Other
  levels show "Level N". 2026-10-31 (Tue 14/7/2026): all 20 Spurs senior
  players compared against FM's squad Morale column matched, including
  Bentancur 8 "Fair"; Declan Rice reads 20 and Arsenal's squad view shows
  "Perfect". FM's profile "Happiness" box is a different measure (Kudus:
  morale 7 "Slightly Poor", Happiness "Slightly Happy").
- **Medical** object: pointer at player+0xF8 (shifted for player-coaches). Injuries vector at +0x00 (0x38-byte
  entries: type pointer +0x08 with name at type+0x20, start date +0x20, full
  and light training days u16 +0x28 / +0x2A). Absences vector at +0x18
  (0x20-byte entries: kind +0x05, 0x19 suspension/ban, 0x1F holiday; start
  +0x10, days u16 +0x16). Witnesses: Kudus, van de Ven, Kulusevski, Xavi
  Simons, Odobert (injuries); Mudryk (ban); Porro, Bentancur (holiday).
- **Ties**: pointer at player+0x300 (shifted for player-coaches); 16-byte entries (target +0x00, kind +0x0A with 1 club
  and 8 nation, type +0x0B with 9 other nationality and 3 favoured club,
  strength +0x0C, reason +0x08 with 1 as a supporter and 2 as a player).
  Witnesses: Senesi, Gray (nationalities); Bentancur, van Hecke, Gray
  (favoured clubs). **Corrected 2026-11-01:** the reason was first mapped to
  +0x0D (0x4F player, 0x4E supporter), which agreed with +0x08 on those
  witnesses only. FM's Personal tab contradicts +0x0D: Mbappé's R. Madrid
  (supporter) reads +0x08 1 / +0x0D 0x4F; Haaland's Bryne, Man City and Leeds
  (all supporter) read 1 / 0x4F; Litmanen's Ajax (player) reads 2 / 0x4E and
  Liverpool (supporter) 1 / 0x4F. +0x08 matches all of them. Across sampled
  favoured-club ties, +0x08 is 1 or 2 except 12 entries with 0 and one with 4
  (unlabelled); +0x0D (0x4E, 0x4F or 0) is not understood.
- **Clauses** vector at contract+0x68: 8-byte entries (amount +0x00, value
  +0x04, type +0x06). Types 0x20 appearance fee, 0x21 goal, 0x22 clean sheet,
  0x26 unused substitute, 0x27 assist (pound amounts); 0x05 relegation wage
  drop (percent); 0x16 club extension option (years). Witnesses: Kudus, van
  Hecke.

Live write/undo (2026-10-31, branch build, FM27 Steam, headless session):

- **Morale:** Marcos Senesi 10 "Okay" → 3 "Very Poor". After one day of
  holiday (Wed 15/7/2026) FM's squad Morale column showed "Very Poor". Undo
  restored 10, and after another day (Thu 16/7) FM showed "Okay".
- **Heal:** Micky van de Ven, "a moderate knee ligament sprain" injured
  13/7/2026, due back in light training 1 Aug and full training 15 Aug. Heal
  set both to 14 Jul. After the day passed FM's squad list showed no injury
  (holiday only). The injury entry stayed in the vector, so the read-before-
  write guard allowed Undo, which restored 1 Aug / 15 Aug. The next day FM
  showed him injured again ("Inj", same injury and date).

Second write pass (2026-10-31, main build 5498734, same save and headless
session). Edits made Thu 16/7/2026 through the editor's UI; one day of holiday
(holiday options set to reject all transfer offers) then refreshed FM:

- **Transfer value:** Ben Davies (28049754) 8,840,353 → 55,000,000. FM's
  squad Transfer Value column showed "£55M" (other players show ranges).
- **Transfer listing:** Ben Davies off → on. The editor set the listing date
  to 16 Jul 2026; FM's squad list and profile showed "Lst".
- **Loan listing:** Tosin Adarabioyo (28100239) off → on; FM's squad list
  showed "Loa".
- **Clause amount:** Ben Davies appearance fee £30,000 → £77,000; FM's
  Contract page showed "Appearance Fee £77K" (goal £40K, clean sheet £20K and
  unused substitute £4.1K unchanged).
- **Lift ban:** Mykhaylo Mudryk (71101331), suspended 12 Dec 2024 until 30
  Jul 2026. Lift ban set the end to 16 Jul 2026; on 17 Jul FM's squad list
  showed no suspension. FM then **removed the absence entry**: the medical
  object's absences vector (+0x18) is empty, so the ban cannot be restored
  through Undo once a day has passed. Lifting a ban is effectively
  irreversible after the game advances.
- **Undo:** not exercised through the undo stack. FM added one staff record
  during the day (49,197 → 49,198); the bridge reports count drift as "save
  unloaded" (`bridge/worker.rs`, Ping handler) and the editor cleared its
  undo stack. The four reversible values above were restored by editing them
  back through the editor; fm-debug confirmed transfer value 8,840,353 and
  both listings off, and the editor showed the appearance fee at £30,000.
- **Undo across game days, after the save-identity fix** (same save, later
  session): the editor recognises the save by the first club objects'
  addresses instead of exact counts. Spurs balance 173,975,262 → 180,000,000,
  then four game days (13 → 17 Jul). FM removed a player on 16 Jul (103,517 →
  103,516) and added a staff record on 17 Jul (49,197 → 49,198). The editor
  kept Undo (1) and the open tab, showed the new counts, and Undo restored
  173,975,262 (fm-debug read 0x0A5EA6DE). Reloading the save from FM's menu
  replaced every sampled club, player and staff address and cleared Undo.

### Name records and name editing (2026-11-01, Steam)

Player +0x2D8 / +0x2E0 / +0x2E8 and staff +0x150 / +0x158 / +0x160 (the
person block +0x50 / +0x58 / +0x60; player-coach and human-manager shifts
apply) point at shared 16-byte name records: FmString pointer +0x00, u32 id
+0x08, u16 group +0x0C, u16 count +0x0E. One record serves everyone with that
name in its group: Frank Wiblishauser, Fahrenhorst, Berghuis and Machiels all
reach the same "Frank" FmString, two of them through the same record. The
count is not a reference count. Of 150,898 records in use, 3,118 have a count
below the number of people found pointing at them (Delfí: count 1, four
people), and four have count 0 while in use. So re-pointing a person needs no
count update, and the editor never changes it.

The editor changes a name by writing the person's 8-byte record pointer to
another record already in use (`src/person.rs`, `src/ui/name_picker.rs`).
It never edits record text, which would rename everyone sharing it. Live
checks:

- Jamal Musiala, last name -> an existing "Webster" record: FM's search found
  "Jamal Webster" (and no longer "Musiala") immediately, and his profile
  showed "Jamal Webster", including Full Name. Undo restored the pointer;
  FM kept showing the cached name until the next game day, as for any field.
- Musiala -> Webster again and Carlo Cudicini (staff), first name ->
  "Gianfranco": saved with FM's Save Game As ("fm-editor name test") and
  reloaded. FM's search lists "Jamal Webster" (FC Bayern) and "Gianfranco
  Cudicini" (Chelsea, Scout) in the reloaded save, so re-pointed names
  survive serialization. Both renames are still in that test save file. The
  original "AndrC) Webster - Spurs" save was not overwritten.

Not checked live: the human manager's name slots (they use the existing
shifted-field write redirect), clearing a common name, and people who also
have a direct full-name FmString (player +0x2C8, staff +0x140). Musiala and
Cudicini have none. For people who do, such as Mbappé ("Kylian Mbappé Lottin"),
FM's "Full Name" row probably keeps that string, and the editor does not change it. FM only allows
names that already exist in the save. A brand-new name would need a new
record and string allocated in FM's memory, which the editor does not do.

### Player-coaches

391 players in this save are player-coach objects (vtable game_plugin+0x4F75A08;
plain players use +0x4D27228). The object is the player part (0x288 bytes),
then 0xF8 bytes of staff data, then the person block. So every player field
at or past +0x288 — names, UID, DOB, nation, birthplace, personality, traits,
caps, contract pointer — sits 0xF8 later; attributes, CA/PA, reputations,
height and the team pointer (+0x130) do not move. FM26's "secondary name
block" (+0x3C0/+0x3D0/+0x3D8) is this layout.

Witnesses: James Milner (+0x3C0 "James Philip Milner", UID 5106363, born
4 Jan 1986 in Leeds, England, 61 caps / 1 goal), David Nugent, Keisuke Honda
(contract → FC Jurong, #10), Remko Pasveer (FC Twente, #22). Before handling
them, all 391 showed as blank rows in player search.

`player::read_player_raw` detects the vtable and copies the moved block back
to schema offsets, so readers see one layout; the player panel maps edits
at or past +0x288 to +0xF8, and person-relative sub-record pointers
(contract, nation, birth city) are resolved with the same shift. Every plain
player and every player-coach now has a name.

## Steam 27.1.1 build

Steam updated FM27 on 2026-11-25 to Steam build ID **26797085**.
`game_plugin.dll` reports ProductVersion `27.1.1+2511875` and FileVersion `27.1.1`.
The editor header fingerprint is **0x1300408436D82A8F**; the PE identity is
timestamp `0x6AFF57A2`, SizeOfImage `0x1849A000` (the two published profiles
agree with the installed DLL). The recorded build `FM27_STEAM_27_1_1` in
`src/fields/fm27/mod.rs` pins both.

With the 27.1.0 addresses the gate failed: players 239/256 (93%, need 95%).
The 17 failures were player-coaches read unshifted, because the player-coach
class moved. With the 27.1.1 record the same 256-player sample passes 256/256.

### Evidence (2026-11-26, Linux, Proton, read-only)

A save with 96,161 players, 49,631 staff and 27,196 clubs, in-game year 2028.
A forced module scan (`FME_FORCE_DETECT=1`, 1.55 s) found the same cluster
and classes as the published profiles:

| Value | 27.1.0 | 27.1.1 | Evidence |
|---|---|---|---|
| Players / staff / clubs data | 0x587B8B8 / 0x587B900 / 0x587BA70 | unchanged | Scan: 61/64, 64/64 and 63/64 valid entries; FMLibreEditor `[arrays]` agrees |
| Stadium root | 0x587B838 | unchanged | Derived (players −0x80); **unverified** |
| Current date | 0x58268E0 | unchanged | FMLibreEditor profile (12 of 12 checks on a 19 Oct 2026 save). Here raw 0x07EC4B66: day 358 of 2028, not compared with FM's screen. The scan alone did not settle it (6 date-shaped candidates) |
| Full-finance class | 0x4E52C38 | unchanged | Jackhamerp24 `club.finance.vtable`; Arsenal's finance object (club+0x150) carries this vtable and decodes: balance £54.4M (+0x0C), transfer budget £38.0M (+0x7C4), season budget £106.8M (+0x7C8), wages £5.8M/£6.0M (+0x808/+0x814), ticket 49.0 (+0x864), corporate 19 at the 27.1 offset +0x8AD |
| Player-coach class | 0x50EAC28 | **0x50EAAF8** | Jackhamerp24 `playerVtables[1]`; scan census 217/217 valid shifted, 0/217 unshifted; MSVC RTTI |
| Human-manager class | 0x4E2170C | unchanged | Scan census by MSVC RTTI |

Not checked on this build: the stadium root, the date on FM's own screen, and
writes. The scan's finance note ("0/13 clubs with plausible money fields") is
the scan's plausibility rule, not the layout: the fields above decode.

## Steam 27.2.0 build

Steam updated FM27 on 2026-12-09 to Steam build ID **27154886**.
`game_plugin.dll` reports ProductVersion `27.2.0+2531741` and FileVersion `27.2`.
The editor header fingerprint is **0xF575D24FAC1C097B**. The PE identity is
timestamp `0x6B132166`, SizeOfImage `0x17FCC000`. The FMLibreEditor profile
agrees with the installed DLL. The recorded build `FM27_STEAM_27_2` in
`src/fields/fm27/mod.rs` pins both.

Every module address moved, so 0.5.1 does not pin this build. The struct
layout is the 27.1 layout.

### Evidence (2026-12-10, Linux, Proton, read-only)

A save with 159,683 players, 45,602 staff and 27,196 clubs, in-game date
7 December 2030. A forced module scan (`FME_FORCE_DETECT=1`, 1.53 s) passed
the gate: players 256/256, staff 128/128, clubs 127/128, contracts 245/245.
With the record, the attachment is pinned by fingerprint and PE identity.

| Value | 27.1.1 | 27.2.0 | Evidence |
|---|---|---|---|
| Players / staff / clubs data | 0x587B8B8 / 0x587B900 / 0x587BA70 | **0x58D86C8 / 0x58D8710 / 0x58D8880** | Scan: 62/64, 64/64 and 63/64 valid entries; FMLibreEditor `[arrays]` agrees |
| Stadium root | 0x587B838 | **0x58D8648** | Derived (players −0x80); **unverified** |
| Current date | 0x58268E0 | **0x5883560** | FMLibreEditor profile (12 of 12 checks on a 3 Aug 2032 save). Here raw 0x07EE4755: day 341 of 2030, not compared with FM's screen. The scan alone did not settle it (5 date-shaped candidates) |
| Full-finance class | 0x4E52C38 | **0x4EAEAF8** | Scan, MSVC RTTI. Arsenal's finance object (club+0x150) carries this vtable and decodes: balance £151.4M (+0x0C), transfer budget £20.2M (+0x7C4), season budget £48.6M (+0x7C8), wages £5.7M/£6.2M (+0x808/+0x814), corporate 19 (+0x8AD). Not compared with FM's screen |
| Player-coach class | 0x50EAAF8 | **0x5141848** | Scan census 164/164 valid shifted, 0/164 unshifted; MSVC RTTI |
| Human-manager class | 0x4E2170C | **0x4E7BF7C** | Scan census by MSVC RTTI |

The injury list keeps its layout. All 10,522 injury records of the save
were read through `medical_ptr` (+0xF8): each start date is a valid date not
after the current date, and light days do not exceed full days. The records
use 128 injury types, and the eight type names read decode as text ("a hip
injury", "a calf strain").

Not checked on this build: the stadium root, the date and the finance values
on FM's own screen, and writes.

## Steam 27.2.1 build

Steam updated FM27 on 2026-12-15 to Steam build ID **27314995**.
`game_plugin.dll` reports ProductVersion `27.2.1+2536568` and FileVersion `27.2.1`.
The editor header fingerprint is **0x79751C3CE973F68A**. The PE identity is
timestamp `0x6B1BD38E`, SizeOfImage `0x188FF000`. Both values are from the
installed DLL. The recorded build `FM27_STEAM_27_2_1` in
`src/fields/fm27/mod.rs` pins both.

Every module address is 0x1000 higher than on 27.2.0, so earlier editors do
not pin this build. They find the addresses by a module scan and attach
read-only. The struct layout is the 27.1 layout for the fields this editor
reads.

The FMLibreEditor profile `profiles/fm27/steam-27314995.toml` (commit
`16b24d9` on its `fm-27-2-1` branch, fetched 2026-12-15) agrees with the
record on the arrays, the date and the PE identity. It confirmed the date on
a save of 9 October 2033: the only one of 23 date-shaped values that fitted
the save's contract and injury dates. The profile has no class addresses.

### Evidence (2026-12-16, Linux, Proton, read-only)

A save with 158,658 players, 43,369 staff and 27,196 clubs, in-game date
3 March 2031. The module scan of the 27.2.0 editor (0.46 s) passed the gate:
players 256/256, staff 128/128, clubs 127/128, contracts 251/251. With the
record, the attachment is pinned by fingerprint and PE identity.

| Value | 27.2.0 | 27.2.1 | Evidence |
|---|---|---|---|
| Players / staff / clubs data | 0x58D86C8 / 0x58D8710 / 0x58D8880 | **0x58D96C8 / 0x58D9710 / 0x58D9880** | Scan: 60/64, 64/64 and 63/64 valid entries. Witnesses below |
| Stadium root | 0x58D8648 | **0x58D9648** | Derived (players −0x80); **unverified** |
| Current date | 0x5883560 | **0x5884560** | FMLibreEditor profile (12 of 12 checks on a 9 Oct 2033 save); also the 27.2.0 address plus 0x1000. Here raw 0x07EF523E: day 62 of 2031. It is the only date-shaped value within 0x4000 of the address. No join date (+0x3A4) and no contract start (+0x250) of the 158,658 players is later; the latest contract start is day 62 and the latest join date is day 61. Not compared with FM's screen. The scan alone did not settle it (6 date-shaped candidates) |
| Full-finance class | 0x4EAEAF8 | **0x4EAFAF8** | Scan, MSVC RTTI. The finance objects (club+0x150) of Tottenham and Arsenal carry this vtable and decode. Arsenal: balance £89.7M (+0x0C), transfer budget £18.3M (+0x7C4), season budget £47.9M (+0x7C8), wages £5.7M/£6.1M (+0x808/+0x814). Not compared with FM's screen |
| Player-coach class | 0x5141848 | **0x5142848** | Scan census 155/155 valid shifted, 0/155 unshifted; MSVC RTTI |
| Human-manager class | 0x4E7BF7C | **0x4E7CF7C** | Scan census by MSVC RTTI |

Witnesses, read through the pinned record and compared with facts that the
save cannot change:

| Entity | UID | Read here | Known value |
|---|---|---|---|
| Kylian Mbappé (player) | 85139014 | Born day 354 of 1998, height 178 cm, joined his club on day 183 of 2024 | Born 20 December 1998, 178 cm, joined Real Madrid on 1 July 2024 |
| Erling Haaland (player) | 29179241 | Born day 203 of 2000, height 195 cm | Born 21 July 2000, 195 cm |
| Pep Guardiola (staff) | 1120 | Born day 18 of 1971 | Born 18 January 1971 |
| Tottenham (club) | 728 | Full name "Tottenham Hotspur", team UID 729 | Database UID 728 |
| Arsenal (club) | 602 | Full name "Arsenal", team UID 603 | Database UID 602 |

Not checked on this build: the stadium root, the date and the finance values
on FM's own screen, the human-manager and player-coach records, and writes.

## Game Pass build

The PC Game Pass (Xbox app) release of FM27 is a separate binary built on the
Microsoft GDK instead of Steamworks. It is a separate recorded build,
`FM27_GAMEPASS` (a `RecordedBuild` using the `FM27` layout) in `src/fields/fm27/mod.rs`, selected when the install is
recognised as Game Pass: a `MicrosoftGame.config` next to `fm.exe`, or a path
under `XboxGames` or `WindowsApps`. Recognised `Epic Games` installs are rejected
because no Epic schema exists; other locations retain the historical Steam default.

### Store package 0.9.2435.0 (2026-11-12)

Install: `C:\Program Files\WindowsApps\SportsInteractive.FootballManager27_0.9.2435.0_x64__5w3tn6tb6stnm`.
`game_plugin.dll` reports ProductName `Football Manager 27`, ProductVersion
`27.0.1+2494687`, so the release comes from PE metadata (detection log:
`release: FM27; source: PE ProductName`). `fm.exe`'s resource cannot be mapped
under `WindowsApps` (access denied), which is harmless because FM27 reads the
plugin. The plugin file itself is readable, so the fingerprint gate works.
`game_plugin.dll` fingerprint `0xAAD1D2D3AD518F23` (recorded; the version gate
is active). The save used had a small database (13,633 players, 10,304 staff,
17,178 clubs); counts are save-specific.

The PE section table differs from Steam (names do not match their usual
contents, e.g. a 72 MB executable section named `.rsrc`). The writable data
section `.link` (gp+0x531D000) holds the entity cluster.

| Value | Steam | Game Pass | Evidence |
|---|---|---|---|
| Players data/end | 0x57037D0 | 0x53B7DE0 / 0x53B7DE8 | Names decode at p_name 0x2C8 and subs 0x2D8/0x2E0 (Litmanen, Micevski) |
| Staff data/end | 0x5703818 | 0x53B7E28 / 0x53B7E30 | s_name 0x140, subs 0x150/0x158 (Reiziger, Davids) |
| Clubs data/end | 0x5703988 | 0x53B7F98 / 0x53B7FA0 | c_full_name 0xC0 / c_name 0xC8 (Tottenham Hotspur / Spurs, Arsenal) |
| Stadium root | 0x5703750 | 0x53B7D60 | Same −0x34B9F0 cluster shift; **unverified** |
| Current date | 0x56AD378 | 0x53597C8 | Raw 0x07EA1AC2 (day 194 2026); FM shows MON 13/7/2026 (user screenshot, 2026-11-12). Only date-shaped static with that value |
| Full-finance class | 0x4CF0CC8 | 0x4A2F9E8 | 158 clubs incl. Arsenal, Aston Villa; small class 0x4A2F518 is 0x4D0 lower, as on Steam (17,017 clubs) |
| Player-coach class | 0x4F75A08 | 0x4C5FE88 | 77 players with blank names at plain offsets; Keisuke Honda reads at +0xF8: UID 788585 (= his staff UID), DOB day 164 1986 = 13 Jun 1986 |
| Human-manager class | 0x4CC086C | 0x4A072BC | Last two staff entries. At the 0x340 shift: the user's manager (name and DOB set), and the account placeholder "(<Xbox gamertag>)" (staff id 11498, DOB year 1900, as the Steam placeholder) |

Other classes seen: plain player 0x4A54258, AI staff 0x4AB4D60, player-coach
staff 0x4C5FE6C, club 0x4A1D638, non-club entries in the club array
0x4C4FE48 (3, as on Steam). Class RVAs do not share one shift (player
−0x2D2FD0, staff −0x2D70A8, club −0x2BCBC0), so each was matched by a vtable
census of its array.

Struct field offsets match Steam for every field checked: names, UID, DOB
(Litmanen 20 Feb 1971, Honda 13 Jun 1986), the player-coach +0xF8 and
human-manager 0x340 shifts, and club names/UIDs. The user confirmed in the
editor that the manager and his club are correct.

In-game comparison (user screenshots of FM and the editor, 2026-11-12, Spurs
save): Archie Gray and Sandro Tonali match FM on all 36 visible attributes,
DOB (12/3/2006, 8/5/2000), age, club, nation, international and U21
caps/goals, and squad status (contract+0x54: Tonali 2 = Important Player,
Gray 10 = Breakthrough Prospect). Gray's height 182 and wage £75K p/w match.
Contract expiry (contract+0x48) reads 30/6/2030 and 30/6/2032, as FM shows.
Transfer values (£59.03M, £183.49M) sit at an end of FM's scouted ranges.
One edit was made in the editor, confirmed in FM and undone (user report).

Wages: contract+0x20 is the exact stored wage; FM rounds it for display.
Spurs squad screen against raw values (2026-11-12): Sarr 91,850 → £92K,
Vicario 76,486 → £76K, Davies 82,000 → £82K (below £100K: nearest £1K);
Maddison 147,000 → £145K, Kulusevski 128,000 → £130K, van de Ven 240,000 →
£240K (£100K–£250K: nearest £5K); Marmoush 260,000 → £250K, Tonali 265,000 →
£275K (above £250K: nearest £25K). Tonali's contract screen also shows £275K;
its start date 6/7/2026 matches contract+0x44 (day 187 of 2026).

The contract object resolves as on Steam (player+0x330, owner at +0x08), with
vtable gp+0x4859618 on Game Pass (Steam 0x4B00AE8). `contract_vtable_rva` in
`src/fields/fm27/contract.rs` is still Steam's and its tooling is
fingerprint-gated to Steam.

Still disabled or unverified on Game Pass: club finances, stadium, the
contract-type tooling, contract ownership, My clubs and club policy
(fingerprint-gated to Steam).

Current club membership (player +0x130 → team +0x30 → club) is enabled on Game
Pass from 0.6.0. It is the same release-layout chain the player profile's Club
row already read on Game Pass, so Club ID search, Best XI and Export use it.
On 0.9.2701.0 (2026-12-21) the managed club's squad listed this way by Export,
Club ID search and Best XI matched FM's squad screen.

A new Store package needs this redone. The module scan (`src/process/layout_detect.rs`)
now finds the cluster and classes on an unrecorded package; record what it finds
once witnesses confirm it, as for 0.9.2524.0 below.

### Store package 0.9.2524.0 (2026-11-20)

Recorded build `FM27_GAMEPASS_27_1`. `game_plugin.dll` ProductVersion
`27.1.0+2505117`, FileVersion `27.1`, fingerprint `0x136C8A4D64A335FD`. Same
Spurs save as above (13,633 players, 10,304 staff, 17,178 clubs). Struct layouts
are unchanged; only module addresses moved.

The editor's module scan found every address below except the date on its
first attach, before this build was recorded (unpinned, read-only, gate passed:
players 256/256, staff 128/128, clubs 127/128, contracts 233/233). With the build
recorded, `FME_FORCE_DETECT=1` reproduces the same arrays, stadium and class RVAs,
with date 0 (allowed).

| Value | 0.9.2435.0 | 0.9.2524.0 | Evidence |
|---|---|---|---|
| Players data/end | 0x53B7DE0 | 0x53FAE88 / 0x53FAE90 | Cluster shifted +0x430A8 as a block. DOB at 0x310 matches real birth dates: Harry Kane 28/7/1993, James Maddison 23/11/1996, Cristian Romero 27/4/1998 |
| Staff data/end | 0x53B7E28 | 0x53FAED0 / 0x53FAED8 | DOB at 0x188 matches: Thomas Frank 9/10/1973, Pep Guardiola 18/1/1971, Mikel Arteta 26/3/1982 |
| Clubs data/end | 0x53B7F98 | 0x53FB040 / 0x53FB048 | Tottenham Hotspur / Spurs, UID 728 (as on the earlier package) |
| Stadium root | 0x53B7D60 | 0x53FAE08 | Same shift; **unverified** |
| Current date | 0x53597C8 | 0x539DD10 | Raw 0x07EA1AC2 (day 194, 13 Jul 2026), the only 2026 date-shaped word near the cluster. The scan found 7 date-shaped words in its windows and left the date unset. **Single snapshot**: not yet seen to advance with the game day |
| Full-finance class | 0x4A2F9E8 | 0x4A707B8 | Scan census: 38/38 clubs with plausible money fields; small class 0x4A702E8 is 0x4D0 lower |
| Player-coach class | 0x4C5FE88 | 0x4C9ECB8 | Scan census: 22/22 valid at the +0xF8 shift, 0/22 unshifted |
| Human-manager class | 0x4A072BC | 0x4A471CC | Scan census: last two staff entries, valid at the 0x340 shift. The editor shows the user's manager (Andre Webster, Spurs, DOB 24/3/1980, age 46 from the recorded date) |

Not yet checked on this package: a write and Undo confirmed in FM, and the date
advancing after a game day. Feature gating is the same as the earlier package.

### Store package 0.9.2562.0 (imported, not checked here)

Recorded build `FM27_GAMEPASS_27_1_1`. The package carries
`27.1.1+2511875`, the same patch as Steam build 26797085 (see "Steam 27.1.1
build"). It is imported from two published profiles, both fetched 2026-12-01:
Jackhamerp24 `offsets/27.1.1+2511875-gamepass.json` and FMLibreEditor
`profiles/fm27/gamepass-0.9.2562.0.toml`. They agree on the PE identity
(timestamp `0x6AFF583B`, SizeOfImage `0x17624000`), the arrays and the date.
The record is pinned by PE identity only; the fingerprint is 0 because the DLL
is not available here. Struct layouts are the 27.1 ones (`FM27_1`); FMLibreEditor
also gives corporate facilities at finance `+0x8AD` on this package.

Unlike Steam, every module address moved; the arrays are `0x1FE0` lower than
on 0.9.2524.0. Without this record the recorded candidates fail the array
check, the module scan takes over, and the build is read-only.

| Value | 0.9.2524.0 | 0.9.2562.0 | Source |
|---|---|---|---|
| Players / staff / clubs data | 0x53FAE88 / 0x53FAED0 / 0x53FB040 | 0x53F8EA8 / 0x53F8EF0 / 0x53F9060 | FMLibreEditor `[arrays]`; Jackhamerp24 `staff.personListRootRva` agrees on staff |
| Stadium root | 0x53FAE08 | 0x53F8E28 | Derived (players −0x80); **unverified** |
| Current date | 0x539DD10 | 0x539BD10 | FMLibreEditor `current_date` |
| Full-finance class | 0x4A707B8 | 0x4A6E7B8 | Jackhamerp24 `club.finance.vtable` |
| Player-coach class | 0x4C9ECB8 | 0x4C9CB08 | Jackhamerp24 `playerVtables[1]` |
| Human-manager class | 0x4A471CC | 0x4A451CC | Jackhamerp24 `staff.kinds[2].staffVtable` |

Jackhamerp24's 0.9.2524.0 profile gives the same 0.9.2524.0 classes as the
table, which were confirmed here by the scan census. Nothing on 0.9.2562.0 has
been read or written here.

### Store package 0.9.2701.0 (2026-12-16)

Recorded build `FM27_GAMEPASS_27_2_1`. `game_plugin.dll` ProductVersion
`27.2.1+2536568`, FileVersion `27.2.1`, the same patch as Steam build
27314995 (see "Steam 27.2.1 build"). Fingerprint `0xFE2405D105426D63`, PE
identity timestamp `0x6B1BD113`, SizeOfImage `0x178F4000`, all from the
installed DLL. Struct layouts are the 27.1 ones (`FM27_1`). Same Spurs save as
above (13,633 players, 10,304 staff, 17,178 clubs), on Mon 13 Jul 2026.

0.5.1 does not pin this package: every recorded candidate misses, and the module
scan opens it read-only. Its gate passed: players 256/256, staff 128/128, clubs
127/128, contracts 233/233. The arrays and classes below are the scan's. The
FMLibreEditor profile `profiles/fm27/gamepass-0.9.2701.0.toml` (commit
`16b24d9` on its `fm-27-2-1` branch, fetched 2026-12-15) agrees on the arrays,
the date and the PE identity; it has no class addresses.

| Value | 0.9.2562.0 | 0.9.2701.0 | Evidence |
|---|---|---|---|
| Players / staff / clubs data | 0x53F8EA8 / 0x53F8EF0 / 0x53F9060 | **0x545ECF8 / 0x545ED40 / 0x545EEB0** | Scan: 62/64, 63/64 and 63/64 valid entries. Witnesses below |
| Stadium root | 0x53F8E28 | **0x545EC78** | Derived (players −0x80); **unverified** |
| Current date | 0x539BD10 | **0x54019E0** | Raw 0x07EA1AC2 (day 194 of 2026); FM shows MON 13/7/2026. `scan_arrays --date 194/2026` finds no other static word with that value in the module. After a game day the word reads 0x07EA00C3 (day 195) and FM shows TUE 14/7/2026. The scan alone did not settle it (6 date-shaped candidates) |
| Full-finance class | 0x4A6E7B8 | **0x4AD3728** | Scan, MSVC RTTI. The finance objects (club+0x150) of Arsenal and Tottenham carry this vtable and decode. Arsenal: balance £332.8M (+0x0C), transfer and season budget £152.7M (+0x7C4/+0x7C8), wages £4.9M/£4.4M (+0x808/+0x814), corporate 19 (+0x8AD). Not compared with FM's screen |
| Player-coach class | 0x4C9CB08 | **0x4CFC978** | Scan census 22/22 valid shifted, 0/22 unshifted; MSVC RTTI |
| Human-manager class | 0x4A451CC | **0x4AA8A6C** | Scan census by MSVC RTTI; the editor shows the user's manager (Andre Webster, Spurs, DOB 24/3/1980) |

Witnesses: Kylian Mbappé (born day 354 of 1998, 178 cm, joined day 183 of
2024), Erling Haaland (day 203 of 2000, 195 cm), Pep Guardiola (day 18 of
1971), Arsenal (UID 602) and Tottenham Hotspur (UID 728). James Maddison's
profile in FM shows the same attributes, DOB (23/11/1996) and club as the editor.

Write check (2026-12-16, pinned record): Maddison's Heading 5 → 15 changed
player+0x162 from 0x19 to 0x49, and FM's newly opened profile showed 15. Undo
restored 0x19; after the next game day FM's profile showed 5 again. A
human-manager Tactical Style edit (Flexibility 10 → 18, staff+0x25) and its Undo
round-tripped in memory.

Not checked on this package: the stadium root and the finance values on FM's
screen. Feature gating is the same as the earlier packages.

### Bring-up checklist for a new package

Windows, Game Pass FM27 with a save loaded, debug build via `cargo build`.
Compare against a Steam build at the same patch where possible.

1. **Attach.** The toolbar should show `FM27 Game Pass (PID n)`, and the
   status bar the notice `FM27 Game Pass game_plugin.dll hash not calibrated
   (current: 0x…)`. Record the hash. If attach fails, record the error:
   - `fm.exe is not running` — the Game Pass exe has another name; note the
     process name and path from Task Manager.
   - `cannot determine game version` — no FM identity was available in the game
     module's PE product metadata and the install directory was not recognised.
   - `cannot read …` — the module file is access-restricted (`WindowsApps`).
   - Shown as plain `FM27` — storefront detection missed; note the exe path.
2. **Arrays.** fm-debug `attach_status` reports the player, staff and club
   counts and the module path. Zero counts or a `bad pointer array` error mean
   the RVAs moved: run `bash Tools/scan-arrays.sh` (Git Bash), find the
   players / staff / clubs pairs, and confirm each by decoding names
   (`dump_struct` on an element) as in "Entity arrays" above.
3. **Fields.** Pick witnesses (a well-known player, a staff member, a club)
   and check that name, CA/PA, DOB, attributes, contract and club finances
   match the game. `compare_entities` against the same entity in a Steam save
   shows any shifted offsets.
4. **Vtables.** Check the player-coach (James Milner), full-finance club
   (Spurs) and human-manager classes. On Steam, FM creates a staff entry for
   the Steam profile; note what Game Pass creates instead.
5. **Write.** Edit one witness field, confirm it in game, then undo.
6. **Record.** Put the fingerprint and every changed value in `FM27_GAMEPASS`, and
   the evidence in this section, in one commit.

## Unverified / known broken

- `p_name2` block-2 names: removed on FM27 (see above).
- Reputation is memory-checked only; FM shows reputation as words
  ("Worldwide", "Continental", "Obscure"), not numbers. The word is not world
  reputation alone (see the staff table), so no labels are shown.
- Staff CA/PA: FM27 never shows them, so they are memory-checked only.
- Formation IDs 0, 65 and 68 and the six formation bytes FM does not show.
- Favoured-club tie reason codes 0 and 4.
- Stadium array root (`rva_stadium_base`) and stride.
- Player condition and sharpness are [source-mapped](#fields-imported-from-jackhamerp24), not confirmed against FM's UI. Local observations (2026-11-01, Spurs,
  13 Jul): u16 +0x25C reads 10000 for every fit Spurs player and 9405-9479
  for the five injured ones (Kudus, van de Ven, Kulusevski, Xavi Simons,
  Odobert). u16 +0x258 reads 3500 for the same five and about 5000-6400 for
  the rest. FM's squad SHP icon changes between Mudryk (6040, dash) and
  Bergvall (6142, arrow), and van de Ven (3500) shows an orange icon. FM shows
  only words ("Peak", "Lacking Sharpness", "Losing Sharpness", Energy
  "Fresh"). Test writes to Bergvall (+0x25C 7000 and 3000, +0x258 9500) did not
  change FM's tooltip in the same session. FM caches what it has shown, and
  his tooltip was not read before the writes, so the test proves nothing either
  way. All values were restored. A mid-season save with
  tired and unfit players is needed.
- FM's staff "Preferred Jobs" list. It is not stored as job codes or
  role indices in the staff object or the objects it points to (searched to
  depth 2). It looks derived from the role ratings: one job family, rated
  highest first, such as coaching for Cudicini and recruitment for Thorrington,
  even when a role in another family is rated as high. How FM picks the family
  is unknown.

### Club search membership (2026-10-30, Steam Huelva save)

Read-only verification against FM27 Steam, game date 2 August 2026.
Current club remains player +0x130 -> team +0x30 -> cached club identity.
Ownership is player +0x330 -> contract +0x10 -> team +0x30 -> club.
Every hop is a little-endian u64 pointer. Player-coach person shifts apply to
the contract pointer through the existing schema resolver.

Independently checked in the game's player profiles:
- Mateo Izaguirre (2000159662): parent Juventud (130848), on loan at Huelva (1751).
- Samu Cortés (2000402336): parent Granada (1714), on loan at Huelva (1751).
Both current-team links resolve Huelva while both contract links resolve their
different parent clubs. Jero Lario (67210974) resolves Huelva through both.

Reserve teams use a u64 pointer vector at club +0x30 (begin), +0x38 (end).
Each entry is a team, whose +0x30 resolves its cached club identity.
The game's squad navigation independently shows:
- Huelva (1751): Huelva U19 and Huelva B; reserve vector resolves Huelva B (814499).
- Granada (1714): Granada U19 and Granada B; reserve vector resolves Granada B (67040821).
Youth squads belonging to the same club require no separate club UID.
Membership expansion follows these reserve vectors only, never fuzzy names or
general affiliates. Cycles are deduplicated; malformed or incomplete reserve
graphs make My clubs unavailable. My clubs and contract ownership are enabled
only for FM27 Steam; Game Pass and other builds have not been verified for them.
Current club membership alone is enabled on every build (see
[Game Pass build](#game-pass-build)).
No game-memory writes were performed for this read-only feature.

Verified module SHA-256: `BC940E472418FC5C214208D7CF30FECF600F689B6F9D71C11BA19A2DF0FE057F`.
On FM27 Steam and Game Pass, manager discovery requires the mapped human-manager vtable and excludes the platform-account placeholder (Game Pass since its class was mapped; see [Game Pass build](#game-pass-build)).

Live feature UI: manual current Club ID 1751 returned 24 players; My clubs returned 41, including the reserve group and both incoming-loan witnesses. Counts are save-specific, not constants.

## Edit history and grouped Undo verification (2026-11-01, Steam)

FM27 Steam under Proton, observed module-header fingerprint
`0x74A331ED3E28B06C`, on the separate **fm-editor name test** save at
**Tue 14 Jul 2026**. This checks the history/Undo workflow using existing
mappings; it adds no offsets and does not calibrate the global compatibility
gate. All writes used the feature editor's UI and acknowledged bridge path.

| Action | Applied evidence | Undo evidence |
|--------|------------------|---------------|
| Erling Haaland (29179241), Finishing | 19 (`5F`) → 18 (`58`); FM profile first opened after the edit showed 18 | One Undo restored exact original byte `5F`, independently read through fm-debug; report remained visible as Undone |
| Manchester City (679), Youth Recruitment main + finance copy | Existing info+0x12D / finance+0x8A7 both changed 20/20 (`14`/`14`) → 3/3 (`03`/`03`); FM's first Facilities view showed **Basic** | A single logical Undo restored both exact `14` preimages; one history action retained both Apply and both Undo acknowledgements |
| Haaland, one DOB calendar selection | 21 Jul 2000 (`CB 00 D0 07`) → 23 Jul 2001 (`CC 00 D1 07`), two physical date-word/year writes under one action; changing the calendar draft year alone emitted no write | One Undo restored the full exact original four-byte date; history retained both physical changes and attempts |

Cristiano Ronaldo (735216) was also edited 19 (`5F`) → 18 (`58`) and restored
exactly. His FM profile had already been viewed, so it kept showing cached 19;
that screen is not evidence of the applied value. Haaland's later first-view
check supplied the visible scalar-write evidence instead. FM's cached screens
can likewise retain an applied value after Undo; restoration above was checked
with fresh process reads, not inferred from a cached screen.

Every test value was restored. No game save or day advance was performed.
Desktop and 400px-wide history views, expanded physical-change details, search,
profile navigation and retained Undone rows were exercised. Partial/refused/
unconfirmed outcomes and interrupted-session handling were tested with simulated
acknowledgements, not deliberately induced writes to the live game. Grouped
writes are still non-atomic. FM24, FM26 and Game Pass were not live-verified for
this new workflow. The older verification table below records the pre-grouped
Undo implementation and should not be read as the current number of Undo steps.

## Live write verification (2026-10-31, Steam, Spurs save)

FM27 Steam under Proton on a test save, run in the headless session
(`Tools/fm-headless.sh`, not visible to the user) with a debug editor on the
same display. Game date Mon 13 Jul 2026, 09:00. Each
write went through the editor's UI and acknowledged-write path, was read back
through fm-debug, compared with FM's own screens, then undone. No test value is
left in memory.

**FM caches displayed entities.** Once FM has shown a player, staff member or
club in a session, it keeps showing those values. Navigating away, opening
another entity and reopening it through search does not refresh them. Edit
before FM first displays the entity, or let a day pass: one day of holiday
(Calendar > Go On Holiday) refreshed every cached screen checked. Witnesses:

- Virgil van Dijk (37024025): Crossing (+0x15F, encoded) 4 (raw 20) → 10 (raw
  48). FM's profile, opened after the edit, shows 10. After Undo memory reads 4
  (raw 20), but FM still shows 10 after reopening his profile.
- Spurs (728): facilities shown before the edit stayed "Good" in FM while both
  coaching copies read 18, then 3.

| Write | Witness (never shown in FM before the edit) | Memory | FM after the edit | Undo |
|-------|--------------------------------------------|--------|-------------------|------|
| Player attribute | Van Dijk Crossing | 4 → 10 | 10 on the profile | 4 (raw 20) |
| Academy coaching, both copies (info +0x12C, finance +0x8A6) | Chelsea (630) | 19/19 → 4/4 (recruitment 18 untouched) | Academy Coaching "Fairly Basic"; Youth Recruitment (18) "Excellent" | 19/19, two undo entries, newest first |
| Staff coaching attribute | Mikel Arteta (6701089) Fitness (+0x34, encoded) | 7 (raw 35) → 12 (raw 58) | "Good" (on the same profile 10–11 Average, 12–14 Good, 15–17 Very Good, 18–19 Outstanding) | 7 (raw 35) |
| Transfer budget (finance +0x7C4) | Spurs, already shown | 25,900,000 → 40,000,000 | still £25.9M until one day of holiday, then the Portal showed £40M (Tue 14/7/2026) | 25,900,000; finance pointer unchanged across the day |
| Balance (finance +0x0C) | Spurs, already shown | 173,975,262 → 201,234,567 | Club > Finances: "Overall Balance £201M" after one day of holiday (Fri 17/7/2026) | Restored by a manual edit to 173,975,262 (undo stack lost, see "Second write pass") |

The same day of holiday refreshed Van Dijk's profile: FM showed Crossing 4
again, matching memory after Undo.

Read checks in the same session: Van Dijk's 36 visible attributes, height,
DOB, caps 96/13 and U21 3/0 match FM. His wage, 350,000, lies within FM's
scouted range of £325K–£375K. Arteta's coaching, mental and knowledge labels
match, as do his contract (£375K p/w, 30/6/2030) and DOB. Squad status 4 =
"Squad Player" (Merino) and 1 = "Star Player" (Van Dijk). Squad numbers
Merino 23 and Rice 41 match their Arsenal shirts. Spurs' balance (finance+0x0C)
reads 173,975,262 and FM shows £173,975,262. Facility labels: Academy Coaching
16 "Good" (Spurs) and 17 "Excellent" (Arsenal); Youth Recruitment 18 "Excellent"
(Chelsea).

## Fields imported from Jackhamerp24

Source **W**: [Jackhamerp24/Football-Manager-27-Editor `offsets/layouts/windows.json`](https://github.com/Jackhamerp24/Football-Manager-27-Editor/blob/80f2d27/offsets/layouts/windows.json), commit `80f2d27`, fetched 2026-11-23; **not checked here**. Checked record paths, types, scales and masks against all eight Windows profiles in the same `offsets/` tree:

- Steam: `27.0.0+2486695`, `27.0.0+2493426`, `27.0.1+2494687`, `27.0.1+2503222`, `27.1.0+2505117`.
- Game Pass: `27.0.0+2493426`, `27.0.1+2494687`, `27.1.0+2505117`.

Every field in the additions table has the same placement and representation in those profiles. Module RVAs and class addresses are build-specific, not record fields. `contract` below is player `+0x330` → contract; `info` is club `+0x100` → info; `finance` is club `+0x150` → full-size finance. Compact finance is not imported. `DateDayYear` is a packed two-word date; where the low word contains flags, read only its low nine bits as day-of-year and preserve the others on any future write. Nonnegative signed source fields use the equivalent existing unsigned encoding only within the source's documented valid domain.

| Key | Offset | Source type | Encoding | Source |
| --- | --- | --- | --- | --- |
| `p_sharpness` | `+0x258` | i16 | `RawCapped(10000)`, 100 per percentage point | W |
| `p_fitness` | `+0x25C` | i16 | `RawCapped(10000)`, 100 per percentage point | W |
| `p_body_type` | `+0x230` | u8 | `Direct`, body type code | W |
| `p_nationality_info` | `+0x26E` | u8 | `Direct`, nationality status code | W |
| `p_contract_loyalty_bonus` | `contract+0x38` | i32 | `RawU32`, nonnegative £/week | W |
| `p_future_playing_time` | `contract+0xB8` | u8 | `Direct`, playing time code | W |
| `p_future_playing_time_year` | `contract+0xBC` | i16 | `Raw`, use only positive valid years | W |
| `s_coaching_player` | `+0x2A` | u8 | `Encoded`, x5 | W |
| `s_judge_team_data` | `+0x3D` | u8 | `Encoded`, x5 | W |
| `s_present_data` | `+0x3E` | u8 | `Encoded`, x5 | W |
| `s_flamboyancy` | `+0x24` | u8 | `Direct` | W |
| `s_free_roles` | `+0x15` | u8 | `Direct` | W |
| `s_marking` | `+0x17` | u8 | `Direct` | W |
| `s_offside` | `+0x18` | u8 | `Direct` | W |
| `s_sitting_back` | `+0x20` | u8 | `Direct` | W |
| `s_use_of_playmaker` | `+0x21` | u8 | `Direct` | W |
| `s_use_of_subs` | `+0x22` | u8 | `Direct` | W |
| `c_ownership_type` | `info+0x129` | u8 | `Direct`, ownership code | W |
| `c_chairperson_title` | `info+0x12A` | u8 | `Direct`, title code | W |
| `c_chairman_status` | `info+0xDE` | i16 | `Raw`, nonnegative 0–10000; not owner type/status | W |
| `c_morale` | `info+0x121` | u8 | `Direct` | W |
| `c_youth_importance` | `info+0x126` | u8 | `Direct` | W |
| `c_transfer_revenue_pct` | `finance+0x7D0` | i32 | `RawU32`, 0–100% | W |
| `c_rich_benefactor` | `finance+0x34` | u8 | `Direct`, benefactor code | W |
| `c_stadium_rental` | `finance+0x7F8` | i32 | `RawU32`, nonnegative £/year | W |
| `c_max_wage` | `finance+0x80C` | i32 | `RawU32`, nonnegative | W |
| `c_embargo_start` | `finance+0x24` | date | `DateDayYear` | W |
| `c_embargo_end` | `finance+0x28` | date | `DateDayYear` | W |
| `c_embargo_appeal` | `finance+0x2C` | date | `DateDayYear` | W |
| `c_embargo_age` | `finance+0x30` | u8 | `Direct` | W |
| `c_embargo_reason` | `finance+0x33` | u8 | `Direct`, reason code | W |
| `st_environment` | `+0xB0` | u8 | `Direct`, environment code | W |
| `st_pitch_last_relaid` | `+0x28` | date | `DateDayYear` | W |
| `st_pitch_relay_required` | `+0x2C` | date | `DateDayYear` | W |
| `st_build_date` | `+0x30` | date | `DateDayYear` | W |
| `st_rebuild_date` | `+0x34` | date | `DateDayYear` | W |
| `st_latitude` | `+0x70` | f32 | `F32Raw` | W |
| `st_longitude` | `+0x74` | f32 | `F32Raw` | W |
| `st_seat_colour` | `+0x78` | u32 | `RawU32`, `0xAARRGGBB` | W |
| `st_min_pitch_length` | `+0xA0` | i16 | `Raw`, decimetres (metres × 10) | W |
| `st_min_pitch_width` | `+0xA2` | i16 | `Raw`, decimetres (metres × 10) | W |
| `st_max_pitch_length` | `+0xA4` | i16 | `Raw`, decimetres (metres × 10) | W |
| `st_max_pitch_width` | `+0xA6` | i16 | `Raw`, decimetres (metres × 10) | W |
| `st_pitch_condition` | `+0xA8` | i16 | `RawCapped(200)` | W |
| `st_decay` | `+0xAA` | u8 | `Direct` | W |
| `st_pitch_deterioration` | `+0xAC` | u8 | `Direct` | W |
| `st_pitch_type` | `+0xAD` | u8 | `Direct`, pitch type code | W |
| `st_pitch_recovery` | `+0xAE` | u8 | `Direct` | W |
| `st_national_team_use` | `+0xB1` | u8 | `Direct`, usage code | W |
| `st_national_u21_use` | `+0xB2` | u8 | `Direct`, usage code | W |
| `st_national_u19_use` | `+0xB3` | u8 | `Direct`, usage code | W |
| `st_owner_type` | `+0xB4` | u8 | `Direct`, owner type code | W |

The existing staff and human-manager attribute panels pick up the standard staff fields, and the read-only Stadium tab can show the environment code. Other additions are schema-only: no condition, new contract, club finance or pitch editing controls were wired.

### Corroborated existing offsets

| Record | Count | Matches |
| --- | ---: | --- |
| Player | 98 | 54 scaled attributes `+0x15F..+0x194`, 14 positions (`+0x150` and `+0x152..+0x15E`; source does not map sweeper), eight personality bytes `+0x2F8..+0x2FF`, names/UID/DOB `+0x2C8/+0x2D8/+0x2E0/+0x2E8/+0x294/+0x310`, height `+0x22E`, CA/PA `+0x264/+0x266`, three reputations `+0x25E/+0x260/+0x262`, morale `+0x26C`, caps/goals `+0x3BC/+0x3BE/+0x3C0/+0x3C1`, four appearance bytes `+0x315..+0x318`, joined club date `+0x3A4`. |
| Staff | 51 | 38 existing standard ratings (21 scaled, 17 direct); CA/PA and reputations `+0xD4..+0xDC`. In staff coordinates, ID `+0x10C`, names `+0x140/+0x150/+0x158/+0x160`, nation pointer `+0x168`, personality block `+0x170`, DOB `+0x188`; the source expresses these relative to the person block at `+0x100` for ordinary staff. |
| Club/team | 29 | Club ID `+0x0C`, gender `+0xB9`, full/short names `+0xC0/+0xC8`, senior-team reputation `+0xA8`; info year `+0xD8`, season tickets `+0xC0`, social followers `+0xF8`, training `+0x120`, youth facilities/coaching/recruitment `+0x12B..+0x12D`, first four supporter fractions `+0x106..+0x109` and six supporter ratings `+0x114..+0x119`; attendance `club+0xB0 → +0x68/+0x6C/+0x70`; full finance balance `+0x0C`, transfer budget remaining `+0x7C4`, wage budget `+0x808`, used `+0x814`. |
| Player contract | 6 | Wage `+0x20`, expiry `+0x48`, playing time `+0x54`, squad number `+0x5D`, status flags `+0x57` (loan bit `0x02`, in the profiles that specify it), read-only type byte `+0xC3` (scoped Steam `27.0.0+2486695` inspection). Player contract and contract team/club paths also agree. |
| Stadium | 10 | UID `+0x0C`, name `+0x40`, owner `+0x90`, five capacities `+0x7C..+0x8C`, length/width `+0x98/+0x9A` in decimetres. All remain read-only in this UI. |

Agreement here is on offsets, not a new write verification. For example, source contract number is signed with `-1` unset (the existing widget uses the equivalent `0xFF` sentinel); club balance is signed i32 even though the schema's legacy `Raw` annotation and the panel's four-byte read do not make that signedness explicit. Steam `27.0.0+2486695` also matches the existing policy club class RVA `0x4CDA1F8`, contract class RVA `0x4B00AE8`, and contract owner pointer at `+0x08`; no policy or type editor changes are implied.

### Conflicts

| Field | Our schema | Source |
| --- | --- | --- |
| Asking price | Player `+0x238`; `+0x234` is the separately witnessed market value | Jackhamerp24 uses `+0x234`; FMLibreEditor agrees with our `+0x238`. |
| Senior debut | Player `+0x3A8` | Calls that slot **Arrived in Country** |
| Contract start | Player `+0x250` | Contract `+0x44` |
| Contract signed | Contract `+0x44` | Jackhamerp24 reads `+0x4C` as signed (`joinedDate`); FMLibreEditor agrees with `+0x44` and identifies `+0x4C` as joined. |
| Injury type name | Injury type object `+0x20` | Injury type object `+0x18` |
| Club nation | `+0xE8` (the club's own nation) | Jackhamerp24 uses `+0xD8` (the league's nation in our samples); FMLibreEditor agrees with `+0xE8`. |
| Average match ticket price | Finance `+0x864` | Jackhamerp24 uses `+0x10`; FMLibreEditor agrees with `+0x864`. |
| Supporter mix | Info `+0x106..+0x10B`: hardcore, core, family, fair-weather, corporate, casual | Both sources agree. FM27 retains the shared key `c_sup_other` but labels it **Corporate %** and reads `+0x10A`; Casual moves to `+0x10B`. FM24 and FM26 are unchanged. |
| Corporate facilities | Finance `+0x8A9` before 27.1.0; `+0x8AD` on Steam, Game Pass and Epic 27.1.0 | Both sources agree on the move. FMLibreEditor reports 30 of 30 Steam clubs reading the old value at `+0x8AD`, and zero at `+0x8A9`. Epic uses the matching Steam layout. Not checked here on 27.1.0. |

### Skipped leads

| Lead | Source offsets and reason not imported |
| --- | --- |
| Wage bill and former entries | Finance wage bill `+0x810`, spend this season `+0x4CC`, month transfer spend `+0x29C`, player sale totals `+0x32C/+0x55C`; derived/history counters, no read-only field flag. Wage used `+0x814` already has a read-only UI row. |
| Player/contract flags | Player non-EU in Italy `+0x278/0x08`, retirement after current spell `+0x2A1/0x80`, retirement planned `+0x2A0/0x01`; contract rolling `+0x2B/0x08`. No bit-mask encoding. |
| Partial player/contract fields | Player person index `+0x290` not in 27.0.0; previous playing time `contract+0x55` not in 27.0.0; no new generic contract type field. |
| Club status and colours | Status `+0x16A` not in 27.0.0 source profiles. Foreground/background `+0xB0 → +0xA0/+0xA8` (u32 colours) not in Steam `27.0.0+2486695`; would need the `stadium` sub-record grown from `0x98` to `0xAC` only when the path is validated. |
| Staff human-manager ratings | Human-only, unshifted `+0x42D..+0x433`: financial control, squad discipline, club/player loyalty, tactical consistency, domestic-player bias, hands-on approach, media handling. Raw u8, 1–100; regular staff buffers are `0x240` bytes. The manager read already spans these offsets (`0x240 + 0x340`) but truncates; retain these bytes only for a verified manager, not by increasing the generic staff read size. |
| Staff extras and allowances | Embedded person `+0x134/+0x136` caps/goals only specified from 27.0.1 onward, licence/roles `+0x13C/+0xD0` already mapped. On 27.1.0, team manager `+0x80`, manager MSCC `+0x388`, extra staffing `mscc+0x116C`. |
| Stadium international dimensions | `+0x9C/+0x9E`, present as `intLength`/`intWidth` throughout (typed fields omitted in some profiles); signed decimetres with a nonpositive unset sentinel (`0xFFFF` observed), not an unsigned length. |
| Stadium flags and stands | `+0xB6`: covered `0x01`, undersoil heating `0x02`, extinct `0x04`, retractable roof `0x40`, not for continental finals `0x80`; `+0xAB`: training ground `0x04`, digital boards `0x40`. Stand data pointer `+0x20`, eight `0x08`-byte records, flags `+0x07`. No bit-mask encoding or new list support. |
| Stadium list locator | Windows `stadium.listOffset` is not uniform: `0x560` (Steam 27.0.0 and Game Pass 27.1.0), `0x640` (Steam 27.0.1), `0x580` (Steam 27.1.0), `0x540` (Game Pass 27.0.0), `0x780` (Game Pass 27.0.1). This is the source's list-container path, not an offset in a stadium record. |
| Player medical, relations and preferences | Medical `+0xF8` (injuries stride `0x38`, bans vector `+0x18`, stride `0x20`); relations `+0x300`, stride `0x10`; preferred moves `+0x348`; languages `+0x378`, stride `0x10`; tactics holder `+0x100`, role vector `+0xC0`. Existing code here is unchanged. |
| Promises/career plans and cohesion | Player promise holder `+0x360`, stride `0x60`; career plan `+0x350`, stride `0x10`; cohesion vector `+0x18`, stride `0x08` in its container. |
| Contract lists and offers | Unhappiness pointer `+0x30`, stride `0x1C`; clauses `+0x68` already read here; pending holder at player `+0x328`, pending clauses `+0x60`; current loan holder player `+0x338`. |
| Team and staff lists | Team squad `+0x38`, captain `+0x88`, vice captain `+0x90`, classification `+0x28`, age limit `+0x2C`; club team list `+0x18`, details `+0xA0`, medical/coaching/scouting staff `+0x60/+0x78/+0x90`. No new pointers or derived classifications imported. |
| Club finance lists | Sponsors club `+0x130` (stride `0x18`), debts club `+0x100 → +0x50` (stride `0x1C`), statements finance `+0x278` (five periods, stride `0x118`, income `+0x9C`). |
| Club relationship and planning lists | Relationships club `+0x48`, stride `0x10`; vision `+0xC8 → +0x78`; affiliations `+0x118`, stride `0x38`; regional divisions `+0x138`, stride `0x0C`; transfer clauses `+0xB0` (source lookup is class-sensitive). |
| Nations, competitions, awards, cities | Nation from player `+0x2F0`, nation UID/name `+0x0C/+0x18`; competition from team `+0x50`, UID/name/reputation `+0x0C/+0x40/+0x188`; award UID/name/reputation `+0x0C/+0x30/+0x80`; city from player `+0x308`, UID/name/nation `+0x0C/+0x18/+0x20`. No independent entity model yet. |
| Patches, hooks and unlockables | Outside this record import, including manager unlockable bits at manager `+0x3FC` on 27.1.0. |

## Corroboration from FMLibreEditor

[FMLibreEditor Windows FM27 profiles](https://github.com/tozmoz/FMLibreEditor/tree/3db3d77/profiles/fm27),
commit `3db3d77`, fetched 2026-11-23. These are source observations, not live
verification here. The PE identities and player, staff and club array RVAs
match for every overlapping Windows profile. The source also has a Game Pass
Launch Preview profile (`0.9.2355.0`) that is not imported here.

- The Steam profiles supply the previously missing packed `DateDayYear` static
  RVAs. The Epic 27.1.0 profile adds a PE identity and shares the Steam 27.1.0
  addresses. FMLibreEditor reports that Epic was linked about four minutes
  after Steam 26620374 and that its probe found every observed address in
  the same place. The editor reuses the Steam stadium and class addresses.
- `layout.toml` and the 27.1.0 profiles resolve the supporter and corporate
  facilities conflicts above and corroborate asking price, contract signed,
  club nation and ticket price.
- `layout.toml` maps signed player jadedness (`p_fatigue`, player `+0x25A`,
  i16), contract happiness (`+0x5A`, i8) and playing-time happiness
  (`+0x5C`, i8). The editor allows jadedness edits from −500 to 1,000 and
  shows both happiness scores read-only. The new signed encodings also allow
  Jackhamerp24's season transfer budget (`finance+0x7C8`, i32 pounds) to be
  shown read-only without changing the existing budget at `+0x7C4`.
- The gated, read-only contract inspector uses `contract+0xC3` (u8) for
  type: 0 Part-Time, 1 Full-Time, 2 Amateur, 3 Youth, 4 Non-Contract,
  10 Senior Minimum Salary, 11 Senior (MLS). It also reports the job code
  (`contract+0x26`, u8). No generic type editor or wider inspection access
  is enabled. The city of birth (`player+0x308` → city name `+0x18`) was already
  mapped and shown read-only.
- Unmapped leads: game-generated (`player+0x2A0`, mask `0x08`) and women
  (`player+0x2A1`, mask `0x10`) have no generic bit-mask field encoding.
  Director of football (`club+0x148`, staff object pointer) has no existing
  club-to-staff field resolver.

## Imported builds

The [Jackhamerp24 profiles](https://github.com/Jackhamerp24/Football-Manager-27-Editor/tree/80f2d27/offsets)
are from commit `80f2d27`; the FMLibreEditor profiles
are from commit `3db3d77`. Both were fetched 2026-11-23. Imported values are
not checked here. The original Steam build's date and arrays were checked
earlier; only its PE identity is imported here.

| Build | Source profile | PE timestamp / SizeOfImage | Packed `DateDayYear` RVA | Human manager |
|-------|----------------|-----------------------------|--------------------------|---------------|
| Steam 27.0.0+2486695 (26227640) | `profiles/fm27/steam-26227640.toml` (PE) | `0x6ADFB11C` / `0x19E69000` | `0x56AD378` | `0x4CC086C` |
| Steam 27.0.0+2493426 (26340721) | `offsets/27.0.0+2493426-steam.json`; `profiles/fm27/steam-26340721.toml` (date) | `0x6AE565AF` / `0x1821C000` | `0x56AF378` | `0x4CC286C` from the installed DLL |
| Steam 27.0.1+2494687 (26385295) | `offsets/27.0.1+2494687-steam.json`; `profiles/fm27/steam-26385295.toml` (date) | `0x6AE8B5A4` / `0x17CB9000` | `0x57CA3B8` | Runtime RTTI lookup |
| Steam 27.0.1+2503222 (26577676) | `offsets/27.0.1+2503222-steam.json`; `profiles/fm27/steam-26577676.toml` (date) | `0x6AF38E5C` / `0x185FA000` | `0x57CA3B8` | Runtime RTTI lookup |
| Steam 27.1.0+2505117 (26620374) | `offsets/27.1.0+2505117-steam.json`; `profiles/fm27/steam-26620374.toml` (date) | `0x6AF5C68F` / `0x18878000` | `0x58268E0` | Runtime RTTI lookup |
| Steam 27.1.1+2511875 (26797085) | `offsets/27.1.1+2511875-steam.json`; `profiles/fm27/steam-26797085.toml` (date); fetched 2026-11-26 | `0x6AFF57A2` / `0x1849A000` | `0x58268E0` | `0x4E2170C` from the live RTTI census, see "Steam 27.1.1 build" |
| Steam 27.2.0+2531741 (27154886) | `profiles/fm27/steam-27154886.toml` (arrays, date, PE); fetched 2026-12-10 | `0x6B132166` / `0x17FCC000` | `0x5883560` | `0x4E7BF7C` from the live RTTI scan, see "Steam 27.2.0 build" |
| Steam 27.2.1+2536568 (27314995) | Contributor's live scan; `profiles/fm27/steam-27314995.toml` (arrays, date, PE) at `16b24d9`, fetched 2026-12-15 | `0x6B1BD38E` / `0x188FF000` | `0x5884560` | `0x4E7CF7C` from the live RTTI scan, see "Steam 27.2.1 build" |
| Game Pass 27.0.0+2493426 | `offsets/27.0.0+2493426-gamepass.json` | `0x6AE563A1` / `0x175DA000` | `0x56257C8` | Runtime RTTI lookup |
| Game Pass 27.1.1+2511875 (0.9.2562.0) | `offsets/27.1.1+2511875-gamepass.json`; `profiles/fm27/gamepass-0.9.2562.0.toml` (arrays, date); fetched 2026-12-01 | `0x6AFF583B` / `0x17624000` | `0x539BD10` | `0x4A451CC`, see "Store package 0.9.2562.0" |
| Epic 27.1.0 | `profiles/fm27/epic-27.1.0.toml` | `0x6AF5C793` / `0x18095000` | `0x58268E0` | Runtime RTTI lookup |

The two Steam 27.0.1 packages share one address set. Staff, clubs and stadium
RVAs are derived from the player-data RVA using the deltas in existing FM27
schemas: `+0x48`, `+0x1B8` and `-0x80`, respectively. Each player, staff and
club vector's end pointer is 8 bytes after its data pointer. The source also
supplies the full-finance and player-coach class RVAs. The already-recorded
Game Pass 27.0.1 and 27.1 builds also gain PE identities from their profiles.

The installed Steam 27.0.0+2493426 DLL matches the profile's PE identity and
has module-header fingerprint `0xCB99521F57D42B51`. Its `HUMAN_NON_PLAYER`
object starts with a virtual-base table pointer, not a virtual function table
pointer. The table at RVA `0x4CC286C` holds signed 32-bit entries `[0, 0x440,
0x468]`, and MSVC RTTI identifies secondary vftables at RVAs `0x4CC28D8`
and `0x4CC2888` with matching subobject offsets `0x440` and `0x468`. The
recorded Steam 27.0.0+2486695 vbtable is `0x4CC086C`, a build delta of `0x2000`.
The manager's person-block shift remains `0x340` (`0x440 - 0x100`).
