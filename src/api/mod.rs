//! One module per AccuWeather API group. Each exposes a borrowed handle obtained from the
//! client, e.g. `client.forecasts().daily(..)`.

pub mod alarms;
pub mod alerts;
pub mod current;
pub mod forecasts;
pub mod indices;
pub mod lightning;
pub mod locations;
pub mod minutecast;
pub mod translations;
pub mod tropical;

use crate::client::AccuWeatherClient;

impl AccuWeatherClient {
    pub fn locations(&self) -> locations::Locations<'_> {
        locations::Locations { client: self }
    }
    pub fn current(&self) -> current::Current<'_> {
        current::Current { client: self }
    }
    pub fn forecasts(&self) -> forecasts::Forecasts<'_> {
        forecasts::Forecasts { client: self }
    }
    pub fn indices(&self) -> indices::Indices<'_> {
        indices::Indices { client: self }
    }
    pub fn alarms(&self) -> alarms::Alarms<'_> {
        alarms::Alarms { client: self }
    }
    pub fn minutecast(&self) -> minutecast::MinuteCast<'_> {
        minutecast::MinuteCast { client: self }
    }
    pub fn alerts(&self) -> alerts::Alerts<'_> {
        alerts::Alerts { client: self }
    }
    pub fn imagery(&self) -> alerts::Imagery<'_> {
        alerts::Imagery { client: self }
    }
    pub fn tropical(&self) -> tropical::Tropical<'_> {
        tropical::Tropical { client: self }
    }
    pub fn lightning(&self) -> lightning::Lightning<'_> {
        lightning::Lightning { client: self }
    }
    pub fn translations(&self) -> translations::Translations<'_> {
        translations::Translations { client: self }
    }
}
