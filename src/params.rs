//! Fixed choices that appear in endpoint paths. Using enums makes invalid values (such as a
//! "3day" forecast) impossible to send.

use std::fmt;
use std::str::FromStr;

use crate::error::Error;

macro_rules! path_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $value),+ }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = Error;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let wanted = s.trim();
                $name::ALL
                    .iter()
                    .copied()
                    .find(|v| v.as_str().eq_ignore_ascii_case(wanted))
                    .ok_or_else(|| {
                        let options: Vec<_> = $name::ALL.iter().map(|v| v.as_str()).collect();
                        Error::InvalidInput(format!(
                            "'{s}' is not a valid {}; expected one of: {}",
                            stringify!($name),
                            options.join(", ")
                        ))
                    })
            }
        }
    };
}

path_enum!(
    /// Daily forecast ranges: `/forecasts/v1/daily/{N}day`.
    Days { One => "1", Five => "5", Seven => "7", Ten => "10", Fifteen => "15" }
);

path_enum!(
    /// Hourly forecast ranges: `/forecasts/v1/hourly/{N}hour`.
    Hours { One => "1", Twelve => "12", TwentyFour => "24", SeventyTwo => "72", OneTwenty => "120" }
);

path_enum!(
    /// Daily index ranges: `/indices/v1/daily/{N}day`.
    IndexDays { One => "1", Five => "5", Ten => "10", Fifteen => "15" }
);

path_enum!(
    /// Hourly index ranges: `/indices/v1/hourly/{N}hour`.
    IndexHours {
        One => "1", Twelve => "12", TwentyFour => "24", SeventyTwo => "72",
        OneTwenty => "120", TwoForty => "240", ThreeSixty => "360"
    }
);

path_enum!(
    /// Alarm ranges: `/alarms/v1/{N}day`.
    AlarmDays { One => "1", Five => "5", Ten => "10", Fifteen => "15" }
);

path_enum!(
    /// Top-cities list lengths.
    TopCities { Fifty => "50", Hundred => "100", HundredFifty => "150" }
);

path_enum!(
    /// Imagery map sizes.
    MapSize { Small => "480x480", Medium => "640x480", Large => "1024x1024" }
);

path_enum!(
    /// Tropical cyclone basins.
    Basin { AL => "AL", CP => "CP", EP => "EP", NI => "NI", NP => "NP", SI => "SI", SP => "SP" }
);

path_enum!(
    /// Recent-lightning time windows in minutes.
    LightningInterval {
        Five => "5", Fifteen => "15", Thirty => "30", Sixty => "60", OneTwenty => "120"
    }
);

path_enum!(
    /// Lightning strike types for historical queries.
    StrikeType { InCloud => "ic", CloudToGround => "cg" }
);

/// Latitude/longitude pair, validated on construction. Formats as `lat,lon` for `q=`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

impl LatLon {
    pub fn new(lat: f64, lon: f64) -> Result<Self, Error> {
        if !(-90.0..=90.0).contains(&lat) {
            return Err(Error::InvalidInput(format!(
                "latitude {lat} is outside -90..90"
            )));
        }
        if !(-180.0..=180.0).contains(&lon) {
            return Err(Error::InvalidInput(format!(
                "longitude {lon} is outside -180..180"
            )));
        }
        Ok(Self { lat, lon })
    }
}

impl fmt::Display for LatLon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.lat, self.lon)
    }
}

impl FromStr for LatLon {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || Error::InvalidInput(format!("'{s}' is not a 'lat,lon' pair"));
        let (lat, lon) = s.split_once(',').ok_or_else(bad)?;
        let lat = lat.trim().parse().map_err(|_| bad())?;
        let lon = lon.trim().parse().map_err(|_| bad())?;
        LatLon::new(lat, lon)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_parse_and_reject() {
        assert_eq!("5".parse::<Days>().unwrap(), Days::Five);
        assert!("3".parse::<Days>().is_err());
        assert_eq!("640x480".parse::<MapSize>().unwrap(), MapSize::Medium);
        assert_eq!("al".parse::<Basin>().unwrap(), Basin::AL);
        assert!("101".parse::<TopCities>().is_err());
    }

    #[test]
    fn latlon_validation() {
        assert_eq!(
            "-34.9, -56.16".parse::<LatLon>().unwrap().to_string(),
            "-34.9,-56.16"
        );
        assert!("91,0".parse::<LatLon>().is_err());
        assert!("0,181".parse::<LatLon>().is_err());
        assert!("abc".parse::<LatLon>().is_err());
    }
}
