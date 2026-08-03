mod config;
mod engine;
mod workers;
mod models;
mod storage;
mod formatter;

use config::Config;
use engine::run;

fn main() {
    let config = Config::new();

    run(config);
}
