use std::{collections::HashMap, io::Cursor, str::Utf8Error};

use binread::{BinRead, Error};
use regex::Regex;

use crate::{
    chars::bytes_to_string_debug, data::{Data, SIDate, city::City, club::Club, name::Name, nation::Nation, player::Player}, filters::FilterSettings, research::db, views
};

#[derive(BinRead, Clone, Default)]
#[br(little)]
pub struct Staff {
    pub id: i32,
    _estimated_wage: i32,
    _estimated_value: i32,
    nation_id: i32,
    second_nation_id: i32,
    player_data_id: i32,
    _preferences_id: i32,
    _non_player_data_id: i32,
    _nation_contracted_id: i32,
    pub club_contracted_id: i32,
    club_playing_id: i32,
    _player_rights_index: i32,
    _birth_town_id: i32,
    forename_id: i32,
    surname_id: i32,
    pub date_of_birth: SIDate,
    _date_joined_nation: SIDate,
    _contract_expires_nation: SIDate,
    _date_joined_club: SIDate,
    _contract_expires_club: SIDate,
    _first_pro_contract: SIDate,
    pub age: i16,
    _international_apps: u8,
    _international_goals: u8,
    _international_assists: u8,
    _job_for_nation: i8,
    pub adaptability: i8,
    _job_for_club: i8,
    pub ambition: i8,
    pub determination: i8,
    pub loyalty: i8,
    pub pressure: i8,
    pub professionalism: i8,
    pub sportsmanship: i8,
    pub temperament: i8,
    _playing_squad: i8,
    _classification: i8,
    _club_valuation: i8,
    declared_nation: i8,
    _stanley_cups_won: i8,
    _squad_selected_for: i8,
    _national_team_job_level: i8,
    _estimated_wage_weekly: i32,
}

impl Staff {
    pub fn parse(data: &mut Data, cursor: &mut Cursor<Vec<u8>>) -> Result<(), Error> {
        let staff = Self::read(cursor)?;
        data.order_staff.push(staff.id);
        data.staff.insert(staff.id, staff);

        return Ok(());
    }

    pub fn _to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(&self.id.to_le_bytes());
        bytes.extend_from_slice(&self._estimated_wage.to_le_bytes());
        bytes.extend_from_slice(&self._estimated_value.to_le_bytes());
        bytes.extend_from_slice(&self.nation_id.to_le_bytes());
        bytes.extend_from_slice(&self.second_nation_id.to_le_bytes());
        bytes.extend_from_slice(&self.player_data_id.to_le_bytes());
        bytes.extend_from_slice(&self._preferences_id.to_le_bytes());
        bytes.extend_from_slice(&self._non_player_data_id.to_le_bytes());
        bytes.extend_from_slice(&self._nation_contracted_id.to_le_bytes());
        bytes.extend_from_slice(&self.club_contracted_id.to_le_bytes());
        bytes.extend_from_slice(&self.club_playing_id.to_le_bytes());
        bytes.extend_from_slice(&self._player_rights_index.to_le_bytes());
        bytes.extend_from_slice(&self._birth_town_id.to_le_bytes());
        bytes.extend_from_slice(&self.forename_id.to_le_bytes());
        bytes.extend_from_slice(&self.surname_id.to_le_bytes());
        bytes.append(&mut self.date_of_birth._to_bytes());
        bytes.append(&mut self._date_joined_nation._to_bytes());
        bytes.append(&mut self._contract_expires_nation._to_bytes());
        bytes.append(&mut self._date_joined_club._to_bytes());
        bytes.append(&mut self._contract_expires_club._to_bytes());
        bytes.append(&mut self._first_pro_contract._to_bytes());
        bytes.extend_from_slice(&self.age.to_le_bytes());
        bytes.extend_from_slice(&self._international_apps.to_le_bytes());
        bytes.extend_from_slice(&self._international_goals.to_le_bytes());
        bytes.extend_from_slice(&self._international_assists.to_le_bytes());
        bytes.extend_from_slice(&self._job_for_nation.to_le_bytes());
        bytes.extend_from_slice(&self.adaptability.to_le_bytes());
        bytes.extend_from_slice(&self._job_for_club.to_le_bytes());
        bytes.extend_from_slice(&self.ambition.to_le_bytes());
        bytes.extend_from_slice(&self.determination.to_le_bytes());
        bytes.extend_from_slice(&self.loyalty.to_le_bytes());
        bytes.extend_from_slice(&self.pressure.to_le_bytes());
        bytes.extend_from_slice(&self.professionalism.to_le_bytes());
        bytes.extend_from_slice(&self.sportsmanship.to_le_bytes());
        bytes.extend_from_slice(&self.temperament.to_le_bytes());
        bytes.extend_from_slice(&self._playing_squad.to_le_bytes());
        bytes.extend_from_slice(&self._classification.to_le_bytes());
        bytes.extend_from_slice(&self._club_valuation.to_le_bytes());
        bytes.extend_from_slice(&self.declared_nation.to_le_bytes());
        bytes.extend_from_slice(&self._stanley_cups_won.to_le_bytes());
        bytes.extend_from_slice(&self._squad_selected_for.to_le_bytes());
        bytes.extend_from_slice(&self._national_team_job_level.to_le_bytes());
        bytes.extend_from_slice(&self._estimated_wage_weekly.to_le_bytes());

