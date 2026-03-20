#[cfg(target_os = "windows")]
pub fn default_excludes() -> &'static [&'static str] {
    &[
        "$Recycle.Bin",
        "System Volume Information",
        "pagefile.sys",
        "hiberfil.sys",
        "swapfile.sys",
    ]
}

#[cfg(target_os = "linux")]
pub fn default_excludes() -> &'static [&'static str] {
    &["/proc", "/sys", "/dev", "/run"]
}

#[cfg(target_os = "macos")]
pub fn default_excludes() -> &'static [&'static str] {
    &["/System/Volumes/Data", ".Spotlight-V100", ".fseventsd"]
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub fn default_excludes() -> &'static [&'static str] {
    &[]
}
