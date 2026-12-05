use std::fs;
use std::io::Write;
use toml::Table;

pub struct Config {
    pub bar_height: u16,
    pub monitor: i8,
    pub font: String,
}

pub fn load_config() -> Result<Config, std::io::Error> {
    //TODO: open the config from the config dir

    const DEFAULT_CONFIG: &str = r#"bar_height = 20
monitor = "Auto"
font = "fixed"#;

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
        bar_height: contents["bar_height"]
            .as_integer()
            .ok_or(std::io::Error::other("could not parse bar_height"))? as u16,
        monitor: monitor_num,
        font: font_name,
    };

    Ok(config)
}
