use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("cannot read {path}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("bad port: {0}")]
    BadPort(#[from] std::num::ParseIntError),
    #[error("missing key {0}")]
    Missing(&'static str),
}

fn parse_port(text: &str) -> Result<u16, ConfigError> {
    if text.is_empty() {
        return Err(ConfigError::Missing("port"));
    }
    Ok(text.trim().parse()?) // ParseIntError -> ConfigError via #[from]
}

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
        path: path.to_string(),
        source,
    })?;
    parse_port(&text)
}

fn main() {
    let tries = [
        read_port("/no/such/file"),
        parse_port("80x"),
        parse_port(""),
        parse_port("8080"),
    ];
    for t in tries {
        match t {
            Ok(port) => println!("port {port}"),
            Err(e) => println!("error: {e}"),
        }
    }
}
