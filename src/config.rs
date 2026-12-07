use std::fs;
use std::io::Write;
use toml::Table;

//NOTE: consider adding Left and Right
#[derive(PartialEq)]
pub enum BarPosition {
    Top,
    Bottom,
}

pub struct Config {
    pub bar_pos: BarPosition,
    pub bar_height: u16,
    pub bar_col: u32,
    pub monitor: i8,
    pub font: String,
    pub font_col: u32,
    pub time_format: String,
}

pub fn load_config() -> Result<Config, std::io::Error> {
    //TODO: open the config from the config dir

    const DEFAULT_CONFIG: &str = r#"bar_position = "Top"
bar_height = 20
bar_color = 0xFFFFFF
monitor = "Auto"
font = "fixed"
font_color = 0x000000
#elements
time_format = "%H:%M:%S %d.%m.%Y""#;

    let mut contents = fs::read_to_string("config.toml");

    if contents.is_err() {
        let mut file = fs::File::create("config.toml")?;
        file.write_all(DEFAULT_CONFIG.as_bytes())?;

        contents = Ok(String::from(DEFAULT_CONFIG));
    }

    let contents = contents
        .unwrap()
        .parse::<Table>()
        .map_err(std::io::Error::other)?;

    let bar_position_str = contents["bar_position"]
        .as_str()
        .ok_or(std::io::Error::other("could not parse bar_position"))?;

    let bar_position: BarPosition = match bar_position_str {
        "Top" => BarPosition::Top,
        "Bottom" => BarPosition::Bottom,
        _ => BarPosition::Top,
    };

    let monitor_num = contents["monitor"]
        .as_str()
        .ok_or(std::io::Error::other("could not parse monitor"))?;

    let monitor_num: i8 = match monitor_num {
        "Auto" => 0,
        "All" => -1,
        _ => monitor_num.parse().unwrap(),
    };

    let font_name = contents["font"]
        .as_str()
        .ok_or(std::io::Error::other("could not parse font"))?
        .to_string();

    let config = Config {
        bar_pos: bar_position,
        bar_height: contents["bar_height"]
            .as_integer()
            .ok_or(std::io::Error::other("could not parse bar_height"))? as u16,
        bar_col: contents["bar_color"]
            .as_integer()
            .ok_or(std::io::Error::other("could not parse bar_color"))? as u32,
        monitor: monitor_num,
        font: font_name,
        font_col: contents["font_color"]
            .as_integer()
            .ok_or(std::io::Error::other("could not parse font_color"))? as u32,
        time_format: contents["time_format"]
            .as_str()
            .ok_or(std::io::Error::other("could not parse time_format"))?
            .to_string(),
    };

    Ok(config)
}
