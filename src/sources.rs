//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::delimited::Source;
use crate::http::Url;
use crate::value::{Column, Type};

/// A file on the main branch of a repository of the Robert Koch Institute.
fn file(repository: &str, file: &str) -> Url {
    Url::new(format!(
        "https://raw.githubusercontent.com/robert-koch-institut/{repository}/main/{file}"
    ))
}

/// Viral load in the wastewater of treatment plants
pub struct Wastewater;

impl Source for Wastewater {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("site", "standort", Type::Varchar),
        ("state", "bundesland", Type::Varchar),
        ("date", "datum", Type::Date),
        ("virus", "typ", Type::Varchar),
        ("viral_load", "viruslast", Type::Double),
        ("viral_load_normalized", "viruslast_normalisiert", Type::Double),
        ("smoothed", "vorhersage", Type::Double),
        ("smoothed_upper", "obere_schranke", Type::Double),
        ("smoothed_lower", "untere_schranke", Type::Double),
        ("population", "einwohner", Type::BigInt),
        ("laboratory_changed", "laborwechsel", Type::Varchar),
        ("below_limit", "unter_bg", Type::Varchar),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file("Abwassersurveillance_AMELAG", "amelag_einzelstandorte.tsv"))
    }
}

/// Viral load in wastewater, weekly for all of Germany
pub struct WastewaterGermany;

impl Source for WastewaterGermany {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("date", "datum", Type::Date),
        ("virus", "typ", Type::Varchar),
        ("sites", "n", Type::BigInt),
        ("population_share", "anteil_bev", Type::Double),
        ("viral_load", "viruslast", Type::Double),
        ("viral_load_normalized", "viruslast_normalisiert", Type::Double),
        ("smoothed", "vorhersage", Type::Double),
        ("smoothed_upper", "obere_schranke", Type::Double),
        ("smoothed_lower", "untere_schranke", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file("Abwassersurveillance_AMELAG", "amelag_aggregierte_kurve.tsv"))
    }
}

/// Laboratory-confirmed influenza cases by week, state and age
pub struct Influenza;

impl Source for Influenza {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("week", "Meldewoche", Type::Varchar),
        ("region", "Region", Type::Varchar),
        ("region_id", "Region_Id", Type::Varchar),
        ("age_group", "Altersgruppe", Type::Varchar),
        ("cases", "Fallzahl", Type::BigInt),
        ("incidence", "Inzidenz", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file("Influenzafaelle_in_Deutschland", "IfSG_Influenzafaelle.tsv"))
    }
}

/// COVID-19 cases by week, state and age
pub struct Covid19;

impl Source for Covid19 {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("week", "Meldewoche", Type::Varchar),
        ("region", "Region", Type::Varchar),
        ("region_id", "Region_Id", Type::Varchar),
        ("age_group", "Altersgruppe", Type::Varchar),
        ("cases", "Fallzahl", Type::BigInt),
        ("incidence", "Inzidenz", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file("COVID-19-Faelle_in_Deutschland", "IfSG_COVID-19-Faelle.tsv"))
    }
}

/// RSV cases by week, state and age
pub struct Rsv;

impl Source for Rsv {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("week", "Meldewoche", Type::Varchar),
        ("region", "Region", Type::Varchar),
        ("region_id", "Region_Id", Type::Varchar),
        ("age_group", "Altersgruppe", Type::Varchar),
        ("cases", "Fallzahl", Type::BigInt),
        ("incidence", "Inzidenz", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file(
            "Respiratorische_Synzytialvirusfaelle_in_Deutschland",
            "IfSG_RSVfaelle.tsv",
        ))
    }
}

/// Doctor visits for acute respiratory illness by week, state and age
pub struct RespiratoryConsultations;

impl Source for RespiratoryConsultations {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("season", "Saison", Type::Varchar),
        ("week", "Kalenderwoche", Type::Varchar),
        ("region", "Bundesland", Type::Varchar),
        ("region_id", "Bundesland_ID", Type::Varchar),
        ("age_group", "Altersgruppe", Type::Varchar),
        ("incidence", "ARE_Konsultationsinzidenz", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file("ARE-Konsultationsinzidenz", "ARE-Konsultationsinzidenz.tsv"))
    }
}