        return bytes;
    }

    pub fn forename(&self, data: &Data) -> String {
        let name = match data.forenames.get(&self.forename_id).unwrap().name() {
            Ok(s) => s,
            Err(e) => {
                let bytes = &data.forenames.get(&self.forename_id).unwrap().b_name;
                let s = bytes_to_string_debug(bytes);
                panic!(
                    "{e}\nbytes: {:?}\nstring: {}\nname: {} {}\nbirthyear: {}\nbirthplace: {}\nclub: {}",
                    bytes,
                    s,
                    s,
                    self.surname(data),
                    self.date_of_birth.year,
                    self.birthplace(data),
                    self.club_contracted_name(data).unwrap(),
                );
            }
        };
        return name;
    }

    pub fn surname(&self, data: &Data) -> String {
        let name = match data.surnames.get(&self.surname_id).unwrap().name() {
            Ok(s) => s,
            Err(e) => {
                let bytes = &data.surnames.get(&self.surname_id).unwrap().b_name;
                let s = bytes_to_string_debug(bytes);
                panic!(
                    "{e}\nbytes: {:?}\nstring: {}\nname: {} {}\nbirthyear: {}\nbirthplace: {}\nclub: {}",
                    bytes,
                    s,
                    self.forename(data),
                    s,
                    self.date_of_birth.year,
                    self.birthplace(data),
                    self.club_contracted_name(data).unwrap(),
                );
            }
        };
        return name;
    }

    pub fn _forename_object(&self, data: &Data) -> Name {
        return data.forenames.get(&self.forename_id).unwrap().clone();
    }

    pub fn _surname_object(&self, data: &Data) -> Name {
        return data.surnames.get(&self.surname_id).unwrap().clone();
    }

    fn _birth_town(&self, data: &Data) -> Option<City> {
        return data.cities.get(&self._birth_town_id).cloned();
    }

    pub fn birthplace(&self, data: &Data) -> String {
        let town = self._birth_town(data);
        if town.is_none() {
            return String::new();
        }
        let town = town.unwrap();

        let state_string = match town.state_abbreviation(data) {
            Some(s) => format!(", {s}"),
            None => String::new(),
        };

        let nation_string = match town.nation_three_letter_name(data) {
            Some(s) => format!(", {s}"),
            None => String::new(),
        };

        let town_name = match town._name() {
            Ok(s) => s,
            Err(e) => {
                let s = bytes_to_string_debug(&town._b_name);
                panic!(
                    "{e}\nbytes: {:?}\nstring: {}\nname: {} {}\nbirth year: {}\nnationality: {}\nclub: {}",
                    town._b_name,
                    s,
                    self.forename(data),
                    self.surname(data),
                    self.date_of_birth.year,
                    self.nation_name(data),
                    self.club_contracted_name(data).unwrap(),
                );
            }
        };

        return format!("{}{}{}", town_name, state_string, nation_string);
    }

    fn _nation(&self, data: &Data) -> Nation {
        return data.nations.get(&self.nation_id).cloned().unwrap();
    }

    pub fn nation_name(&self, data: &Data) -> String {
        return match data.nations.get(&self.nation_id) {
            Some(n) => n.name(),
            None => String::new(),
        };
    }

    fn _nation_short_name(&self, data: &Data) -> String {
        return match data.nations.get(&self.nation_id) {
            Some(n) => n._short_name(),
            None => String::new(),
        };
    }

    pub fn _nation_three_letter_name(&self, data: &Data) -> String {
        return match data.nations.get(&self.nation_id) {
            Some(n) => n._three_letter_name(),
            None => String::new(),
        };
    }

    fn _second_nation(&self, data: &Data) -> Option<Nation> {
        return data.nations.get(&self.second_nation_id).cloned();
    }

    pub fn second_nation_name(&self, data: &Data) -> String {
        return match data.nations.get(&self.second_nation_id) {
            Some(n) => n.name(),
            None => String::new(),
        };
    }

    fn _second_nation_short_name(&self, data: &Data) -> String {
        return match data.nations.get(&self.second_nation_id) {
            Some(n) => n._short_name(),
            None => String::new(),
        };
    }

    pub fn _second_nation_three_letter_name(&self, data: &Data) -> String {
        return match data.nations.get(&self.second_nation_id) {
            Some(n) => n._three_letter_name(),
            None => String::new(),
        };
    }

    pub fn club_contracted(&self, data: &Data) -> Option<Club> {
        return data.clubs.get(&self.club_contracted_id).cloned();
    }

    pub fn club_contracted_name(&self, data: &Data) -> Result<String, Utf8Error> {
        return match data.clubs.get(&self.club_contracted_id) {
            Some(c) => c.name(),
            None => Ok(String::new()),
        };
    }

    pub fn _club_contracted_short_name(&self, data: &Data) -> String {
        return match data.clubs.get(&self.club_contracted_id) {
            Some(c) => c._short_name(),
            None => String::new(),
        };
    }

    pub fn club_playing(&self, data: &Data) -> Option<Club> {
        return data.clubs.get(&self.club_playing_id).cloned();
    }

    pub fn club_playing_name(&self, data: &Data) -> Result<String, Utf8Error> {
        return match data.clubs.get(&self.club_playing_id) {
            Some(c) => c.name(),
            None => Ok(String::new()),
        };
    }

    pub fn _club_playing_short_name(&self, data: &Data) -> String {
        return match data.clubs.get(&self.club_playing_id) {
            Some(c) => c._short_name(),
            None => String::new(),
        };
    }

    pub fn player_data(&self, data: &Data) -> Option<Player> {
        return data.players.get(&self.player_data_id).cloned();
    }

    pub fn full_name(&self, data: &Data) -> String {
        format!("{} {}", self.forename(data), self.surname(data))
    }

    /// Get the nation the player has declared for, if one exists.
    fn declared_nation_id(&self) -> Option<i32> {
        if self.declared_nation == 0 {
            return None;
        }

        if self.declared_nation == 1 {
            return Some(self.nation_id);
        }

        return Some(self.second_nation_id);
    }

    pub fn check_player_filters(&self, data: &Data, filter_settings: &FilterSettings) -> bool {
        return self.has_nationality(&filter_settings.include_nationalities, &filter_settings.exclude_nationalities)
        && self.check_national_team(&filter_settings.include_nationalities, filter_settings.national_team_check)
        && self.has_second_nationality(filter_settings.second_nationality_check)
        && self.has_declared(filter_settings.declared_check)
        && self.has_given_age(filter_settings.birth_years)
        && self.check_club_contracted(&filter_settings.include_clubs_contracted, &filter_settings.exclude_clubs_contracted)
        && self.check_club_playing(&filter_settings.include_clubs_playing, &filter_settings.exclude_clubs_playing)
        && self.check_comp_contracted(data, &filter_settings.include_comps_contracted, &filter_settings.exclude_comps_contracted)
        && self.check_comp_playing(data, &filter_settings.include_comps_playing, &filter_settings.exclude_comps_playing)
        && self.check_nation_contracted(data, &filter_settings.include_nations_contracted, &filter_settings.exclude_nations_contracted)
        && self.check_nation_playing(data, &filter_settings.include_nations_playing, &filter_settings.exclude_nations_playing)
    }

    /// Check if the person's club contracted matches the filters.
    fn check_nation_contracted(&self, data: &Data, include: &[i32], exclude: &[i32]) -> bool {
        if include.is_empty() && exclude.is_empty() { return true; }
        let nation_id = match self.club_contracted(data) {
            Some(club) => club.nation_id,
            None => -1
        };

        if exclude.contains(&nation_id) {
            return false;
        }

        return include.is_empty() || include.contains(&nation_id);
    }

    /// Check if the person's club contracted matches the filters.
    fn check_nation_playing(&self, data: &Data, include: &[i32], exclude: &[i32]) -> bool {
        if include.is_empty() && exclude.is_empty() { return true; }
        let nation_id = match self.club_playing(data) {
            Some(club) => club.nation_id,
            None => -1
        };

        if exclude.contains(&nation_id) {
            return false;
        }

        return include.is_empty() || include.contains(&nation_id);
    }

    /// Check if the person's club contracted matches the filters.
    fn check_comp_contracted(&self, data: &Data, include: &[i32], exclude: &[i32]) -> bool {
        if include.is_empty() && exclude.is_empty() { return true; }
        let (division_id, reserve_division_id) = match self.club_contracted(data) {
            Some(club) => (club.division_id, club.reserve_division_id),
            None => (-1, -1)
        };

        if exclude.contains(&division_id)
        || exclude.contains(&reserve_division_id) {
            return false;
        }

        return include.is_empty()
        || include.contains(&division_id)
        || include.contains(&reserve_division_id);
    }

    /// Check if the person's club playing matches the filters.
    fn check_comp_playing(&self, data: &Data, include: &[i32], exclude: &[i32]) -> bool {
        if include.is_empty() && exclude.is_empty() { return true; }
        let (division_id, reserve_division_id) = match self.club_playing(data) {
            Some(club) => (club.division_id, club.reserve_division_id),
            None => (-1, -1)
        };

        if exclude.contains(&division_id)
        || exclude.contains(&reserve_division_id) {
            return false;
        }

        return include.is_empty()
        || include.contains(&division_id)
        || include.contains(&reserve_division_id);
    }

    /// Check if the person's club contracted matches the filters.
    fn check_club_contracted(&self, include: &[i32], exclude: &[i32]) -> bool {
        if exclude.contains(&self.club_contracted_id) {
            return false;
        }

        return include.is_empty()
        || include.contains(&self.club_contracted_id);
    }

    /// Check if the person's club playing matches the filters.
    fn check_club_playing(&self, include: &[i32], exclude: &[i32]) -> bool {
        if exclude.contains(&self.club_playing_id) {
            return false;
        }

        return include.is_empty()
        || include.contains(&self.club_playing_id);
    }

    /// Check if the player falls within specified age group.
    fn has_given_age(&self, birth_years: [i16; 2]) -> bool {
        return self.date_of_birth.year >= birth_years[0]
        && self.date_of_birth.year <= birth_years[1];
    }

    /// Check if the player can play for one of the national teams of the given nations.
    fn check_national_team(&self, include_nationalities: &[i32], national_team_check: Option<bool>) -> bool {
        // None means either works.
        if national_team_check.is_none() { return true; }

        let national_team_check = national_team_check.unwrap();
        let declared = self.declared_nation_id();
        return (declared.is_none() || include_nationalities.contains(&declared.unwrap())) == national_team_check;
    }

    /// Check if the person has the given nationality.
    fn has_nationality(&self, include_nationalities: &[i32], exclude_nationalities: &[i32]) -> bool {
        if exclude_nationalities.contains(&self.nation_id)
        || exclude_nationalities.contains(&self.second_nation_id) {
            return false;
        }

        if include_nationalities.is_empty()
        || include_nationalities.contains(&self.nation_id) {
            return true;
        }

        if self.second_nation_id != -1 && include_nationalities.contains(&self.second_nation_id)  {
            return true;
        }

        return false;
    }

    /// See if the person's second nationality matches filters.
    fn has_second_nationality(&self, second_nationality_check: Option<bool>) -> bool {
        if second_nationality_check.is_none() { return true; }
        let second_nationality_check = second_nationality_check.unwrap();

        return (self.second_nation_id == -1) != second_nationality_check;
    }

    /// See if the person's national team declaration matches filters.
    fn has_declared(&self, declared_check: Option<bool>) -> bool {
        if declared_check.is_none() { return true; }
        let declared_check = declared_check.unwrap();

        return (self.declared_nation == 0) != declared_check;
    }

    /// Check if the person's name has no special characters.
    pub fn _has_no_special_characters(&self, data: &Data) -> bool {
        let re = Regex::new(r"^[\w ]+$").unwrap();
        re.is_match(format!("{} {}", self.forename(data), self.surname(data)).as_str())
    }

    /// Create an array of player data.
    pub fn create_player_view(&self, p: Player, data: &Data, headers: &[String], counter: usize) -> views::player::Player {
        let mut player = views::player::Player {
            visible: true,
            forename: self.forename(data),
            surname: self.surname(data),
            date_of_birth: self.date_of_birth.to_year_month_day(),
            positions: p.position_vec(),

            ..Default::default()
        };

        for header in headers {
            let header = header.as_str();
            player.add_column(data, counter, header, self, &p);
        }

        return player;
    }

    /// Get the dates when the person has the current age.
    pub fn dates_with_this_age(&self) -> (SIDate, SIDate) {
        let min = SIDate::new(self.date_of_birth.year + self.age, self.date_of_birth.day);
        let max = SIDate::new(min.year + 1, min.day - 1);

        return (min, max);
    }

    /// Get the person's 'score' as a goalkeeper.
    pub fn gk_attribute_score(&self, p: &Player) -> usize {
        let x30 = p.agility as usize + p.bravery as usize + self.determination as usize + p.convert_attribute("Glove") as usize
        + p.convert_attribute("Recovery") as usize + p.convert_attribute("Reflexes") as usize;

        let x20 = p.convert_attribute("Blocker") as usize + p.convert_attribute("One On Ones") as usize
        + p.convert_attribute("Positioning") as usize + p.convert_attribute("Rebound Control") as usize
        + p.stamina as usize;

        let x10 = p.convert_attribute("Balance") as usize + p.convert_attribute("Passing") as usize
        + p.convert_attribute("Pokecheck") as usize + self.pressure as usize + self.professionalism as usize + self.sportsmanship as usize
        + p.convert_attribute("Stickhandling") as usize + self.temperament as usize;

        let x1 = p.acceleration as usize + p.agitation as usize + p.convert_attribute("Anticipation") as usize
        + p.convert_attribute("Decisions") as usize + p.flair as usize + p.leadership as usize + p.natural_fitness as usize + p.pace as usize
        + p.strength as usize + p.teamwork as usize;

        return x30 * 30 + x20 * 20 + x10 * 10 + x1;
    }

    /// Get the person's 'score' as a defender.
    pub fn d_attribute_score(&self, p: &Player) -> usize {
        let x30 = p.acceleration as usize + p.convert_attribute("Anticipation") as usize + p.bravery as usize
        + p.convert_attribute("Checking") as usize + self.determination as usize + p.convert_attribute("Hitting") as usize
        + p.convert_attribute("Passing") as usize + p.convert_attribute("Pokecheck") as usize
        + p.convert_attribute("Positioning") as usize + self.pressure as usize + p.convert_attribute("Slapshot") as usize
        + p.pace as usize + p.teamwork as usize;

        let x20 = p.convert_attribute("Balance") as usize + p.convert_attribute("Creativity") as usize
        + p.convert_attribute("Decisions") as usize + p.flair as usize + p.convert_attribute("Off The Puck") as usize
        + p.stamina as usize + p.convert_attribute("Stickhandling") as usize + p.strength as usize;

        let x10 = p.agility as usize + p.agitation as usize + self.professionalism as usize + self.sportsmanship as usize
        + self.temperament as usize + p.convert_attribute("Wristshot") as usize;

        let x1 = p.convert_attribute("Deflections") as usize + p.convert_attribute("Deking") as usize
        + p.leadership as usize + p.natural_fitness as usize;

        return x30 * 30 + x20 * 20 + x10 * 10 + x1;
    }

    /// Get the person's 'score' as a centre forward.
    pub fn c_attribute_score(&self, p: &Player) -> usize {
        let x30 = p.acceleration as usize + p.convert_attribute("Anticipation") as usize
        + p.convert_attribute("Creativity") as usize + self.determination as usize + p.convert_attribute("Faceoffs") as usize
        + p.convert_attribute("Passing") as usize + self.pressure as usize + p.pace as usize
        + p.convert_attribute("Stickhandling") as usize + p.strength as usize + p.convert_attribute("Wristshot") as usize;

        let x20 = p.agility as usize + p.convert_attribute("Balance") as usize + p.bravery as usize
        + p.convert_attribute("Checking") as usize + p.convert_attribute("Decisions") as usize
        + p.convert_attribute("Deflections") as usize + p.convert_attribute("Deking") as usize
        + p.flair as usize + p.convert_attribute("Hitting") as usize + p.convert_attribute("Off The Puck") as usize
        + p.convert_attribute("Pokecheck") as usize + p.convert_attribute("Positioning") as usize + p.stamina as usize
        + p.teamwork as usize;

        let x10 = p.agitation as usize + self.professionalism as usize + p.convert_attribute("Slapshot") as usize
        + self.sportsmanship as usize + self.temperament as usize;

        let x1 = p.leadership as usize + p.natural_fitness as usize;

        return x30 * 30 + x20 * 20 + x10 * 10 + x1;
    }

    /// Get the person's 'score' as a winger.
    pub fn w_attribute_score(&self, p: &Player) -> usize {
        let x30 = p.acceleration as usize + p.agility as usize + p.convert_attribute("Anticipation") as usize
        + self.determination as usize + p.convert_attribute("Passing") as usize + self.pressure as usize + p.pace as usize
        + p.convert_attribute("Stickhandling") as usize + p.convert_attribute("Wristshot") as usize;

        let x20 = p.convert_attribute("Balance") as usize + p.bravery as usize + p.convert_attribute("Creativity") as usize
        + p.convert_attribute("Decisions") as usize + p.convert_attribute("Deking") as usize + p.flair as usize
        + p.convert_attribute("Off The Puck") as usize + p.convert_attribute("Positioning") as usize + p.stamina as usize
        + p.strength as usize + p.teamwork as usize;

        let x10 = p.agitation as usize + p.convert_attribute("Checking") as usize + p.convert_attribute("Deflections") as usize
        + p.convert_attribute("Hitting") as usize + p.convert_attribute("Pokecheck") as usize + self.professionalism as usize
        + p.convert_attribute("Slapshot") as usize + self.sportsmanship as usize + self.temperament as usize;

        let x1 = p.leadership as usize + p.natural_fitness as usize;

        return x30 * 30 + x20 * 20 + x10 * 10 + x1;
    }

    /// Get the person's ability as a goalkeeper.
    pub fn gk_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if !p.is_goalie() {
            return -1.0;
        }

        let score = self.gk_attribute_score(&p);
        return p.rating(data, score, data.worst_gk, data.best_gk);
    }

    /// Get the person's ability as a defender.
    fn d_rating(&self, data: &Data, p: &Player) -> f64 {
        let score = self.d_attribute_score(&p);
        return p.rating(data, score, data.worst_d, data.best_d);
    }

    /// Get the person's ability as a winger.
    fn w_rating(&self, data: &Data, p: &Player) -> f64 {
        let score = self.w_attribute_score(&p);
        return p.rating(data, score, data.worst_w, data.best_w);
    }

    /// Get the person's ability as a centre forward.
    pub fn c_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        let score = self.c_attribute_score(&p);
        return p.rating(data, score,data.worst_c, data.best_c) * p.position_rating(p.center);
    }

    /// Get the person's ability as a left defender.
    pub fn ld_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return self.d_rating(data, &p) * p.position_rating(p.left_defence);
    }

    /// Get the person's ability as a right defender.
    pub fn rd_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return self.d_rating(data, &p) * p.position_rating(p.right_defence);
    }

    /// Get the person's ability as a left winger.
    pub fn lw_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return self.w_rating(data, &p) * p.position_rating(p.left_wing);
    }

    /// Get the person's ability as a right winger.
    pub fn rw_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return self.w_rating(data, &p) * p.position_rating(p.right_wing);
    }

    // Get the person's CA as a goalkeeper.
    pub fn gk_ca_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if !p.is_goalie() {
            return -1.0;
        }

        return p.current_ability as f64;
    }

    /// Get the person's CA as a left defender.
    pub fn ld_ca_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return (p.current_ability as f64) * p.position_rating(p.left_defence);
    }

    /// Get the person's CA as a right defender.
    pub fn rd_ca_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return (p.current_ability as f64) * p.position_rating(p.right_defence);
    }

    /// Get the person's CA as a left winger.
    pub fn lw_ca_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return (p.current_ability as f64) * p.position_rating(p.left_wing);
    }

    /// Get the person's CA as a centre forward.
    pub fn c_ca_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return (p.current_ability as f64) * p.position_rating(p.center);
    }

    /// Get the person's CA as a right winger.
    pub fn rw_ca_rating(&self, data: &Data) -> f64 {
        let p = self.player_data(data).unwrap();
        if p.is_goalie() {
            return -1.0;
        }

        return (p.current_ability as f64) * p.position_rating(p.right_wing);
    }

    pub fn _merge_players(
        &self,
        db: &Data,
        save: &Data,
        key: &[String; 6],
        save_staff: &mut HashMap<[String; 6], Staff>,
    ) -> Option<db::_Player> {
        let db_player = self.player_data(&db).unwrap();

        let save_person = save_staff.remove(key);
        if save_person.is_none() {
            return None;
        }
        let save_person = save_person.unwrap();
        let save_player = save_person.player_data(save).unwrap();

        return Some(db::_Player {
            forename: self.forename(db),
            surname: self.surname(db),
            age: save_person.age,
            birthplace: save_person.birthplace(save),
            nation: save_person._nation_three_letter_name(save),
            second_nation: save_person._second_nation_three_letter_name(save),
            club: save_person._club_playing_short_name(save),
            current_ability: save_player.current_ability,
            anticipation_save: save_player.anticipation_raw,
            anticipation_db: db_player.anticipation_raw,
            balance_save: save_player.balance_raw,
            balance_db: db_player.balance_raw,
            decisions_save: save_player.decisions_raw,
            decisions_db: db_player.decisions_raw,
            movement_save: save_player.movement_raw,
            movement_db: db_player.movement_raw,
            one_on_ones_save: save_player.one_on_ones_raw,
            one_on_ones_db: db_player.one_on_ones_raw,
            passing_save: save_player.passing_raw,
            passing_db: db_player.passing_raw,
            positioning_save: save_player.positioning_raw,
            positioning_db: db_player.positioning_raw,
            reflexes_save: save_player.reflexes_raw,
            reflexes_db: db_player.reflexes_raw,
            vision_save: save_player.vision_raw,
            vision_db: db_player.vision_raw,
            blocker_save: save_player.blocker_raw,
            blocker_db: db_player.blocker_raw,
            checking_save: save_player.checking_raw,
            checking_db: db_player.checking_raw,
            deflections_save: save_player.deflections_raw,
            deflections_db: db_player.deflections_raw,
            deking_save: save_player.deking_raw,
            deking_db: db_player.deking_raw,
            faceoffs_save: save_player.faceoffs_raw,
            faceoffs_db: db_player.faceoffs_raw,
            fighting_save: save_player.fighting_raw,
            fighting_db: db_player.fighting_raw,
            glove_save: save_player.glove_raw,
            glove_db: db_player.glove_raw,
            hitting_save: save_player.hitting_raw,
            hitting_db: db_player.hitting_raw,
            pokecheck_save: save_player.pokecheck_raw,
            pokecheck_db: db_player.pokecheck_raw,
            rebounds_save: save_player.rebounds_raw,
            rebounds_db: db_player.rebounds_raw,
            recovery_save: save_player.recovery_raw,
            recovery_db: db_player.recovery_raw,
            slapshot_save: save_player.slapshot_raw,
            slapshot_db: db_player.slapshot_raw,
            stickhandling_save: save_player.stickhandling_raw,
            stickhandling_db: db_player.stickhandling_raw,
            wristshot_save: save_player.wristshot_raw,
            wristshot_db: db_player.wristshot_raw,
            gk: db_player.goaltender,
            ld: db_player.left_defence,
            rd: db_player.right_defence,
            lw: db_player.left_wing,
            c: db_player.center,
            rw: db_player.right_wing,
        });
    }
}
