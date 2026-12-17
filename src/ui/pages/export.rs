//! Team export page: writes a selected team's cached players to JSON.
use crate::cache::EntityCache;
use crate::fields::{Category, Entity, Field, ReleaseLayout};
use crate::game_date::GameDate;
use eframe::egui;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExportField {
    Name,
    Age,
    Ca,
    Pa,
}

impl ExportField {
    fn label(self) -> &'static str {
        match self {
            ExportField::Name => "Name",
            ExportField::Age => "Age",
            ExportField::Ca => "CA",
            ExportField::Pa => "PA",
        }
    }
}

pub struct ExportState {
    club: Option<u32>,
    club_query: String,
    field: ExportField,
    include_ca_pa: bool,
    full_export: bool,
    csv_export: bool,
    status: Option<String>,
}

impl Default for ExportState {
    fn default() -> Self {
        Self {
            club: None,
            club_query: String::new(),
            field: ExportField::Name,
            include_ca_pa: false,
            full_export: false,
            csv_export: false,
            status: None,
        }
    }
}

impl ExportState {
    /// Never retain a prior save's team selection.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Ordered attribute map that keeps the ranking order used to build it.
#[derive(Clone)]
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
    position: String,
    #[serde(rename = "bestAttributes", skip_serializing_if = "Option::is_none")]
    best_attributes: Option<AttributeMap>,
    #[serde(rename = "worstAttributes", skip_serializing_if = "Option::is_none")]
    worst_attributes: Option<AttributeMap>,
    #[serde(
        rename = "technicalAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    technical_attributes: Option<AttributeMap>,
    #[serde(
        rename = "goalkeepingAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    goalkeeping_attributes: Option<AttributeMap>,
    #[serde(rename = "mentalAttributes", skip_serializing_if = "Option::is_none")]
    mental_attributes: Option<AttributeMap>,
    #[serde(rename = "physicalAttributes", skip_serializing_if = "Option::is_none")]
    physical_attributes: Option<AttributeMap>,
    #[serde(rename = "hiddenAttributes", skip_serializing_if = "Option::is_none")]
    hidden_attributes: Option<AttributeMap>,
    #[serde(
        rename = "personalityAttributes",
        skip_serializing_if = "Option::is_none"
    )]
    personality_attributes: Option<AttributeMap>,
    nationality: String,
    #[serde(rename = "cityOfBirth")]
    city_of_birth: String,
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

fn primary_position(
    schemas: &'static ReleaseLayout,
    player: &crate::cache::CachedPlayer,
) -> String {
    let mut best: Option<(u8, &'static str)> = None;
    for field in schemas
        .fields_for_category(Entity::Player, Category::Positions)
        .iter()
    {
        if let Some(value) = crate::best_xi::attribute(schemas, player, field.key) {
            if best.is_none_or(|(best_value, _)| value > best_value) {
                best = Some((value, field.label));
            }
        }
    }
    best.map(|(_, label)| label.to_owned())
        .unwrap_or_else(|| "Unknown".to_owned())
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
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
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

struct GroupedAttributes {
    technical: Vec<(String, u8)>,
    goalkeeping: Vec<(String, u8)>,
    mental: Vec<(String, u8)>,
    physical: Vec<(String, u8)>,
    hidden: Vec<(String, u8)>,
    personality: Vec<(String, u8)>,
}

fn full_attributes(
    schemas: &'static ReleaseLayout,
    player: &crate::cache::CachedPlayer,
) -> GroupedAttributes {
    let mut groups = GroupedAttributes {
        technical: Vec::new(),
        goalkeeping: Vec::new(),
        mental: Vec::new(),
        physical: Vec::new(),
        hidden: Vec::new(),
        personality: Vec::new(),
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
        target.push((attribute_key(field.key), value));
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
    ascending.sort_by(|a, b| a.0.cmp(&b.0));
    let worst = ascending.iter().take(7).map(attribute_entry).collect();
    (AttributeMap(best), AttributeMap(worst))
}

fn export_rows(
    schemas: &'static ReleaseLayout,
    cache: &EntityCache,
    club: u32,
    field: ExportField,
    include_ca_pa: bool,
    full_export: bool,
    today: Option<GameDate>,
) -> Vec<ExportedPlayer> {
    let mut seen = HashSet::new();
    let mut rows: Vec<ExportedPlayer> = cache
        .players
        .iter()
        .filter(|p| {
            p.addr > 0x10000
                && p.addr < 0x7FFFFFFFFFFF
                && crate::best_xi::in_scope(p, cache, Some(club))
                && seen.insert(p.addr)
        })
        .map(|p| {
            let (best_attributes, worst_attributes) = if full_export {
                (None, None)
            } else {
                let (best, worst) = best_and_worst_attributes(schemas, p);
                (Some(best), Some(worst))
            };
            let (
                technical_attributes,
                goalkeeping_attributes,
                mental_attributes,
                physical_attributes,
                hidden_attributes,
                personality_attributes,
            ) = if full_export {
                let groups = full_attributes(schemas, p);
                (
                    Some(AttributeMap(groups.technical)),
                    Some(AttributeMap(groups.goalkeeping)),
                    Some(AttributeMap(groups.mental)),
                    Some(AttributeMap(groups.physical)),
                    Some(AttributeMap(groups.hidden)),
                    Some(AttributeMap(groups.personality)),
                )
            } else {
                (None, None, None, None, None, None)
            };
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
                technical_attributes,
                goalkeeping_attributes,
                mental_attributes,
                physical_attributes,
                hidden_attributes,
                personality_attributes,
                nationality: p
                    .nationality
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "Unknown".to_owned()),
                city_of_birth: p
                    .birthplace
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "Unknown".to_owned()),
                height: height_cm(schemas, p),
                ca: include_ca_pa.then_some(p.ca),
                pa: include_ca_pa.then_some(p.pa),
                sort_ca: p.ca,
                sort_pa: p.pa,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        let primary = match field {
            ExportField::Name => a
                .name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.name.cmp(&b.name)),
            ExportField::Age => match (a.age, b.age) {
                (Some(left), Some(right)) => left.cmp(&right),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            },
            ExportField::Ca => b.sort_ca.cmp(&a.sort_ca),
            ExportField::Pa => b.sort_pa.cmp(&a.sort_pa),
        };
        let name_order = a
            .name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name));
        if field == ExportField::Name {
            primary
        } else {
            primary.then(name_order)
        }
    });
    rows
}

