use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub proverkacheka: Proverkacheka,
}

#[derive(Deserialize)]
pub struct Proverkacheka {
    pub token: String,
    pub base_url: String,
}

pub fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let config_str = std::fs::read_to_string(path)?;
    let config: Config = toml::from_str(&config_str)?;
    Ok(config)
}
