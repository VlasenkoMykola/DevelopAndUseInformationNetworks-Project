use std::env;
use std::string::String;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

// ====================== storage handler ==============================

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FstreeDB {
    folders: HashMap<String, FrontFolder>,
    files: HashMap<String, FrontFile>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct FrontFolder {
    id: String,
    name: String,
    parent: Option<String>,
    children: Vec<String>,
    owner: String,
    shared: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct FrontFile {
    id: String,
    name: String,
    ext: String,
    size: u64,
    folder: String,
    owner: String,
    modified: String,
}

//================================================================

use std::str;
use std::path::Path;
use std::path::PathBuf;
use regex::bytes::Regex;
use std::fs;
use std::io;
//use std::io::{Error, ErrorKind};
use crate::visit_dir::DirVisitor;
use crate::fs::MetadataInfo;


//const STORAGE_ROOT: &str =".";
pub fn fstree_db() -> tide::Result<FstreeDB> {

    let storage_root = env::var("STORAGE_ROOT").unwrap_or(".".to_string());
    let root_path = Path::new(&storage_root);

    let mut root_visitor = FrontDirVisitor::new(root_path, "root", "My Drive", "me", false);
    let _ = root_visitor.recurse_dir(root_path)
	.inspect_err(|e| tide::log::error!("recurse root error: {:?}", e));
    /*
    let shared_root = env::var("STORAGE_SHARED_ROOT").unwrap_or("static".to_string());
    let shared_path = Path::new(&shared_root);
    let mut shared_visitor = FrontDirVisitor::new(shared_path, "sharedroot", "Shared with me", "team", true);
    let _ = shared_visitor.recurse_dir(shared_path)
	.inspect_err(|e| tide::log::error!("recurse shared root error: {:?}", e));

    for (key, val) in shared_visitor.folders.iter() {
	root_visitor.folders.insert(key.to_string(), val.clone());
    }
    for (key, val) in shared_visitor.files.iter() {
	root_visitor.files.insert(key.to_string(), val.clone());
    }
    */
    let response_data = FstreeDB {
        folders: root_visitor.folders,
	files: root_visitor.files,
    };

    Ok(response_data)
}



pub struct FrontDirVisitor<'c> {
    root_dir: &'c Path,
    ext_re: Regex,
    folders: HashMap<String, FrontFolder>,
    files: HashMap<String, FrontFile>,
    root_id: &'static str,
    root_name: &'static str,
    root_owner: &'static str,
    is_shared: bool,
}

impl <'c>FrontDirVisitor<'c> {

    pub fn new(
	root_dir: &'c Path,
	root_id: &'static str,
	root_name: &'static str,
	root_owner: &'static str,
	is_shared: bool,
    ) -> Self {
	let ext_re = Regex::new(r"(?-u)\.([a-zA-Z0-9]+)$").unwrap();
	let folders = HashMap::new();
	let files = HashMap::new();
	FrontDirVisitor {
	    root_dir,
	    ext_re,
	    folders,
	    files,
	    root_id,
	    root_name,
	    root_owner,
	    is_shared,
	}
    }

    #[inline]
    fn dirpath2dirid(&self, path: &Path) -> String {
	(if path == Path::new("") { Path::new(self.root_id) } else { path })
	    .to_string_lossy().to_string().replace('\\',"/")
    }
    #[inline]
    fn path2parentid(&self, path: &Path) -> String {
	self.dirpath2dirid(path.parent().unwrap_or(Path::new(self.root_id)))
    }

}


impl <'c>DirVisitor for FrontDirVisitor<'c> {

    // root: { id:'root', name:'My Drive', parent:null, children:['proj','media','docs'], owner:'me', shared:false },
    fn visit_dir(&mut self, dir: &Path) -> io::Result<bool> {
	let path = visitor_rebase_abs_path_to_basedir(self.root_dir, dir);
	let name: String = path.file_name().unwrap_or(Path::new(self.root_name).as_os_str()).to_string_lossy().into();
	let id: String = self.dirpath2dirid(path);
	let mut children = Vec::<String>::new();
	dirlist(dir, path, &mut children)
	    .inspect_err(|e| tide::log::error!("dirlist dir={:?} error: {:?}", dir, e))?;
	let parent = if path == Path::new("") { None } else {
	    Some (self.path2parentid(path) )
	};
	let ffolder = FrontFolder {
	    id: id.clone(),
	    name,
	    parent,
	    children,
	    owner: String::from(self.root_owner),
	    shared: self.is_shared,
	};
	self.folders.insert(id, ffolder);
	Ok(true)
    }

    // f1: { id:'f1', name:'Roadmap Q4.md', ext:'doc', size: 42_000, folder:'apollo', owner:'Alex', modified:'2025-09-12T10:20:00Z' },
    fn visit_file(&mut self, file: &Path) -> io::Result<()> {
	let path = visitor_rebase_abs_path_to_basedir(self.root_dir, file);
	let name: String = file.file_name().unwrap().to_string_lossy().into();
	let id = String::from(self.root_owner) + "::" + &path.to_string_lossy().replace('\\',"/");
	let filename_bstr: &[u8] = path.as_os_str().as_encoded_bytes();
	let ext = String::from_utf8(
	    if let Some(captures) = self.ext_re.captures(filename_bstr) {
		captures[1].to_vec()
	    } else {
		b"doc".to_vec()
	    }).unwrap();
	//let metadata = fs::metadata(file)
	//    .inspect_err(|e| tide::log::error!("metadata path={:?} file={:?} error: {:?}", path, file, e))?;
	let metadata_result = fs::metadata(file);
	if metadata_result.is_err() {
	    // ignore broken files/links for now
	    return Ok(())
	}
	let metadata = metadata_result.unwrap();
	let stat = MetadataInfo::collect(&metadata);
	let size = stat.len;
	let modified = stat.mtime;
	let folder = self.path2parentid(path);
	let ffile = FrontFile {
	    id: id.clone(),
	    name,
	    ext,
	    size,
	    folder,
	    owner: String::from(self.root_owner),
	    modified,
	};
	self.files.insert(id.clone(), ffile);
	Ok(())
    }

}

// common visitor functions

fn visitor_rebase_abs_path_to_basedir<'a>(root: &Path, path: &'a Path) -> &'a Path {
    let (new_path, success) = strip_abs_path(root, path);
    if !success {
	// visitor is called from root dir (archive_dir)
	// so we expect that trim will always succeed
	panic!("Oops! visitor_rebase_abs_path_to_arhivedir paniked. path = {} root_dir = {}", path.display(), root.display());
    }
    new_path
}

pub fn strip_abs_path<'a>(abs_root: &Path, path: &'a Path) -> (&'a Path, bool) {
    match path.strip_prefix(abs_root) {
	Ok(stripped_path) => (stripped_path, true),
	Err(_) => {
	    (path, false)
	},
    }
}

pub fn dirlist(dir: &Path, rel_path: &Path, vec: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
	let path = entry.path();
	if entry.file_type()?.is_dir() {
	    if let Some(x) = path.file_name() {
		let mut child = PathBuf::from(rel_path);
		child.push(x);
		vec.push(child.to_string_lossy().into());
	    }
	}
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use std::path::Path;
    use super::*;

    #[test]
    fn test_rebase() {
	let patha = Path::new("/a");
	let pathab = Path::new("/a/b");
	assert_eq!(visitor_rebase_abs_path_to_basedir(patha, pathab),Path::new("b"));
	assert_eq!(visitor_rebase_abs_path_to_basedir(patha, patha),Path::new(""));
    }

}

