use std::fs;
use toml::Table;

pub struct Config {
    pub bar_height: u16,
}

pub fn load_config() -> Result<Config, std::io::Error> {
    //TODO: open the config from the config dir

    //TODO: create the config if it doesnt exist

    let contents = fs::read_to_string("config.toml")?;

    let contents = contents.parse::<Table>().unwrap();

    let config = Config {
        bar_height: contents["bar_height"]
            .as_integer()
            .ok_or(std::io::Error::other("could not parse bar_height"))? as u16,
    };

    Ok(config)
}
