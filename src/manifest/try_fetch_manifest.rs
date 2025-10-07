
use crate::console_bar::ConsoleBar;

use super::Manifest;

static URL: &str = "https://raw.githubusercontent.com/dbecher1/embargo_registry/refs/heads/main/$NAME/manifest.toml";

pub async fn try_fetch_manifest(name: &str) -> Result<Manifest, String> {
    // this will be the last thing I try to set up
    // as it requires setting up a repo with manifest files
    // the flow will be:
    // 1. get name from arg
    // 2. query repo for manifest file by arg name
    // 3. if exists, get and return
    // 4. if not, err

    let bar = {
        let msg = format!("Fetching manifest file for {}", name);
        ConsoleBar::new(&msg)
    };

    let url = URL.replace("$NAME", name);

    let response = match reqwest::get(url).await {
        Ok(res) => {
            if !res.status().is_success() {
                bar.finish();
                return Err("Unable to find package within registry".to_owned()); 
            }
            res
        },
        Err(_) => {
            bar.finish();
            return Err("Unable to find package within registry".to_owned());
        }
    };
    let file = response.text().await.unwrap_or_default();
    // println!("{}", file);
    let manifest = toml::from_str(&file).unwrap();
    bar.finish();

    Ok(manifest)
}