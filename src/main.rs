use std::path::PathBuf;
use cxx_fetch::cxx_fetch;

#[tokio::main]
pub async fn main() {
    let mut logger = env_logger::builder();
    logger.filter_level(log::LevelFilter::Debug);
    logger.init();
    
    let p = PathBuf::from("./build");
    cxx_fetch(&p, "nlohmann_json").await.unwrap();
}