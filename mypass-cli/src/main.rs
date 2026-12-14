use mypass::{Config, generate};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct ConfigFile {
    services: HashMap<String, Config>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use clap::{ArgAction, arg, command};

    let matches = command!()
        .arg(
            arg!([service] "Service name to generate a password for")
                .required_unless_present("list"),
        )
        .arg(
            arg!(-l --list "List registered services")
                .action(ArgAction::SetTrue)
                .conflicts_with("service"),
        )
        .get_matches();

    let xdg_dirs = xdg::BaseDirectories::with_prefix("mypass");
    let config = xdg_dirs.place_config_file("config.json")?;

    let config = std::fs::read_to_string(config)?;
    let ConfigFile { services } = serde_json::from_str::<ConfigFile>(&config)?;

    if matches.get_flag("list") {
        let mut names: Vec<&String> = services.keys().collect();
        names.sort();
        for name in names {
            println!("{name}");
        }
        return Ok(());
    }

    let service = matches
        .get_one::<String>("service")
        .expect("missing service name");

    let config = services.get(service).expect("unknown service");

    let masterpass = xdg_dirs.place_config_file("masterpass")?;
    let masterpass = std::fs::read(masterpass)?;

    let phrase = rpassword::prompt_password("Phrase: ")?;

    println!(
        "{}",
        generate(config, service, &phrase, &masterpass).as_ref()
    );
    Ok(())
}
