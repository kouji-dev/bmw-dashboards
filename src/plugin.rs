//! The menu entry's files (plugin/), carried inside this program so that the car needs only one file.

use std::fs;
use std::io;
use std::path::Path;

const LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/plugin.so"));
const FILES: [(&str, &[u8]); 6] = [
    ("BmwDashboards.manifest", include_bytes!("../plugin/BmwDashboards.manifest")),
    ("BmwDashboards.xml", include_bytes!("../plugin/BmwDashboards.xml")),
    ("BmwDashboards_ALL_Texts.zip", include_bytes!("../plugin/BmwDashboards_ALL_Texts.zip")),
    ("BmwDashboards_ALL_Images.zip", include_bytes!("../plugin/BmwDashboards_ALL_Images.zip")),
    // the manifest names it without "lib", iDrive opens it with; CarPlay has both, and works
    ("BmwDashboards", LIBRARY),
    ("libBmwDashboards.so", LIBRARY),
];

/// Into a new folder only: writing over files that iDrive has open would crash it.
pub fn write(folder: &Path) -> io::Result<()> {
    fs::create_dir(folder)?;
    for (name, data) in FILES {
        fs::write(folder.join(name), data)?;
    }
    Ok(())
}
