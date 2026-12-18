//! Team export page: writes a selected team's players to JSON or CSV.
use crate::cache::{CachedPlayer, EntityCache};
use crate::fields::{Category, Entity, Field, ReleaseLayout};
use crate::game_date::GameDate;
use crate::player::PlayerOrigin;
use eframe::egui;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SortField {
    #[default]
    Name,
    Age,
    Ca,
    Pa,
}

impl SortField {
    fn label(self) -> &'static str {
        match self {
            SortField::Name => "Name",
            SortField::Age => "Age",
            SortField::Ca => "CA",
            SortField::Pa => "PA",
        }
    }
}

#[derive(Clone, Copy)]
pub struct ExportOptions {
    pub club: u32,
    pub sort: SortField,
    pub include_ca_pa: bool,
    pub full_export: bool,
}

struct PendingExport {
    request_id: u64,
    options: ExportOptions,
    csv: bool,
}

/// Asks the worker for the origin names of the players being exported.
pub struct OriginRequest {
    pub request_id: u64,
    pub players: Vec<u64>,
}

#[derive(Default)]
pub struct ExportState {
    club: Option<u32>,
    club_query: String,
    sort: SortField,
    include_ca_pa: bool,
    full_export: bool,
    csv_export: bool,
    status: Option<String>,
    pending: Option<PendingExport>,
    next_request_id: u64,
}

impl ExportState {
    /// Never retain a prior save's team selection or pending export.
    pub fn clear(&mut self) {
        // Request ids keep increasing so a late result for a cleared request is ignored.
        let next_request_id = self.next_request_id;
        *self = Self {
            next_request_id,
            ..Self::default()
        };
    }

    /// Finish the pending export once its origin names arrive. Without them
    /// (for example after the game closed) the file is still written, with
    /// nationality and city of birth left empty.
    pub fn receive(
        &mut self,
        request_id: u64,
        result: Result<HashMap<u64, PlayerOrigin>, String>,
        schemas: Option<&'static ReleaseLayout>,
        today: Option<GameDate>,
        cache: Option<&EntityCache>,
    ) {
        if self
            .pending
            .as_ref()
            .is_none_or(|pending| pending.request_id != request_id)
        {
            return;
        }
        let Some(pending) = self.pending.take() else {
            return;
        };
        let (Some(schemas), Some(cache)) = (schemas, cache) else {
            self.status = Some("Export failed: the save is no longer loaded".to_owned());
            return;
        };
        let (origins, origin_error) = match result {
            Ok(origins) => (origins, None),
            Err(error) => (HashMap::new(), Some(error)),
        };
        let (exported, label, extension) = if pending.csv {
            (
                export_team_csv(schemas, cache, pending.options, &origins, today),
                "CSV",
                "csv",
            )
        } else {
            (
                export_team_json(schemas, cache, pending.options, &origins, today),
                "JSON",
                "json",
            )
        };
        let contents = match exported {
            Ok(contents) => contents,
            Err(error) => {
                self.status = Some(format!("Export failed: {error}"));
                return;
            }
        };
        let team = cache
            .club_names
            .get(&pending.options.club)
            .map_or("team", String::as_str);
        let Some(path) = rfd::FileDialog::new()
            .add_filter(label, &[extension])
            .set_file_name(format!("{}.{extension}", file_stem(team)))
            .save_file()
        else {
            return;
        };
        self.status = Some(match (std::fs::write(&path, contents), origin_error) {
            (Ok(()), None) => format!("Exported to {}", path.display()),
            (Ok(()), Some(error)) => format!(
                "Exported to {} without nationality and city of birth ({error})",
                path.display()
            ),
            (Err(error), _) => format!("Export failed: {error}"),
        });
    }
}

/// Ordered attribute map that keeps the ranking order used to build it.
struct AttributeMap(Vec<(String, u8)>);

impl Serialize for AttributeMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct ExportedPlayer {
    name: String,
    age: Option<u8>,
    position: Option<String>,
    #[serde(rename = "bestAttributes", skip_serializing_if = "Option::is_none")]
    best_attributes: Option<AttributeMap>,
    #[serde(rename = "worstAttributes", skip_serializing_if = "Option::is_none")]
    worst_attributes: Option<AttributeMap>,
    #[serde(flatten)]
    groups: Option<GroupedAttributes>,
    nationality: Option<String>,
    #[serde(rename = "cityOfBirth")]
    city_of_birth: Option<String>,
    height: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ca: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pa: Option<u8>,
    #[serde(skip)]
    sort_ca: u8,
    #[serde(skip)]
    sort_pa: u8,
}

