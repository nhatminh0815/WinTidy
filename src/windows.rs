use crate::report::Report;
use std::{env, fs, io, path::PathBuf};
use winreg::RegKey;
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
};

const CURRENT_VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
const RUN_ONCE: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce";
const STARTUP: &str = r"Microsoft\Windows\Start Menu\Programs\Startup";

pub(crate) fn scan() -> io::Result<Report> {
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let version = machine.open_subkey_with_flags(CURRENT_VERSION, KEY_READ | KEY_WOW64_64KEY)?;
    let installation: String = version.get_value("InstallationType")?;
    let build: String = version.get_value("CurrentBuildNumber")?;
    let windows_build: u32 = build.parse().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Could not read the Windows build number.",
        )
    })?;
    if installation != "Client" || windows_build < 22000 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Scanning requires Windows 11.",
        ));
    }

    let mut report = Report {
        windows_build,
        ..Report::default()
    };
    apps(
        &machine,
        KEY_WOW64_64KEY,
        "machine app registry (64-bit)",
        &mut report,
    );
    apps(
        &machine,
        KEY_WOW64_32KEY,
        "machine app registry (32-bit)",
        &mut report,
    );
    apps(&user, 0, "user app registry", &mut report);

    for (root, view, run_source, once_source) in [
        (
            &machine,
            KEY_WOW64_64KEY,
            "machine Run (64-bit)",
            "machine RunOnce (64-bit)",
        ),
        (
            &machine,
            KEY_WOW64_32KEY,
            "machine Run (32-bit)",
            "machine RunOnce (32-bit)",
        ),
        (&user, 0, "user Run", "user RunOnce"),
    ] {
        startup_registry(root, RUN, view, run_source, &mut report);
        startup_registry(root, RUN_ONCE, view, once_source, &mut report);
    }
    startup_folder("APPDATA", "user Startup folder", &mut report);
    startup_folder("ProgramData", "shared Startup folder", &mut report);
    Ok(report)
}

fn open_optional(
    root: &RegKey,
    path: &str,
    view: u32,
    label: &'static str,
    report: &mut Report,
) -> Option<RegKey> {
    match root.open_subkey_with_flags(path, KEY_READ | view) {
        Ok(key) => Some(key),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(_) => {
            report.warnings.insert(label);
            None
        }
    }
}

fn apps(root: &RegKey, view: u32, source: &'static str, report: &mut Report) {
    let Some(key) = open_optional(root, UNINSTALL, view, source, report) else {
        return;
    };
    for entry in key.enum_keys() {
        let Ok(subkey) = entry else {
            report.warnings.insert(source);
            break;
        };
        let Some(app) = open_optional(&key, &subkey, view, source, report) else {
            continue;
        };
        match app.get_value::<String, _>("DisplayName") {
            Ok(name) if !name.trim().is_empty() => {
                report.installed.insert(name.trim().to_owned());
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                report.warnings.insert(source);
            }
        }
    }
}

fn startup_registry(
    root: &RegKey,
    path: &str,
    view: u32,
    source: &'static str,
    report: &mut Report,
) {
    let Some(key) = open_optional(root, path, view, source, report) else {
        return;
    };
    // Only use entry names. Never interpret or execute registry values.
    for entry in key.enum_values() {
        match entry {
            Ok((name, _)) if !name.is_empty() => {
                report.startup.insert((name, source));
            }
            Ok(_) => {}
            Err(_) => {
                report.warnings.insert(source);
                break;
            }
        }
    }
}

fn startup_folder(variable: &str, source: &'static str, report: &mut Report) {
    let Some(root) = env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
    else {
        report.warnings.insert(source);
        return;
    };
    let entries = match fs::read_dir(root.join(STARTUP)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(_) => {
            report.warnings.insert(source);
            return;
        }
    };
    for entry in entries {
        let Ok(entry) = entry else {
            report.warnings.insert(source);
            continue;
        };
        match entry.file_type() {
            Ok(kind) if !kind.is_dir() => {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.eq_ignore_ascii_case("desktop.ini") {
                    report.startup.insert((name, source));
                }
            }
            Ok(_) => {}
            Err(_) => {
                report.warnings.insert(source);
            }
        }
    }
}