/// Build the JSON document for one selected team.
pub fn export_team_json(
    schemas: &'static ReleaseLayout,
    cache: &EntityCache,
    club: u32,
    field: ExportField,
    include_ca_pa: bool,
    full_export: bool,
    today: Option<GameDate>,
) -> Result<String, String> {
    let rows = export_rows(
        schemas,
        cache,
        club,
        field,
        include_ca_pa,
        full_export,
        today,
    );
    serde_json::to_string_pretty(&rows).map_err(|error| error.to_string())
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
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
    club: u32,
    field: ExportField,
    include_ca_pa: bool,
    today: Option<GameDate>,
) -> Result<String, String> {
    let rows = export_rows(schemas, cache, club, field, include_ca_pa, true, today);
    let attribute_columns = full_attribute_columns(schemas);
    let mut header: Vec<String> = vec!["name".into(), "age".into(), "position".into()];
    header.extend(attribute_columns.iter().cloned());
    header.extend(["nationality".into(), "cityOfBirth".into(), "height".into()]);
    if include_ca_pa {
        header.extend(["ca".into(), "pa".into()]);
    }
    let mut out = header
        .iter()
        .map(|value| csv_field(value))
        .collect::<Vec<_>>()
        .join(",");
    out.push('\n');
    for row in &rows {
        let mut attributes: HashMap<&str, u8> = HashMap::new();
        for group in [
            &row.technical_attributes,
            &row.goalkeeping_attributes,
            &row.mental_attributes,
            &row.physical_attributes,
            &row.hidden_attributes,
            &row.personality_attributes,
        ] {
            if let Some(map) = group {
                for (key, value) in &map.0 {
                    attributes.insert(key.as_str(), *value);
                }
            }
        }
        let mut fields: Vec<String> = vec![
            csv_field(&row.name),
            row.age.map_or_else(String::new, |age| age.to_string()),
            csv_field(&row.position),
        ];
        fields.extend(attribute_columns.iter().map(|key| {
            attributes
                .get(key.as_str())
                .map_or_else(String::new, u8::to_string)
        }));
        fields.push(csv_field(&row.nationality));
        fields.push(csv_field(&row.city_of_birth));
        fields.push(row.height.map_or_else(String::new, |h| h.to_string()));
        if include_ca_pa {
            fields.push(row.ca.map_or_else(String::new, |ca| ca.to_string()));
            fields.push(row.pa.map_or_else(String::new, |pa| pa.to_string()));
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

pub fn show(
    ui: &mut egui::Ui,
    state: &mut ExportState,
    schemas: &'static ReleaseLayout,
    today: Option<GameDate>,
    cache: Option<&Arc<EntityCache>>,
) {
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
        let can_export = state.club.is_some() && cache.is_some();
        let response = ui.add_enabled(can_export, egui::Button::new("Export"));
        if !can_export {
            response.on_disabled_hover_text("Select a team first");
        } else if response.clicked() {
            if let (Some(club), Some(cache)) = (state.club, cache) {
                let csv = state.full_export && state.csv_export;
                let exported = if csv {
                    export_team_csv(
                        schemas,
                        cache,
                        club,
                        state.field,
                        state.include_ca_pa,
                        today,
                    )
                } else {
                    export_team_json(
                        schemas,
                        cache,
                        club,
                        state.field,
                        state.include_ca_pa,
                        state.full_export,
                        today,
                    )
                };
                match exported {
                    Ok(contents) => {
                        let team = team_name.unwrap_or_else(|| "team".to_owned());
                        let (label, extension) = if csv {
                            ("CSV", "csv")
                        } else {
                            ("JSON", "json")
                        };
                        let path = rfd::FileDialog::new()
                            .add_filter(label, &[extension])
                            .set_file_name(format!("{}.{extension}", file_stem(&team)))
                            .save_file();
                        if let Some(path) = path {
                            state.status = Some(match std::fs::write(&path, contents) {
                                Ok(()) => format!("Exported to {}", path.display()),
                                Err(error) => format!("Export failed: {error}"),
                            });
                        }
                    }
                    Err(error) => state.status = Some(format!("Export failed: {error}")),
                }
            }
        }
    });

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Export by:");
        egui::ComboBox::from_id_salt("export_field")
            .selected_text(state.field.label())
            .width(110.0)
            .show_ui(ui, |ui| {
                for field in [
                    ExportField::Name,
                    ExportField::Age,
                    ExportField::Ca,
                    ExportField::Pa,
                ] {
                    ui.selectable_value(&mut state.field, field, field.label());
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
            nationality: Some("Testland".into()),
            birthplace: Some("Testville".into()),
            nation_id: None,
            club_id: Some(club),
            value: None,
        }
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
        let json = export_team_json(
            schemas,
            &cache(vec![p]),
            42,
            ExportField::Name,
            true,
            false,
            Some(GameDate {
                day: 200,
                year: 2026,
            }),
        )
        .unwrap();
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
        let without = export_team_json(
            schemas,
            &cache(vec![player(schemas, 1, 42, 120, 180, &[])]),
            42,
            ExportField::Name,
            false,
            false,
            None,
        )
        .unwrap();
        let without: serde_json::Value = serde_json::from_str(&without).unwrap();
        assert!(without[0].get("ca").is_none());
        assert!(without[0].get("pa").is_none());

        let mut no_city = player(schemas, 2, 42, 120, 180, &[]);
        no_city.birthplace = None;
        let missing = export_team_json(
            schemas,
            &cache(vec![no_city]),
            42,
            ExportField::Name,
            false,
            false,
            None,
        )
        .unwrap();
        let missing: serde_json::Value = serde_json::from_str(&missing).unwrap();
        assert_eq!(missing[0]["cityOfBirth"], "Unknown");

        let mut no_height = player(schemas, 3, 42, 120, 180, &[]);
        let height = schemas.field("p_height").unwrap().offset.unwrap().offset() as usize;
        no_height.raw[height..height + 2].copy_from_slice(&0u16.to_le_bytes());
        let missing_height = export_team_json(
            schemas,
            &cache(vec![no_height]),
            42,
            ExportField::Name,
            false,
            false,
            None,
        )
        .unwrap();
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
        let json = export_team_json(
            schemas,
            &cache(vec![p]),
            42,
            ExportField::Name,
            false,
            false,
            None,
        )
        .unwrap();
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
        let json = export_team_json(
            schemas,
            &cache(vec![p]),
            42,
            ExportField::Name,
            false,
            true,
            None,
        )
        .unwrap();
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
        let csv = export_team_csv(
            schemas,
            &cache(vec![p]),
            42,
            ExportField::Name,
            true,
            Some(GameDate {
                day: 200,
                year: 2026,
            }),
        )
        .unwrap();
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

        // Without CA/PA the columns are omitted entirely.
        let plain = export_team_csv(
            schemas,
            &cache(vec![player(schemas, 2, 42, 120, 180, &[])]),
            42,
            ExportField::Name,
            false,
            None,
        )
        .unwrap();
        let header = plain.lines().next().unwrap();
        assert!(
            !header
                .split(',')
                .any(|column| column == "ca" || column == "pa")
        );
        assert_eq!(plain.lines().nth(1).unwrap().split(',').nth(1), Some(""));
    }

    #[test]
    fn csv_fields_are_quoted_when_needed() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("a\"b"), "\"a\"\"b\"");
        assert_eq!(csv_field("a\nb"), "\"a\nb\"");
    }

    #[test]
    fn export_filters_by_team_and_sorts_by_selected_field() {
        let schemas = GameBuild::FM27_STEAM.schemas();
        let cache = cache(vec![
            player(schemas, 1, 42, 100, 200, &[]),
            player(schemas, 2, 42, 200, 100, &[]),
            player(schemas, 3, 99, 250, 250, &[]),
        ]);
        let names = |field| {
            export_rows(schemas, &cache, 42, field, false, false, None)
                .into_iter()
                .map(|row| row.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(ExportField::Name), ["Player 1", "Player 2"]);
        assert_eq!(names(ExportField::Ca), ["Player 2", "Player 1"]);
        assert_eq!(names(ExportField::Pa), ["Player 1", "Player 2"]);
    }
}
