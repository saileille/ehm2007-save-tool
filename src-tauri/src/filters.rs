#[derive(Default, serde::Serialize, serde::Deserialize, Clone)]
pub struct FilterSettings {
    pub birth_years: [i16; 2],
    pub national_team_check: Option<bool>,
    pub second_nationality_check: Option<bool>,
    pub declared_check: Option<bool>,
    pub exclude_nationalities: Vec<i32>,
    pub include_nationalities: Vec<i32>,
    pub include_clubs_contracted: Vec<i32>,
    pub exclude_clubs_contracted: Vec<i32>,
    pub include_clubs_playing: Vec<i32>,
    pub exclude_clubs_playing: Vec<i32>,
    pub include_comps_contracted: Vec<i32>,
    pub exclude_comps_contracted: Vec<i32>,
    pub include_comps_playing: Vec<i32>,
    pub exclude_comps_playing: Vec<i32>,
    pub include_nations_contracted: Vec<i32>,
    pub exclude_nations_contracted: Vec<i32>,
    pub include_nations_playing: Vec<i32>,
    pub exclude_nations_playing: Vec<i32>,
}

impl FilterSettings {
    /// Create a new struct.
    pub fn new() -> Self {
        Self {
            birth_years: [0, 9999],
            ..Default::default()
        }
    }
}