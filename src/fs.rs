use std::path::Path;
use std::path::PathBuf;
use std::io;
use std::fs;
use std::time::SystemTime;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileData {
    pub path: PathBuf,
    pub stat: MetadataInfo,
    pub symlink: Option<PathBuf>,
}

impl  FileData {
    #[inline]
    pub fn is_symlink(&self) -> bool {
	self.symlink.is_some()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MetadataInfo {
    pub mtime: String,
    pub len: u64,
    pub is_dir: bool,
    is_writeable: bool,
    //is_special_file: bool,
}

impl MetadataInfo {
    pub fn collect(metadata: &fs::Metadata) -> Self {
	let filetype = metadata.file_type();
	MetadataInfo {
	    mtime: system_time_to_iso8601(metadata.modified().unwrap()),
	    len: metadata.len(),
	    is_dir: filetype.is_dir(),
	    is_writeable: !metadata.permissions().readonly(),
	    //is_special_file: is_special_file(&filetype),
	}
    }
    #[inline]
    pub fn is_dir(&self) -> bool {
	self.is_dir
    }
    #[inline]
    pub fn is_writeable(&self) -> bool {
	self.is_writeable
    }
    /*
    #[inline]
    pub fn is_file(&self) -> bool {
	!self.is_dir
    }
    #[inline]
    pub fn is_special_file(&self) -> bool {
	self.is_special_file
    }
     */
}

pub fn dirlist(dir: &Path, vec: &mut Vec<PathInfo>) -> io::Result<()> {
    //TODO: check dir: is_dir() ?
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
	let path = entry.path();
	//let metadata = entry.metadata()?;
	//vec.push(MetadataInfo::collect(&metadata));
	vec.push(PathInfo::new(path));
    }
    Ok(())
}

pub fn system_time_to_rfc2822(sys_time: SystemTime) -> String {
    let datetime: DateTime<Utc> = sys_time.into();
    datetime.to_rfc2822()
}

// ISO 8601 UTC format (JavaScript-friendly)
pub fn system_time_to_iso8601(sys_time: SystemTime) -> String {
    let datetime: DateTime<Utc> = sys_time.into();
    datetime.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}


#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PathInfo {
    NotExists(PathBuf),
    NotAccessible(PathBuf),
    Exists(FileData),
    SymlinkBroken(FileData),
    SymlinkNotAccessible(FileData),
}

impl PathInfo {
    pub fn new(path: PathBuf) -> PathInfo {
	use PathInfo::*;
	match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => NotExists(path),
            Err(_error) => NotAccessible(path),
            Ok(symlink_metadata) => {
		let mut stat = MetadataInfo::collect(&symlink_metadata);
		if ! symlink_metadata.is_symlink() {
		    // not a symlink
		    Exists(
			FileData {
			    path,
			    stat,
			    symlink: None,
			}
		    )
		} else {
		    let symlink = fs::read_link(&path).ok();
		    // follow the symlink, get metadata for the symlink target
		    match fs::metadata(&path) {
			Err(error) if error.kind() == io::ErrorKind::NotFound => {
			    SymlinkBroken(
				FileData {
				    path,
				    stat,
				    symlink,
				}
			    )
			},
			Err(_error) => SymlinkNotAccessible(
			    FileData {
				path,
				stat,
				symlink,
			    }
			),
			Ok(metadata) => {
				let symlink_dest_stat = MetadataInfo::collect(&metadata);
				stat.is_dir = symlink_dest_stat.is_dir;
			    Exists(
				FileData {
				    path,
				    stat,
				    symlink,
				}
			    )
			},
		    }
		}
	    },
	}
    }
}


#[cfg(test)]
mod tests {

    use std::fs;
    use std::path::Path;
    //use std::path::PathBuf;
    use super::*;

    // unix-only for now
    #[test]
    #[cfg(unix)]
    fn test_symlinks() {
	let link_path = Path::new("link");
	#[cfg(unix)]
	{
            use std::os::unix::fs::symlink;
	    symlink("/origin_does_not_exist/", link_path).expect("Failed to create symlink");
	}
	#[cfg(windows)]
	{
            use std::os::windows::fs::symlink_file;
	    symlink_file("/origin_does_not_exist/", link_path).expect("Failed to create symlink");
	}
	let stat = PathInfo::new(link_path.to_path_buf());
	assert!(
	    match stat {
		PathInfo::SymlinkBroken(_) => true,
		_ => false,
	    }
	);
	let _ = fs::remove_file(link_path);
    }

}

