use chrono::{DateTime, Local};
use std::env;
use std::fs;
use std::fs::DirEntry;
use std::io::Error;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();

    let folder_path = match args.get(1) {
        Some(path) => path,
        None => {
            eprintln!("usage: rush-sorter <folder>");
            return;
        }
    };

    let folder_content = read_source_folder(folder_path);

    for file in folder_content {
        let entry = file.expect("failed to read a directory entry");
        let file_path = entry.path();

        if file_path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mp4"))
        {
            let file_created_at = entry
                .metadata()
                .expect("failed to read file metadata")
                .created()
                .expect("creation date not available on this platform");
            let date_time: DateTime<Local> = file_created_at.into();
            let folder_name = date_time.format("%Y-%m").to_string();
            let destination_folder = Path::new(folder_path).join(&folder_name);
            fs::create_dir_all(&destination_folder).expect("failed to create destination folder");
            let file_name = file_path.file_name().expect("failed to read the file name");
            let destination = destination_folder.join(file_name);
            if !destination.exists() {
                fs::rename(&file_path, &destination).expect("failed to move the file");
                println!("{file_name:?} → {folder_name}");
            } else {
                eprintln!("skipped, already exists: {file_name:?}");
            }
        }
    }
}

fn read_source_folder(
    folder_path: impl AsRef<Path>,
) -> impl Iterator<Item = Result<DirEntry, Error>> {
    fs::read_dir(folder_path).expect("failed to read the source folder")
}
