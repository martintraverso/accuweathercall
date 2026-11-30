//! Maps AccuWeather icon numbers to the emoji shortcodes used in the Slack report.

pub fn convert_icon(icon: i32) -> &'static str {
    match icon {
        1..=5 => ":soleado:",
        6 => ":casi_todo_soleado:",
        7..=8 | 11 | 22 | 35..=38 => ":nube:",
        12 | 18 | 25 | 39..=40 => ":nube_de_lluvia:",
        13..=14 => ":sol_tras_nubes_lluvia:",
        15..=17 | 41..=42 => ":nube_de_truenos_y_lluvia:",
        19 | 26 | 29 => ":nube_de_nieve:",
        20..=21 | 23 => ":sol_con_nubes:",
        24 => ":cubito_de_hielo:",
        30 => ":cara_con_calor:",
        31 => ":cara_con_frio:",
        32 => ":guión:",
        33..=34 => ":luna_llena_con_cara:",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_icon_return_correctly() {
        assert_eq!(convert_icon(4), ":soleado:");
        assert_eq!(convert_icon(36), ":nube:");
        assert_eq!(convert_icon(15), ":nube_de_truenos_y_lluvia:");
        assert_eq!(convert_icon(33), ":luna_llena_con_cara:");
        assert_eq!(convert_icon(99), "");
    }
}