/// Hospital admissions for severe acute respiratory illness by week and age
pub struct SevereRespiratoryAdmissions;

impl Source for SevereRespiratoryAdmissions {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("season", "Saison", Type::Varchar),
        ("week", "Kalenderwoche", Type::Varchar),
        ("age_group", "Altersgruppe", Type::Varchar),
        ("diagnosis", "SARI", Type::Varchar),
        ("incidence", "Hospitalisierungsinzidenz", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file(
            "SARI-Hospitalisierungsinzidenz",
            "SARI-Hospitalisierungsinzidenz.tsv",
        ))
    }
}

/// Respiratory illness that people report themselves in GrippeWeb
pub struct Grippeweb;

impl Source for Grippeweb {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("season", "Saison", Type::Varchar),
        ("week", "Kalenderwoche", Type::Varchar),
        ("region", "Region", Type::Varchar),
        ("age_group", "Altersgruppe", Type::Varchar),
        ("illness", "Erkrankung", Type::Varchar),
        ("reports", "Meldungen", Type::BigInt),
        ("incidence", "Inzidenz", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file(
            "GrippeWeb_Daten_des_Wochenberichts",
            "GrippeWeb_Daten_des_Wochenberichts.tsv",
        ))
    }
}

/// Share of syndromes among the patients of emergency departments by day
pub struct EmergencyDepartments;

impl Source for EmergencyDepartments {
    const DELIMITER: u8 = b'\t';
    const COLUMNS: &'static [Column] = &[
        ("date", "date", Type::Date),
        ("department_type", "ed_type", Type::Varchar),
        ("age_group", "age_group", Type::Varchar),
        ("syndrome", "syndrome", Type::Varchar),
        ("share", "relative_cases", Type::Double),
        ("share_7_days", "relative_cases_7day_ma", Type::Double),
        ("expected", "expected_value", Type::Double),
        ("expected_lower", "expected_lowerbound", Type::Double),
        ("expected_upper", "expected_upperbound", Type::Double),
        ("departments", "ed_count", Type::BigInt),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(file(
            "Daten_der_Notaufnahmesurveillance",
            "Notaufnahmesurveillance_Zeitreihen_Syndrome.tsv",
        ))
    }
}

/// Intensive care beds by day
pub struct IntensiveCare;

impl Source for IntensiveCare {
    const DELIMITER: u8 = b',';
    const COLUMNS: &'static [Column] = &[
        ("date", "datum", Type::Date),
        ("region_id", "bundesland_id", Type::Varchar),
        ("region", "bundesland_name", Type::Varchar),
        ("care_group", "behandlungsgruppe", Type::Varchar),
        ("care_subgroup", "behandlungsgruppe_level_2", Type::Varchar),
        ("units", "anzahl_meldebereiche", Type::BigInt),
        ("beds_occupied", "intensivbetten_belegt", Type::BigInt),
        ("beds_free", "intensivbetten_frei", Type::BigInt),
        ("beds_reserve", "intensivbetten_7_tage_notfallreserve", Type::BigInt),
        (
            "ventilation_free",
            "kapazitaeten_frei_invasive_beatmung_gesamt",
            Type::BigInt,
        ),
        (
            "operating_normally",
            "betriebssituation_regulaerer_betrieb",
            Type::BigInt,
        ),
        (
            "operating_partly_restricted",
            "betriebssituation_teilweise_eingeschraenkt",
            Type::BigInt,
        ),
        ("operating_restricted", "betriebssituation_eingeschraenkt", Type::BigInt),
        ("operating_unknown", "betriebssituation_keine_angabe", Type::BigInt),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        let file_name = match call.optional_string_argument(0)?.as_deref() {
            None | Some("state") => "Intensivregister_Bundeslaender_Kapazitaeten.csv",
            Some("germany") => "Intensivregister_Deutschland_Kapazitaeten.csv",
            Some(level) => return Err(Error::new(format!("level must be state or germany, not '{level}'"))),
        };
        Ok(file(
            "Intensivkapazitaeten_und_Intensivbettenbelegung_in_Deutschland",
            file_name,
        ))
    }
}