const ATTRIBUTE_CATEGORIES: [Category; 5] = [
    Category::Technical,
    Category::SetPieces,
    Category::Mental,
    Category::Physical,
    Category::Goalkeeping,
];

fn primary_position(schemas: &'static ReleaseLayout, player: &CachedPlayer) -> Option<String> {
    let mut best: Option<(u8, &'static str)> = None;
    for field in schemas
        .fields_for_category(Entity::Player, Category::Positions)
        .iter()
    {
        if let Some(value) = crate::best_xi::attribute(schemas, player, field.key)
            && best.is_none_or(|(best_value, _)| value > best_value)
        {
            best = Some((value, field.label));
        }
    }
    best.map(|(_, label)| label.to_owned())
}

fn is_goalkeeper(schemas: &'static ReleaseLayout, player: &crate::cache::CachedPlayer) -> bool {
    // Match the existing GK classification threshold.
    crate::best_xi::attribute(schemas, player, "pos_gk").is_some_and(|value| value >= 17)
}

fn ranked_attributes(
    schemas: &'static ReleaseLayout,
    player: &crate::cache::CachedPlayer,
) -> Vec<(u8, &'static Field)> {
    let goalkeeper = is_goalkeeper(schemas, player);
    let mut ranked: Vec<(u8, &'static Field)> = schemas
        .player_fields
        .iter()
        .filter(|field| ATTRIBUTE_CATEGORIES.contains(&field.category) && field.offset.is_some())
        .filter(|field| match field.category {
            Category::Goalkeeping => goalkeeper,
            // Goalkeepers only retain Passing from the outfield technical and
            // set-piece groups.
            Category::Technical => !goalkeeper || field.key == "passing",
            Category::SetPieces => !goalkeeper,
            _ => true,
        })
        .filter_map(|field| {
            crate::best_xi::attribute(schemas, player, field.key).map(|value| (value, field))
        })
        .collect();
    ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    ranked
}

/// Convert a schema field key (e.g. `free_kicks`, `p_versatility`) to a camelCase
/// JSON key (e.g. `freeKicks`, `versatility`).
fn attribute_key(key: &str) -> String {
    let key = key.strip_prefix("p_").unwrap_or(key);
    let mut out = String::with_capacity(key.len());
    let mut capitalize = false;
    for ch in key.chars() {
        if ch == '_' {
            capitalize = true;
        } else if capitalize {
            out.extend(ch.to_uppercase());
            capitalize = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn attribute_entry((value, field): &(u8, &'static Field)) -> (String, u8) {
    (attribute_key(field.key), *value)
}

#[derive(Serialize)]
struct GroupedAttributes {
    #[serde(rename = "technicalAttributes")]
    technical: AttributeMap,
    #[serde(rename = "goalkeepingAttributes")]
    goalkeeping: AttributeMap,
    #[serde(rename = "mentalAttributes")]
    mental: AttributeMap,
    #[serde(rename = "physicalAttributes")]
    physical: AttributeMap,
    #[serde(rename = "hiddenAttributes")]
    hidden: AttributeMap,
    #[serde(rename = "personalityAttributes")]
    personality: AttributeMap,
}

impl GroupedAttributes {
    fn values(&self) -> impl Iterator<Item = (&str, u8)> {
        [
            &self.technical,
            &self.goalkeeping,
            &self.mental,
            &self.physical,
            &self.hidden,
            &self.personality,
        ]
        .into_iter()
        .flat_map(|map| map.0.iter().map(|(key, value)| (key.as_str(), *value)))
    }
}

fn full_attributes(
    schemas: &'static ReleaseLayout,
    player: &crate::cache::CachedPlayer,
) -> GroupedAttributes {
    let mut groups = GroupedAttributes {
        technical: AttributeMap(Vec::new()),
        goalkeeping: AttributeMap(Vec::new()),
        mental: AttributeMap(Vec::new()),
        physical: AttributeMap(Vec::new()),
        hidden: AttributeMap(Vec::new()),
        personality: AttributeMap(Vec::new()),
    };
    for field in schemas
        .player_fields
        .iter()
        .filter(|field| field.offset.is_some())
    {
        let Some(value) = crate::best_xi::attribute(schemas, player, field.key) else {
            continue;
        };
        let target = match field.category {
            // Set pieces are grouped with technical attributes.
            Category::Technical | Category::SetPieces => &mut groups.technical,
            Category::Goalkeeping => &mut groups.goalkeeping,
            Category::Mental => &mut groups.mental,
            Category::Physical => &mut groups.physical,
            Category::Hidden => &mut groups.hidden,
            Category::Personality => &mut groups.personality,
            _ => continue,
        };
        target.0.push((attribute_key(field.key), value));
    }
    groups
}

fn height_cm(schemas: &'static ReleaseLayout, player: &crate::cache::CachedPlayer) -> Option<u16> {
    let value = crate::fields::read_field_int(&(), &player.raw, schemas.field("p_height")?)?;
    (1..=250).contains(&value).then_some(value as u16)
}

fn best_and_worst_attributes(
    schemas: &'static ReleaseLayout,
    player: &crate::cache::CachedPlayer,
) -> (AttributeMap, AttributeMap) {
    let ranked = ranked_attributes(schemas, player);
    let best = ranked.iter().take(10).map(attribute_entry).collect();
    let mut ascending = ranked;
    ascending.sort_by_key(|entry| entry.0);
    let worst = ascending.iter().take(7).map(attribute_entry).collect();
    (AttributeMap(best), AttributeMap(worst))
}

/// The selected club's current squad, once per player object.
fn team_players(cache: &EntityCache, club: u32) -> Vec<&CachedPlayer> {
    let mut seen = HashSet::new();
    cache
        .players
        .iter()
        .filter(|p| {
            p.addr > 0x10000
                && p.addr < 0x7FFFFFFFFFFF
                && crate::best_xi::in_scope(p, cache, Some(club))
                && seen.insert(p.addr)
        })
        .collect()
}

fn export_rows(
    schemas: &'static ReleaseLayout,
    cache: &EntityCache,
    options: ExportOptions,
    origins: &HashMap<u64, PlayerOrigin>,
    today: Option<GameDate>,
) -> Vec<ExportedPlayer> {
    let mut rows: Vec<ExportedPlayer> = team_players(cache, options.club)
        .into_iter()
        .map(|p| {
            let (best_attributes, worst_attributes) = if options.full_export {
                (None, None)
            } else {
                let (best, worst) = best_and_worst_attributes(schemas, p);
                (Some(best), Some(worst))
            };
            let origin = origins.get(&p.addr);
            ExportedPlayer {
                name: if p.name.trim().is_empty() {
                    format!("Player {}", p.uid)
                } else {
                    p.name.clone()
                },
                age: crate::ui::entity_header::age(schemas, today, &p.raw, "p_dob"),
                position: primary_position(schemas, p),
                best_attributes,
                worst_attributes,
                groups: options.full_export.then(|| full_attributes(schemas, p)),
                nationality: origin.and_then(|o| o.nationality.clone()),
                city_of_birth: origin.and_then(|o| o.birthplace.clone()),
                height: height_cm(schemas, p),
                ca: options.include_ca_pa.then_some(p.ca),
                pa: options.include_ca_pa.then_some(p.pa),
                sort_ca: p.ca,
                sort_pa: p.pa,
            }
        })
        .collect();
    let by_name = |a: &ExportedPlayer, b: &ExportedPlayer| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    };
    rows.sort_by(|a, b| {
        let primary = match options.sort {
            SortField::Name => std::cmp::Ordering::Equal,
            // Players with an unknown age sort last.
            SortField::Age => a
                .age
                .is_none()
                .cmp(&b.age.is_none())
                .then(a.age.cmp(&b.age)),
            SortField::Ca => b.sort_ca.cmp(&a.sort_ca),
            SortField::Pa => b.sort_pa.cmp(&a.sort_pa),
        };
        primary.then_with(|| by_name(a, b))
    });
    rows
}

/// Build the JSON document for one selected team.
pub fn export_team_json(
    schemas: &'static ReleaseLayout,
    cache: &EntityCache,
    options: ExportOptions,
    origins: &HashMap<u64, PlayerOrigin>,
    today: Option<GameDate>,
) -> Result<String, String> {
    let rows = export_rows(schemas, cache, options, origins, today);
    serde_json::to_string_pretty(&rows).map_err(|error| error.to_string())
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn csv_optional(value: Option<&str>) -> String {
    value.map_or_else(String::new, csv_field)
}

fn csv_number<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

fn full_attribute_columns(schemas: &'static ReleaseLayout) -> Vec<String> {
    schemas
        .player_fields
        .iter()
        .filter(|field| field.offset.is_some())
        .filter(|field| {
            matches!(
                field.category,
                Category::Technical
                    | Category::SetPieces
                    | Category::Mental
                    | Category::Physical
                    | Category::Goalkeeping
                    | Category::Hidden
                    | Category::Personality
            )
        })
        .map(|field| attribute_key(field.key))
        .collect()
}

/// Build a flat CSV document for one selected team using the full export fields.
pub fn export_team_csv(
    schemas: &'static ReleaseLayout,
    cache: &EntityCache,
    options: ExportOptions,
    origins: &HashMap<u64, PlayerOrigin>,
    today: Option<GameDate>,
) -> Result<String, String> {
    let options = ExportOptions {
        full_export: true,
        ..options
    };
    let rows = export_rows(schemas, cache, options, origins, today);
    let attribute_columns = full_attribute_columns(schemas);
    let mut header: Vec<String> = vec!["name".into(), "age".into(), "position".into()];
    header.extend(attribute_columns.iter().cloned());
    header.extend(["nationality".into(), "cityOfBirth".into(), "height".into()]);
    if options.include_ca_pa {
        header.extend(["ca".into(), "pa".into()]);
    }
    let mut out = header
        .iter()
        .map(|value| csv_field(value))
        .collect::<Vec<_>>()
        .join(",");
    out.push('\n');
    for row in &rows {
        let attributes: HashMap<&str, u8> = row
            .groups
            .iter()
            .flat_map(GroupedAttributes::values)
            .collect();
        let mut fields: Vec<String> = vec![
            csv_field(&row.name),
            csv_number(row.age),
            csv_optional(row.position.as_deref()),
        ];
        fields.extend(
            attribute_columns
                .iter()
                .map(|key| csv_number(attributes.get(key.as_str()))),
        );
        fields.push(csv_optional(row.nationality.as_deref()));
        fields.push(csv_optional(row.city_of_birth.as_deref()));
        fields.push(csv_number(row.height));
        if options.include_ca_pa {
            fields.push(csv_number(row.ca));
            fields.push(csv_number(row.pa));
        }
        out.push_str(&fields.join(","));
        out.push('\n');
    }
    Ok(out)
}

fn file_stem(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "team".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Draw the page. Returns a request when Export was clicked; the export
/// finishes in `ExportState::receive` once the origin names arrive.
pub fn show(
    ui: &mut egui::Ui,
    state: &mut ExportState,
    cache: Option<&Arc<EntityCache>>,
) -> Option<OriginRequest> {
    let mut request = None;
    ui.horizontal(|ui| {
        ui.label("Team:");
        let team_name = state
            .club
            .and_then(|id| cache.and_then(|c| c.club_names.get(&id)))
            .cloned();
        let label = team_name.as_deref().unwrap_or("Select a team");
        egui::ComboBox::from_id_salt("export_club")
            .selected_text(label)
            .width(185.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show_ui(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.club_query).hint_text("Name or club UID"),
                );
                let Some(cache) = cache else {
                    return;
                };
                let query = state.club_query.trim().to_lowercase();
                let mut clubs: Vec<_> = cache
                    .clubs
                    .iter()
                    .filter(|c| {
                        query.is_empty()
                            || c.name.to_lowercase().contains(&query)
                            || c.uid.to_string() == query
                    })
                    .collect();
                clubs.sort_by(|a, b| a.name.cmp(&b.name).then(a.uid.cmp(&b.uid)));
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        for c in clubs.iter().take(150) {
                            if ui
                                .selectable_value(
                                    &mut state.club,
                                    Some(c.uid),
                                    format!("{} ({})", c.name, c.uid),
                                )
                                .clicked()
                            {
                                ui.memory_mut(|m| m.close_popup());
                            }
                        }
                        if clubs.len() > 150 {
                            ui.weak("Type a team name or club UID to narrow the list.");
                        }
                    });
            });
        let busy = state.pending.is_some();
        let target = state.club.zip(cache).filter(|_| !busy);
        let response = ui.add_enabled(target.is_some(), egui::Button::new("Export"));
        if busy {
            ui.spinner();
            ui.weak("Reading nationality and city of birth\u{2026}");
        }
        match target {
            Some((club, cache)) if response.clicked() => {
                let players: Vec<u64> = team_players(cache, club).iter().map(|p| p.addr).collect();
                if players.is_empty() {
                    state.status =
                        Some("No current players found for this team on this build".to_owned());
                    return;
                }
                let options = ExportOptions {
                    club,
                    sort: state.sort,
                    include_ca_pa: state.include_ca_pa,
                    full_export: state.full_export,
                };
                let request_id = state.next_request_id;
                state.next_request_id += 1;
                state.pending = Some(PendingExport {
                    request_id,
                    options,
                    csv: state.full_export && state.csv_export,
                });
                state.status = None;
                request = Some(OriginRequest {
                    request_id,
                    players,
                });
            }
            None if !busy => {
                response.on_disabled_hover_text("Select a team first");
            }
            _ => {}
        }
    });

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Sort by:");
        egui::ComboBox::from_id_salt("export_sort")
            .selected_text(state.sort.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for sort in [
                    SortField::Name,
                    SortField::Age,
                    SortField::Ca,
                    SortField::Pa,
                ] {
                    ui.selectable_value(&mut state.sort, sort, sort.label());
                }
            });
        ui.checkbox(&mut state.include_ca_pa, "Include CA/PA");
        ui.checkbox(&mut state.full_export, "Full export")
            .on_hover_text("Export all attribute groups instead of best and worst attributes");
        ui.add_enabled(
            state.full_export,
            egui::Checkbox::new(&mut state.csv_export, "CSV export"),
        )
        .on_disabled_hover_text("Enable Full export first")
        .on_hover_text("Export the full export fields as a flat CSV file");
    });
    if let Some(status) = &state.status {
        ui.weak(status);
    }
    request
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::CachedPlayer;
    use crate::fields::{Encoding, FieldLocation};
    use crate::game_version::GameBuild;

    fn player(
        schemas: &'static ReleaseLayout,
        uid: u32,
        club: u32,
        ca: u8,
        pa: u8,
        values: &[(&str, u8)],
    ) -> CachedPlayer {
        let mut raw = vec![0; schemas.player_struct_size];
        for field in schemas.player_fields {
            let Some(FieldLocation::Direct { offset, encoding }) = field.offset else {
                continue;
            };
            match encoding {
                Encoding::Encoded => raw[offset as usize] = 5 * 10 - 2,
                Encoding::Direct => raw[offset as usize] = 10,
                _ => {}
            }
        }
        for &(key, value) in values {
            let location = schemas.field(key).unwrap().offset.unwrap();
            raw[location.offset() as usize] = match location.encoding() {
                Encoding::Encoded => value * 5 - 2,
                _ => value,
            };
        }
        let dob = schemas.field("p_dob").unwrap().offset.unwrap().offset() as usize;
        raw[dob..dob + 2].copy_from_slice(&100u16.to_le_bytes());
        raw[dob + 2..dob + 4].copy_from_slice(&2000u16.to_le_bytes());
        let height = schemas.field("p_height").unwrap().offset.unwrap().offset() as usize;
        raw[height..height + 2].copy_from_slice(&180u16.to_le_bytes());
        CachedPlayer {
            owning_club_id: Some(club),
            addr: 0x20000 + u64::from(uid),
            index: uid as usize,
            name: format!("Player {uid}"),
            uid,
            ca,
            pa,
            dob_year: 2000,
            raw,
            person_shift: 0,
            nation_id: None,
            club_id: Some(club),
            value: None,
        }
    }

    fn origins(cache: &EntityCache) -> HashMap<u64, PlayerOrigin> {
        cache
            .players
            .iter()
            .map(|p| {
                let origin = PlayerOrigin {
                    nationality: Some("Testland".into()),
                    birthplace: Some("Testville".into()),
                };
                (p.addr, origin)
            })
            .collect()
    }

    fn options(sort: SortField, include_ca_pa: bool, full_export: bool) -> ExportOptions {
        ExportOptions {
            club: 42,
            sort,
            include_ca_pa,
            full_export,
        }
    }

    fn export_json(
        players: Vec<CachedPlayer>,
        include_ca_pa: bool,
        full_export: bool,
        today: Option<GameDate>,
    ) -> String {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let cache = cache(players);
        let opts = options(SortField::Name, include_ca_pa, full_export);
        export_team_json(schemas, &cache, opts, &origins(&cache), today).unwrap()
    }

    fn cache(players: Vec<CachedPlayer>) -> EntityCache {
        EntityCache {
            my_clubs: None,
            players,
            staff: vec![],
            clubs: vec![],
            club_names: Default::default(),
        }
    }

    #[test]
    fn json_contains_player_fields_and_excludes_hidden_attributes() {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let p = player(
            schemas,
            1,
            42,
            120,
            180,
            &[
                ("pace", 20),
                ("acceleration", 19),
                ("finishing", 18),
                ("dribbling", 17),
                ("passing", 16),
                ("technique", 15),
                ("stamina", 14),
                ("tackling", 2),
                ("marking", 4),
                ("pos_st", 20),
                ("pos_mc", 12),
                ("p_professionalism", 20),
                ("p_ambition", 20),
                ("consistency", 20),
            ],
        );
        let json = export_json(
            vec![p],
            true,
            false,
            Some(GameDate {
                day: 200,
                year: 2026,
            }),
        );
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let row = &value[0];
        assert_eq!(row["name"], "Player 1");
        assert_eq!(row["age"], 26);
        assert_eq!(row["position"], "ST");
        assert_eq!(row["nationality"], "Testland");
        assert_eq!(row["cityOfBirth"], "Testville");
        assert_eq!(row["height"], 180);
        assert_eq!(row["ca"], 120);
        assert_eq!(row["pa"], 180);
        let best = row["bestAttributes"].as_object().unwrap();
        assert_eq!(best.len(), 10);
        assert_eq!(best["pace"], 20);
        assert_eq!(best["acceleration"], 19);
        assert_eq!(best["finishing"], 18);
        assert_eq!(best["dribbling"], 17);
        assert_eq!(best["passing"], 16);
        assert_eq!(best["technique"], 15);
        assert_eq!(best["stamina"], 14);
        assert_eq!(best.values().filter(|value| **value == 10).count(), 3);
        let worst = row["worstAttributes"].as_object().unwrap();
        assert_eq!(worst.len(), 7);
        assert_eq!(worst["tackling"], 2);
        assert_eq!(worst["marking"], 4);
        assert_eq!(worst.values().filter(|value| **value == 10).count(), 5);
        // Best attributes stay ordered from highest to lowest.
        let pace = json.find("\"pace\": 20").unwrap();
        let passing = json.find("\"passing\": 16").unwrap();
        let stamina = json.find("\"stamina\": 14").unwrap();
        assert!(pace < passing && passing < stamina);
        for hidden in [
            "professionalism",
            "ambition",
            "consistency",
            "leftFoot",
            "rightFoot",
            "handling",
            "aerialReach",
            "commandOfArea",
            "communication",
            "kicking",
            "throwing",
            "oneOnOnes",
            "reflexes",
            "eccentricity",
            "rushingOut",
            "punching",
        ] {
            assert!(best.get(hidden).is_none(), "{hidden} leaked into best");
            assert!(worst.get(hidden).is_none(), "{hidden} leaked into worst");
        }
        let without = export_json(
            vec![player(schemas, 1, 42, 120, 180, &[])],
            false,
            false,
            None,
        );
        let without: serde_json::Value = serde_json::from_str(&without).unwrap();
        assert!(without[0].get("ca").is_none());
        assert!(without[0].get("pa").is_none());

        // Origins the game could not supply are null, not placeholder text.
        let unread = cache(vec![player(schemas, 2, 42, 120, 180, &[])]);
        let opts = options(SortField::Name, false, false);
        let missing = export_team_json(schemas, &unread, opts, &HashMap::new(), None).unwrap();
        let missing: serde_json::Value = serde_json::from_str(&missing).unwrap();
        assert!(missing[0]["nationality"].is_null());
        assert!(missing[0]["cityOfBirth"].is_null());

        let mut no_height = player(schemas, 3, 42, 120, 180, &[]);
        let height = schemas.field("p_height").unwrap().offset.unwrap().offset() as usize;
        no_height.raw[height..height + 2].copy_from_slice(&0u16.to_le_bytes());
        let missing_height = export_json(vec![no_height], false, false, None);
        let missing_height: serde_json::Value = serde_json::from_str(&missing_height).unwrap();
        assert!(missing_height[0]["height"].is_null());
    }

    #[test]
    fn goalkeeper_export_keeps_goalkeeping_and_passing_only() {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let p = player(
            schemas,
            1,
            42,
            120,
            180,
            &[
                ("pos_gk", 20),
                ("handling", 19),
                ("reflexes", 18),
                ("pace", 17),
                ("passing", 16),
                ("crossing", 20),
                ("dribbling", 19),
                ("finishing", 18),
                ("technique", 17),
                ("first_touch", 15),
                ("marking", 2),
                ("corners", 20),
                ("free_kicks", 20),
                ("long_throws", 20),
                ("penalty_taking", 20),
                ("balance", 3),
                ("stamina", 4),
            ],
        );
        let json = export_json(vec![p], false, false, None);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let row = &value[0];
        assert_eq!(row["position"], "GK");
        let best = row["bestAttributes"].as_object().unwrap();
        assert_eq!(best.len(), 10);
        assert_eq!(best["handling"], 19);
        assert_eq!(best["reflexes"], 18);
        assert_eq!(best["pace"], 17);
        assert_eq!(best["passing"], 16);
        assert_eq!(best.values().filter(|value| **value == 10).count(), 6);
        let worst = row["worstAttributes"].as_object().unwrap();
        assert_eq!(worst.len(), 7);
        assert_eq!(worst["balance"], 3);
        assert_eq!(worst["stamina"], 4);
        assert_eq!(worst.values().filter(|value| **value == 10).count(), 5);
        for outfield in [
            "crossing",
            "dribbling",
            "finishing",
            "technique",
            "firstTouch",
            "marking",
            "corners",
            "freeKicks",
            "longThrows",
            "penaltyTaking",
        ] {
            assert!(best.get(outfield).is_none(), "{outfield} leaked into best");
            assert!(
                worst.get(outfield).is_none(),
                "{outfield} leaked into worst"
            );
        }
    }

    #[test]
    fn full_export_groups_all_attribute_categories() {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let p = player(
            schemas,
            1,
            42,
            120,
            180,
            &[
                ("passing", 16),
                ("free_kicks", 18),
                ("handling", 7),
                ("consistency", 20),
                ("p_versatility", 15),
                ("pos_st", 20),
                ("p_professionalism", 20),
            ],
        );
        let json = export_json(vec![p], false, true, None);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let row = &value[0];
        assert!(row.get("bestAttributes").is_none());
        assert!(row.get("worstAttributes").is_none());
        let technical = row["technicalAttributes"].as_object().unwrap();
        assert_eq!(technical["passing"], 16);
        assert_eq!(technical["freeKicks"], 18);
        assert!(technical.contains_key("crossing"));
        let goalkeeping = row["goalkeepingAttributes"].as_object().unwrap();
        assert_eq!(goalkeeping["handling"], 7);
        assert_eq!(goalkeeping.len(), 11);
        let mental = row["mentalAttributes"].as_object().unwrap();
        assert!(mental.contains_key("determination"));
        let physical = row["physicalAttributes"].as_object().unwrap();
        assert!(physical.contains_key("pace"));
        let hidden = row["hiddenAttributes"].as_object().unwrap();
        assert_eq!(hidden["consistency"], 20);
        assert_eq!(hidden["injuryProneness"], 10);
        assert_eq!(hidden["importantMatches"], 10);
        assert_eq!(hidden["dirtiness"], 10);
        assert_eq!(hidden["versatility"], 15);
        assert_eq!(hidden.len(), 5);
        // Personality fields live in their own group rather than hidden.
        assert!(hidden.get("professionalism").is_none());
        let personality = row["personalityAttributes"].as_object().unwrap();
        assert_eq!(personality["professionalism"], 20);
        assert_eq!(personality["ambition"], 10);
    }

    #[test]
    fn full_export_csv_is_flat_with_attribute_columns() {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let p = player(
            schemas,
            1,
            42,
            120,
            180,
            &[
                ("passing", 16),
                ("free_kicks", 18),
                ("handling", 7),
                ("consistency", 20),
                ("p_versatility", 15),
                ("p_professionalism", 20),
                ("pos_st", 20),
            ],
        );
        let team = cache(vec![p]);
        let today = Some(GameDate {
            day: 200,
            year: 2026,
        });
        let opts = options(SortField::Name, true, false);
        let csv = export_team_csv(schemas, &team, opts, &origins(&team), today).unwrap();
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 2);
        let header: Vec<&str> = lines[0].split(',').collect();
        let row: Vec<&str> = lines[1].split(',').collect();
        assert_eq!(header.len(), row.len());
        assert!(!header.iter().any(|column| column.ends_with("Attributes")));
        let column = |name: &str| {
            let index = header
                .iter()
                .position(|column| *column == name)
                .unwrap_or_else(|| panic!("missing column {name}"));
            row[index]
        };
        assert_eq!(column("name"), "Player 1");
        assert_eq!(column("age"), "26");
        assert_eq!(column("position"), "ST");
        assert_eq!(column("passing"), "16");
        assert_eq!(column("freeKicks"), "18");
        assert_eq!(column("handling"), "7");
        assert_eq!(column("pace"), "10");
        assert_eq!(column("consistency"), "20");
        assert_eq!(column("injuryProneness"), "10");
        assert_eq!(column("versatility"), "15");
        assert_eq!(column("professionalism"), "20");
        assert_eq!(column("nationality"), "Testland");
        assert_eq!(column("cityOfBirth"), "Testville");
        assert_eq!(column("height"), "180");
        assert_eq!(column("ca"), "120");
        assert_eq!(column("pa"), "180");

        // Without CA/PA the columns are omitted entirely, and unread origins
        // leave their cells empty.
        let team = cache(vec![player(schemas, 2, 42, 120, 180, &[])]);
        let opts = options(SortField::Name, false, false);
        let plain = export_team_csv(schemas, &team, opts, &HashMap::new(), None).unwrap();
        let mut lines = plain.lines();
        let header: Vec<&str> = lines.next().unwrap().split(',').collect();
        let row: Vec<&str> = lines.next().unwrap().split(',').collect();
        assert!(
            !header
                .iter()
                .any(|column| *column == "ca" || *column == "pa")
        );
        assert_eq!(header.len(), row.len());
        for name in ["nationality", "cityOfBirth"] {
            let index = header.iter().position(|column| *column == name).unwrap();
            assert_eq!(row[index], "", "{name}");
        }
    }

    #[test]
    fn csv_fields_are_quoted_when_needed() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("a\"b"), "\"a\"\"b\"");
        assert_eq!(csv_field("a\nb"), "\"a\nb\"");
    }

    #[test]
    fn cleared_or_stale_origin_results_are_ignored() {
        let mut state = ExportState {
            next_request_id: 5,
            ..ExportState::default()
        };
        state.pending = Some(PendingExport {
            request_id: 4,
            options: options(SortField::Name, false, false),
            csv: false,
        });
        state.receive(3, Ok(HashMap::new()), None, None, None);
        assert_eq!(state.pending.as_ref().map(|p| p.request_id), Some(4));
        assert!(state.status.is_none());

        state.clear();
        assert!(state.pending.is_none());
        assert_eq!(state.next_request_id, 5);
        state.receive(4, Ok(HashMap::new()), None, None, None);
        assert!(state.status.is_none());
    }

    #[test]
    fn export_filters_by_team_and_sorts_by_selected_field() {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let cache = cache(vec![
            player(schemas, 1, 42, 100, 200, &[]),
            player(schemas, 2, 42, 200, 100, &[]),
            player(schemas, 3, 99, 250, 250, &[]),
        ]);
        let names = |sort| {
            export_rows(
                schemas,
                &cache,
                options(sort, false, false),
                &HashMap::new(),
                None,
            )
            .into_iter()
            .map(|row| row.name)
            .collect::<Vec<_>>()
        };
        assert_eq!(names(SortField::Name), ["Player 1", "Player 2"]);
        assert_eq!(names(SortField::Ca), ["Player 2", "Player 1"]);
        assert_eq!(names(SortField::Pa), ["Player 1", "Player 2"]);
    }
}
