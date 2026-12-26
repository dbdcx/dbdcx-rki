//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers: the first two
//! records of real answers, with short geometries and texts.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Date32Type, Float64Type, Int64Type};
use dbdcx::arrow_array::{Array, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn text(text: &str) -> Argument {
    Argument::Text(text.into())
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL. Dates are days since 1970, and times microseconds.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| {
            if column.is_null(row) {
                return "NULL".to_owned();
            }
            match column.data_type() {
                DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
                DataType::Float64 => column.as_primitive::<Float64Type>().value(row).to_string(),
                DataType::Date32 => column.as_primitive::<Date32Type>().value(row).to_string(),
                _ => column.as_string::<i32>().value(row).to_owned(),
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_rki_wastewater() {
    reads(
        "rki_wastewater",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/Abwassersurveillance_AMELAG/main/amelag_einzelstandorte.tsv",
        "rki_wastewater.tsv",
        &[
            ("site", &["Aachen", "Aachen"]),
            ("state", &["NW", "NW"]),
            ("date", &["19942", "19943"]),
            ("virus", &["Influenza A", "Influenza A"]),
            ("viral_load", &["250", "NULL"]),
            ("viral_load_normalized", &["204.6269004855912", "NULL"]),
            ("smoothed", &["249.9999999999997", "250.14158126652686"]),
            ("smoothed_upper", &["328.69580491295903", "314.4764568154539"]),
            ("smoothed_lower", &["190.145414288297", "198.96818767338524"]),
            ("population", &["206424", "206424"]),
            ("laboratory_changed", &["nein", "nein"]),
            ("below_limit", &["ja", "NULL"]),
        ],
    );
}

#[test]
fn reads_rki_wastewater_germany() {
    reads(
        "rki_wastewater_germany",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/Abwassersurveillance_AMELAG/main/amelag_aggregierte_kurve.tsv",
        "rki_wastewater_germany.tsv",
        &[
            ("date", &["19690", "19697"]),
            ("virus", &["Influenza A", "Influenza A"]),
            ("sites", &["28", "42"]),
            ("population_share", &["0.03130410332194567", "0.06614353242982404"]),
            ("viral_load", &["1380.8", "1478.6"]),
            ("viral_load_normalized", &["1865.5711119713842", "1952.3959069340665"]),
            ("smoothed", &["1304.4383745065877", "1804.3279095541304"]),
            ("smoothed_upper", &["1772.0182137874783", "2444.3650414147205"]),
            ("smoothed_lower", &["960.2381395665838", "1331.8793020013659"]),
        ],
    );
}

#[test]
fn reads_rki_influenza() {
    reads(
        "rki_influenza",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/Influenzafaelle_in_Deutschland/main/IfSG_Influenzafaelle.tsv",
        "rki_influenza.tsv",
        &[
            ("week", &["2020-W01", "2020-W01"]),
            ("region", &["Deutschland", "Deutschland"]),
            ("region_id", &["00", "00"]),
            ("age_group", &["00+", "00-14"]),
            ("cases", &["1536", "384"]),
            ("incidence", &["1.83", "3.29"]),
        ],
    );
}

#[test]
fn reads_rki_covid19() {
    reads(
        "rki_covid19",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/COVID-19-Faelle_in_Deutschland/main/IfSG_COVID-19-Faelle.tsv",
        "rki_covid19.tsv",
        &[
            ("week", &["2020-W01", "2020-W01"]),
            ("region", &["Deutschland", "Deutschland"]),
            ("region_id", &["00", "00"]),
            ("age_group", &["00-04", "05-14"]),
            ("cases", &["0", "0"]),
            ("incidence", &["0", "0"]),
        ],
    );
}

#[test]
fn reads_rki_rsv() {
    reads(
        "rki_rsv",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/Respiratorische_Synzytialvirusfaelle_in_Deutschland/main/IfSG_RSVfaelle.tsv",
        "rki_rsv.tsv",
        &[
            ("week", &["2023-W31", "2023-W31"]),
            ("region", &["Deutschland", "Deutschland"]),
            ("region_id", &["00", "00"]),
            ("age_group", &["00-04", "05-14"]),
            ("cases", &["0", "0"]),
            ("incidence", &["0", "0"]),
        ],
    );
}

#[test]
fn reads_rki_respiratory_consultations() {
    reads(
        "rki_respiratory_consultations",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/ARE-Konsultationsinzidenz/main/ARE-Konsultationsinzidenz.tsv",
        "rki_respiratory_consultations.tsv",
        &[
            ("season", &["2012/13", "2012/13"]),
            ("week", &["2012-W40", "2012-W40"]),
            ("region", &["Bundesweit", "Bundesweit"]),
            ("region_id", &["0", "0"]),
            ("age_group", &["00+", "0-4"]),
            ("incidence", &["970", "3882"]),
        ],
    );
}

#[test]
fn reads_rki_severe_respiratory_admissions() {
    reads(
        "rki_severe_respiratory_admissions",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/SARI-Hospitalisierungsinzidenz/main/SARI-Hospitalisierungsinzidenz.tsv",
        "rki_severe_respiratory_admissions.tsv",
        &[
            ("season", &["2026/27", "2026/27"]),
            ("week", &["2026-W51", "2026-W51"]),
            ("age_group", &["0-4", "5-14"]),
            ("diagnosis", &["Gesamt", "Gesamt"]),
            ("incidence", &["29.6", "7.6"]),
        ],
    );
}

#[test]
fn reads_rki_grippeweb() {
    reads(
        "rki_grippeweb",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/GrippeWeb_Daten_des_Wochenberichts/main/GrippeWeb_Daten_des_Wochenberichts.tsv",
        "rki_grippeweb.tsv",
        &[
            ("season", &["2010/11", "2010/11"]),
            ("week", &["2011-W22", "2011-W22"]),
            ("region", &["Bundesweit", "Bundesweit"]),
            ("age_group", &["0-4", "5-14"]),
            ("illness", &["ARE", "ARE"]),
            ("reports", &["45", "108"]),
            ("incidence", &["28065", "5267"]),
        ],
    );
}

#[test]
fn reads_rki_emergency_departments() {
    reads(
        "rki_emergency_departments",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/Daten_der_Notaufnahmesurveillance/main/Notaufnahmesurveillance_Zeitreihen_Syndrome.tsv",
        "rki_emergency_departments.tsv",
        &[
            ("date", &["17897", "17898"]),
            ("department_type", &["all", "all"]),
            ("age_group", &["0-4", "0-4"]),
            ("syndrome", &["ARI", "ARI"]),
            ("share", &["28.814", "27.273"]),
            ("share_7_days", &["NULL", "NULL"]),
            ("expected", &["26.3545168275563", "26.4266975044501"]),
            ("expected_lower", &["22.1466172128425", "22.2128557677076"]),
            ("expected_upper", &["30.7995839815793", "30.8777080587767"]),
            ("departments", &["8", "10"]),
        ],
    );
}

#[test]
fn reads_rki_intensive_care() {
    reads(
        "rki_intensive_care",
        [],
        "https://raw.githubusercontent.com/robert-koch-institut/Intensivkapazitaeten_und_Intensivbettenbelegung_in_Deutschland/main/Intensivregister_Bundeslaender_Kapazitaeten.csv",
        "rki_intensive_care.csv",
        &[
            ("date", &["18341", "18341"]),
            ("region_id", &["01", "02"]),
            ("region", &["Schleswig-Holstein", "Hamburg"]),
            ("care_group", &["Erwachsene", "Erwachsene"]),
            ("care_subgroup", &["ERWACHSENE", "ERWACHSENE"]),
            ("units", &["13", "11"]),
            ("beds_occupied", &["16", "24"]),
            ("beds_free", &["99", "115"]),
            ("beds_reserve", &["NULL", "NULL"]),
            ("ventilation_free", &["68", "70"]),
            ("operating_normally", &["11", "9"]),
            ("operating_partly_restricted", &["2", "0"]),
            ("operating_restricted", &["0", "2"]),
            ("operating_unknown", &["0", "0"]),
        ],
    );
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("rki_wastewater.tsv")),
    });
    run("rki_wastewater", [], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("rki_wastewater", [], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("rki_wastewater", [], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}

#[test]
fn intensive_care_has_a_file_per_level() {
    for (level, name) in [
        (Argument::Null, "Bundeslaender"),
        (text("state"), "Bundeslaender"),
        (text("germany"), "Deutschland"),
    ] {
        let source = Source::new(|_, _| respond(200, file("rki_intensive_care.csv")));
        run("rki_intensive_care", [level], &source).unwrap();
        let end = format!("/main/Intensivregister_{name}_Kapazitaeten.csv");
        assert!(source.requests.borrow()[0].url.ends_with(&end));
    }
    let source = Source::new(|_, _| respond(200, ""));
    let message = error("rki_intensive_care", [text("city")], &source);
    assert_eq!(message, "level must be state or germany, not 'city'");
    assert!(source.requests.borrow().is_empty());
}

#[test]
fn a_file_without_a_field_is_an_error() {
    let source = Source::new(|_, _| respond(200, "Meldewoche\tRegion\n2026-W51\tBerlin\n"));
    let message = error("rki_influenza", [], &source);
    assert_eq!(message, "the file has no field Region_Id, only Meldewoche, Region");
}

#[test]
fn large_files_become_many_outputs() {
    let row = "2026-W51\tBerlin\t11\t00+\t5\t1.25\n";
    let body = format!(
        "Meldewoche\tRegion\tRegion_Id\tAltersgruppe\tFallzahl\tInzidenz\n{}",
        row.repeat(50_000)
    );
    let source = Source::new(|_, _| respond(200, body.as_str()));
    let output = run("rki_influenza", [], &source).unwrap();
    assert!(output.batches().unwrap().len() > 1);
    let cases = column(&output, "cases");
    assert_eq!((cases.len(), cases[49_999].as_str()), (50_000, "5"));
}
