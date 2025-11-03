use std::fs;
use std::path::Path;
use std::io::{self, Error, ErrorKind};
use std::path::PathBuf;


pub trait DirVisitor {

    // returns true or false, whether to descend into this dir recursively
    fn visit_dir(&mut self, _dir: &Path) -> io::Result<bool> {
	Ok(true)
    }
    fn visit_file(&mut self, _file: &Path) -> io::Result<()> {
	Ok(())
    }
    fn read_dir_error_handler(&mut self, _dir: &Path, error: Error) -> io::Result<()> {
	Err(error)
    }

    fn recurse_dir(&mut self, dir: &Path) -> io::Result<()> {
	if !dir.is_dir() {
	    let msg = format!("Oops! recurse_dir: argument {} isn't a directory",	dir.display());
	    // rust 1.83+
	    //return Err(Error::new(ErrorKind::NotADirectory, msg));
	    Err(Error::new(ErrorKind::Other, msg))
	} else if self.visit_dir(dir)? {
	    match fs::read_dir(dir) {
		Err(error) => self.read_dir_error_handler(dir, error),
		Ok(dirlist) => {
		    for entry in dirlist {
			let entry = entry?;
			let pathbuf: PathBuf = entry.path();
			if pathbuf.is_dir() {
			    let is_recurse_dir = self.visit_dir(&pathbuf)?;
			    if !is_recurse_dir {
				continue;
			    } else {
				self.recurse_dir(&pathbuf)?;
			    }
			} else {
			    self.visit_file(&pathbuf)?;
			}
		    }
		    Ok(())
		},
	    }
	} else {
	    Ok(())
	}
    }
}

