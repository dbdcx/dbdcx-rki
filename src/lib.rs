//! RKI: Health Surveillance in Germany. sources.rs has what the functions ask for and their columns, and
//! delimited.rs their implementation.

mod delimited;
mod http;
mod parser;
mod sources;
mod time;
mod value;

use delimited::Read;

dbdcx::export! {
    table "rki_wastewater" => Read<sources::Wastewater>,
    table "rki_wastewater_germany" => Read<sources::WastewaterGermany>,
    table "rki_influenza" => Read<sources::Influenza>,
    table "rki_covid19" => Read<sources::Covid19>,
    table "rki_rsv" => Read<sources::Rsv>,
    table "rki_respiratory_consultations" => Read<sources::RespiratoryConsultations>,
    table "rki_severe_respiratory_admissions" => Read<sources::SevereRespiratoryAdmissions>,
    table "rki_grippeweb" => Read<sources::Grippeweb>,
    table "rki_emergency_departments" => Read<sources::EmergencyDepartments>,
    table "rki_intensive_care" => Read<sources::IntensiveCare>,
}
