use std::{fs, io::{self, Cursor}, path::Path};

use log::{debug, trace};

use crate::{console_bar::ConsoleBar, manifest::Manifest, result::FetchResult};

/// Fetches repository data and extracts it
pub async fn fetch_cxx(file_path: &Path, manifest: &Manifest) -> FetchResult {
    use crate::manifest::RepoType::*;

    let bar = {
        let msg = format!("Fetching repository data for {}", manifest.name);
        ConsoleBar::new(&msg)
    };

    return match manifest.repo_type {
        SingleHeader => {
            let result = handle_single_header(file_path, manifest);
            bar.finish();
            result.await
        },
        Zip => {
            let result = handle_compressed_lib(file_path, manifest);
            bar.finish();
            result.await
        },
        _ => {
            bar.finish();
            Err(String::from("Invalid repository type in field repo_type"))
        },
    }

    
}

async fn handle_compressed_lib(file_path: &Path, manifest: &Manifest) -> FetchResult {
    let name = &manifest.name;
    let mut file_path = file_path.to_path_buf();
    file_path.push(&name);
    file_path.push("temp");
    {
        let mut temp = file_path.clone();
        temp.push("build");
        fs::create_dir_all(temp).unwrap();
    }
    let url = manifest.repo.to_str().unwrap_or_default();
    let response = match reqwest::get(url).await {
        Ok(res) => res,
        Err(_) => {
            return Err(String::from("Connection error: could not fetch repo"));
        }
    };
    let c = Cursor::new(response.bytes().await.unwrap());

    let mut archive = zip::ZipArchive::new(c).unwrap();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let outpath = match file.enclosed_name() {
            Some(path) => {
                // pop the first element of this - make everything go into temp
                let path = {
                    let mut components = path.components();
                    components.next();
                    components.as_path()
                };
                let mut out = file_path.clone();
                out.push(path);
                out
            },
            None => continue,
        };

        if file.is_dir() {
            trace!("File {} extracted to \"{}\"", i, outpath.display());
            fs::create_dir_all(outpath).unwrap();
        } else {
            
            trace!("File {} extracted to \"{}\" ({} bytes)",
            i,
            outpath.display(),
            file.size());

            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).unwrap();
                }
            }
            let mut outfile = fs::File::create(&outpath).unwrap();
            io::copy(&mut file, &mut outfile).unwrap();
        }
    }
    // println!("Successfully extracted repository data for {}", name);

    Ok(())
}

/// Fetches a single header library and places it appropriately
/// Carrying with the assumption that all of these will just be links to a raw file
async fn handle_single_header(file_path: &Path, manifest: &Manifest) -> FetchResult {

    let url = manifest.repo.to_str().unwrap_or_default();
    let response = match reqwest::get(url).await {
        Ok(res) => res,
        Err(_) => {
            return Err(String::from("Connection error: could not fetch repo"));
        }
    };

    let file = response.text().await.unwrap();

    let mut path = file_path.to_path_buf();
    path.push("include");
    path.push(&manifest.name);
    fs::create_dir_all(&path).unwrap_or_default(); // don't care about the possible error here

    let file_name = if let Some(file_name) = &manifest.file_name {
        file_name
    } else {
        &manifest.repo.file_name().unwrap_or_default().to_os_string()
    };

    path.push(file_name);
    fs::write(path, file).unwrap();

    Ok(())
}