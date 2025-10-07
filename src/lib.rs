use std::path::Path;

use build::build_cxx;
use fetch::fetch_cxx;
use manifest::try_fetch_manifest;
use result::FetchResult;

mod console_bar;
mod manifest;
mod result;
mod build;
mod fetch;

pub async fn cxx_fetch(file_path: &Path, lib_name: &str) -> FetchResult {
    let manifest = try_fetch_manifest(lib_name).await?;
    fetch_cxx(file_path, &manifest).await?;
    build_cxx(file_path, &manifest)?;
    Ok(())
}