//! Team export page: writes a selected team's cached players to JSON.
use crate::cache::EntityCache;
use crate::fields::{Category, Entity, ReleaseLayout};
use crate::game_date::GameDate;
use eframe::egui;
use serde::Serialize;
use std::collections::HashSet;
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
    status: Option<String>,
}

impl Default for ExportState {
    fn default() -> Self {
        Self {
            club: None,
            club_query: String::new(),
            field: ExportField::Name,
            include_ca_pa: false,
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

#[derive(Serialize)]
struct ExportedPlayer {
    name: String,
    age: Option<u8>,
    position: String,
    #[serde(rename = "bestAttributes")]
    best_attributes: Vec<String>,
    #[serde(rename = "worstAttributes")]
    worst_attributes: Vec<String>,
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
) -> Vec<(u8, &'static str)> {
    let goalkeeper = is_goalkeeper(schemas, player);
    let mut ranked: Vec<(u8, &'static str)> = schemas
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
            crate::best_xi::attribute(schemas, player, field.key).map(|value| (value, field.label))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    ranked
}

fn format_attribute((value, label): &(u8, &'static str)) -> String {
    format!("{label}: {value}/20")
}

fn height_cm(schemas: &'static ReleaseLayout, player: &crate::cache::CachedPlayer) -> Option<u16> {
    let value = crate::fields::read_field_int(&(), &player.raw, schemas.field("p_height")?)?;
    (1..=250).contains(&value).then_some(value as u16)
}

fn best_and_worst_attributes(
    schemas: &'static ReleaseLayout,
    player: &crate::cache::CachedPlayer,
) -> (Vec<String>, Vec<String>) {
    let ranked = ranked_attributes(schemas, player);
    let best = ranked.iter().take(10).map(format_attribute).collect();
    let mut ascending = ranked;
    ascending.sort_by(|a, b| a.0.cmp(&b.0));
    let worst = ascending.iter().take(7).map(format_attribute).collect();
    (best, worst)
}

fn export_rows(
    schemas: &'static ReleaseLayout,
    cache: &EntityCache,
    club: u32,
    field: ExportField,
    include_ca_pa: bool,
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
            let (best_attributes, worst_attributes) = best_and_worst_attributes(schemas, p);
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
    today: Option<GameDate>,
) -> Result<String, String> {
    let rows = export_rows(schemas, cache, club, field, include_ca_pa, today);
    serde_json::to_string_pretty(&rows).map_err(|error| error.to_string())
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
    ui.horizontal_wrapped(|ui| {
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
        let can_export = state.club.is_some() && cache.is_some();
        let response = ui.add_enabled(can_export, egui::Button::new("Export"));
        if !can_export {
            response.on_disabled_hover_text("Select a team first");
        } else if response.clicked() {
            if let (Some(club), Some(cache)) = (state.club, cache) {
                match export_team_json(
                    schemas,
                    cache,
                    club,
                    state.field,
                    state.include_ca_pa,
                    today,
                ) {
                    Ok(json) => {
                        let team = team_name.unwrap_or_else(|| "team".to_owned());
                        let path = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .set_file_name(format!("{}.json", file_stem(&team)))
                            .save_file();
                        if let Some(path) = path {
                            state.status = Some(match std::fs::write(&path, json) {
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
        let best = row["bestAttributes"].as_array().unwrap();
        assert_eq!(best.len(), 10);
        assert_eq!(
            &best[..7],
            [
                "Pace: 20/20",
                "Acceleration: 19/20",
                "Finishing: 18/20",
                "Dribbling: 17/20",
                "Passing: 16/20",
                "Technique: 15/20",
                "Stamina: 14/20",
            ]
        );
        assert!(
            best[7..]
                .iter()
                .all(|value| value.as_str().unwrap().ends_with(": 10/20"))
        );
        let worst = row["worstAttributes"].as_array().unwrap();
        assert_eq!(worst.len(), 7);
        assert_eq!(worst[0], "Tackling: 2/20");
        assert_eq!(worst[1], "Marking: 4/20");
        assert!(
            worst[2..]
                .iter()
                .all(|value| value.as_str().unwrap().ends_with(": 10/20"))
        );
        for hidden in [
            "Professionalism",
            "Ambition",
            "Consistency",
            "Left Foot",
            "Right Foot",
            "Handling",
            "Aerial Reach",
            "Command of Area",
            "Communication",
            "Kicking",
            "Throwing",
            "One on Ones",
            "Reflexes",
            "Eccentricity",
            "Rushing Out",
            "Punching",
        ] {
            assert!(
                !best
                    .iter()
                    .any(|value| value.as_str().unwrap().starts_with(hidden))
            );
            assert!(
                !worst
                    .iter()
                    .any(|value| value.as_str().unwrap().starts_with(hidden))
            );
        }
        let without = export_team_json(
            schemas,
            &cache(vec![player(schemas, 1, 42, 120, 180, &[])]),
            42,
            ExportField::Name,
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
        let json =
            export_team_json(schemas, &cache(vec![p]), 42, ExportField::Name, false, None).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let row = &value[0];
        assert_eq!(row["position"], "GK");
        let best = row["bestAttributes"].as_array().unwrap();
        assert_eq!(best.len(), 10);
        assert_eq!(
            &best[..4],
            [
                "Handling: 19/20",
                "Reflexes: 18/20",
                "Pace: 17/20",
                "Passing: 16/20",
            ]
        );
        assert!(
            best[4..]
                .iter()
                .all(|value| value.as_str().unwrap().ends_with(": 10/20"))
        );
        let worst = row["worstAttributes"].as_array().unwrap();
        assert_eq!(worst.len(), 7);
        assert_eq!(&worst[..2], ["Balance: 3/20", "Stamina: 4/20"]);
        assert!(
            worst[2..]
                .iter()
                .all(|value| value.as_str().unwrap().ends_with(": 10/20"))
        );
        for outfield in [
            "Crossing",
            "Dribbling",
            "Finishing",
            "Technique",
            "First Touch",
            "Marking",
            "Corners",
            "Free Kicks",
            "Long Throws",
            "Penalty Taking",
        ] {
            assert!(
                !best
                    .iter()
                    .any(|value| value.as_str().unwrap().starts_with(outfield))
            );
            assert!(
                !worst
                    .iter()
                    .any(|value| value.as_str().unwrap().starts_with(outfield))
            );
        }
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
            export_rows(schemas, &cache, 42, field, false, None)
                .into_iter()
                .map(|row| row.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(ExportField::Name), ["Player 1", "Player 2"]);
        assert_eq!(names(ExportField::Ca), ["Player 2", "Player 1"]);
        assert_eq!(names(ExportField::Pa), ["Player 1", "Player 2"]);
    }
}
