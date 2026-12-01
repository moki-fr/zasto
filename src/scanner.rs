use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

pub fn scan(start_dir: &Path, ignorelist_arg: Vec<PathBuf>) -> HashMap<String, u64> {
    let default_ignore_list: [PathBuf; 8] = [
        PathBuf::from("C:/Windows/"),
        PathBuf::from("/proc/"),
        PathBuf::from("/dev/"),
        PathBuf::from("/run/"),
        PathBuf::from("/mnt/"),
        PathBuf::from("/sys/"),
        PathBuf::from("/boot/"),
        PathBuf::from("/media/"),
    ];

    let mut table = HashMap::new();

    for entry in jwalk::WalkDir::new(start_dir) {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();

        // check default banned paths
        if default_ignore_list
            .iter()
            .any(|ignored| path.starts_with(ignored))
        {
            continue;
        }

        // check ignored paths
        if ignorelist_arg
            .iter()
            .any(|ignored| path.starts_with(ignored))
        {
            continue;
        }

        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                table.insert(path.to_string_lossy().into_owned(), metadata.len());
            }
        }
    }

    table
}

pub fn sort_results(
    scan_result: &HashMap<String, u64>,
    scan_output_lenght: usize,
) -> HashMap<&String, &u64> {
    let mut entries: Vec<_> = scan_result.iter().collect();

    entries.sort_unstable_by_key(|&(_, size)| std::cmp::Reverse(*size));

    let mut first_values: HashMap<&String, &u64> = HashMap::new();

    for (path, size) in entries.iter().take(scan_output_lenght) {
        first_values.insert(path, size);
    }

    first_values
}

pub fn get_disk_usage() -> Result<(u64, u64), std::io::Error> {
    #[cfg(target_os = "windows")]
    let path = String::from(r"C:\");

    #[cfg(not(target_os = "windows"))]
    let path = String::from("/");

    let total = fs2::total_space(&path)?;
    let available = fs2::available_space(path)?;

    Ok((total, available))
}
