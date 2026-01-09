mod config;
mod domain;
mod infrastructure;

use infrastructure::proverkacheka_api::ProverkachekaClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_config = config::load_config("config.toml")?;
    let proverkacheka_client = ProverkachekaClient::new(
        app_config.proverkacheka.token,
        app_config.proverkacheka.base_url,
    );
    println!("Hello, world!");

    let result = proverkacheka_client
        .get_recipt("t=20260105T1855&s=6432.59&fn=7380440801211079&i=102668&fp=4136198244&n=1")?;
    println!("{:#?}", result);

    Ok(())
}
