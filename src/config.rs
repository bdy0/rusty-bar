use std::fs;
use std::io::Write;
use toml::Table;

pub struct Config {
    pub bar_height: u16,
}

pub fn load_config() -> Result<Config, std::io::Error> {
    //TODO: open the config from the config dir

    //TODO: create the config if it doesnt exist
    const DEFAULT_CONFIG: &str = "bar_height = 20";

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

    let config = Config {
        bar_height: contents["bar_height"]
            .as_integer()
            .ok_or(std::io::Error::other("could not parse bar_height"))? as u16,
    };

    Ok(config)
}
