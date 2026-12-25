//! System login autostart entry configuration (`.desktop` in autostart directory).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const DESKTOP_ENTRY_GROUP: &str = "Desktop Entry";
const AUTOSTART_DESKTOP_ENTRY: &str = "[Desktop Entry]\n\
Type=Application\n\
Name=Gihomo\n\
Comment=Modern GTK4 & Libadwaita Mihomo Proxy Client\n\
Exec=gihomo --minimized\n\
Icon=art.artforge.Gihomo\n\
Terminal=false\n\
Categories=Network;\n\
X-GNOME-Autostart-enabled=true\n";

static TMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

fn autostart_file_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("autostart/art.artforge.Gihomo.desktop"))
}

/// Parse desktop entry content using `glib::KeyFile` to determine whether autostart is enabled.
///
/// Honors `Hidden=true` (XDG Autostart spec) and `X-GNOME-Autostart-enabled=false`,
/// including arbitrary whitespace around `=`. Invalid or malformed desktop entries
/// are treated as disabled.
fn parse_autostart_enabled(content: &str) -> bool {
    let keyfile = glib::KeyFile::new();
    if keyfile
        .load_from_data(content, glib::KeyFileFlags::NONE)
        .is_err()
    {
        return false;
    }
    if !keyfile.has_group(DESKTOP_ENTRY_GROUP) {
        return false;
    }

    if keyfile
        .boolean(DESKTOP_ENTRY_GROUP, "Hidden")
        .unwrap_or(false)
    {
        return false;
    }

    if keyfile
        .has_key(DESKTOP_ENTRY_GROUP, "X-GNOME-Autostart-enabled")
        .unwrap_or(false)
    {
        return keyfile
            .boolean(DESKTOP_ENTRY_GROUP, "X-GNOME-Autostart-enabled")
            .unwrap_or(false);
    }

    true
}

fn write_file_atomic(path: &Path, content: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "autostart path has no parent directory",
        )
    })?;
    fs::create_dir_all(parent)?;

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("autostart.desktop");
    let pid = std::process::id();
    let seq = TMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = parent.join(format!(".{file_name}.{pid}.{seq}.tmp"));

    let write_result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(content)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp_path, path)?;
        let _ = fs::File::open(parent).and_then(|dir| dir.sync_all());
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }

    write_result
}

fn is_autostart_enabled_at(path: &Path) -> bool {
    fs::read_to_string(path)
        .map(|content| parse_autostart_enabled(&content))
        .unwrap_or(false)
}

fn set_autostart_at(path: &Path, enabled: bool) -> io::Result<()> {
    if enabled {
        write_file_atomic(path, AUTOSTART_DESKTOP_ENTRY.as_bytes())?;
    } else {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }?;
    }
    Ok(())
}

/// Check if autostart at system login is currently enabled.
pub fn is_autostart_enabled() -> bool {
    let Some(path) = autostart_file_path() else {
        return false;
    };
    is_autostart_enabled_at(&path)
}

/// Enable or disable autostart at system login.
pub fn set_autostart(enabled: bool) -> io::Result<()> {
    let Some(path) = autostart_file_path() else {
        return Ok(());
    };
    set_autostart_at(&path, enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let pid = std::process::id();
        let seq = TMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("gihomo-autostart-test-{name}-{pid}-{seq}"));
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn default_entry_uses_valid_category_and_is_enabled() {
        assert!(AUTOSTART_DESKTOP_ENTRY.contains("Categories=Network;\n"));
        assert!(!AUTOSTART_DESKTOP_ENTRY.contains("Proxy;"));
        assert!(parse_autostart_enabled(AUTOSTART_DESKTOP_ENTRY));
    }

    #[test]
    fn parse_handles_missing_gnome_key_as_enabled() {
        let content = "\
[Desktop Entry]
Type=Application
Name=Gihomo
Exec=gihomo --minimized
Categories=Network;
";
        assert!(parse_autostart_enabled(content));
    }

    #[test]
    fn parse_handles_hidden_true_and_whitespace() {
        let hidden = "\
[Desktop Entry]
Type=Application
Name=Gihomo
Hidden=true
X-GNOME-Autostart-enabled=true
";
        assert!(!parse_autostart_enabled(hidden));

        let hidden_spaced = "\
[Desktop Entry]
Type=Application
Name=Gihomo
Hidden = true
";
        assert!(!parse_autostart_enabled(hidden_spaced));

        let hidden_false = "\
[Desktop Entry]
Type=Application
Name=Gihomo
Hidden = false
X-GNOME-Autostart-enabled = true
";
        assert!(parse_autostart_enabled(hidden_false));
    }

    #[test]
    fn parse_handles_gnome_autostart_disabled_with_whitespace() {
        let disabled = "\
[Desktop Entry]
Type=Application
Name=Gihomo
X-GNOME-Autostart-enabled=false
";
        assert!(!parse_autostart_enabled(disabled));

        let disabled_spaced = "\
[Desktop Entry]
Type=Application
Name=Gihomo
X-GNOME-Autostart-enabled = false
";
        assert!(!parse_autostart_enabled(disabled_spaced));
    }

    #[test]
    fn parse_rejects_malformed_or_missing_group_or_invalid_flag() {
        assert!(!parse_autostart_enabled(""));
        assert!(!parse_autostart_enabled("not a desktop file"));
        assert!(!parse_autostart_enabled("[Other Group]\nName=Gihomo\n"));
        let invalid_flag = "\
[Desktop Entry]
Type=Application
Name=Gihomo
X-GNOME-Autostart-enabled=maybe
";
        assert!(!parse_autostart_enabled(invalid_flag));
    }

    #[test]
    fn parse_ignores_commented_out_disable_flags() {
        let content = "\
[Desktop Entry]
Type=Application
Name=Gihomo
# X-GNOME-Autostart-enabled=false
# Hidden=true
";
        assert!(parse_autostart_enabled(content));
    }

    #[test]
    fn set_autostart_at_writes_atomically_and_disables_cleanly() {
        let dir = temp_dir("atomic");
        let desktop_path = dir.join("nested/art.artforge.Gihomo.desktop");

        assert!(!is_autostart_enabled_at(&desktop_path));

        set_autostart_at(&desktop_path, true).expect("enable autostart");
        assert!(is_autostart_enabled_at(&desktop_path));
        let written = fs::read_to_string(&desktop_path).expect("read written desktop file");
        assert_eq!(written, AUTOSTART_DESKTOP_ENTRY);

        // No leftover temp files in parent directory.
        let parent = desktop_path.parent().expect("parent exists");
        let entries: Vec<_> = fs::read_dir(parent)
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["art.artforge.Gihomo.desktop"]);

        // Disable removes file; disabling again is a no-op.
        set_autostart_at(&desktop_path, false).expect("disable autostart");
        assert!(!desktop_path.exists());
        assert!(!is_autostart_enabled_at(&desktop_path));
        set_autostart_at(&desktop_path, false).expect("idempotent disable");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn set_autostart_at_overwrites_existing_disabled_file() {
        let dir = temp_dir("overwrite");
        let desktop_path = dir.join("art.artforge.Gihomo.desktop");
        fs::write(
            &desktop_path,
            "[Desktop Entry]\nType=Application\nHidden = true\n",
        )
        .expect("seed disabled file");
        assert!(!is_autostart_enabled_at(&desktop_path));

        set_autostart_at(&desktop_path, true).expect("re-enable autostart");
        assert!(is_autostart_enabled_at(&desktop_path));

        let _ = fs::remove_dir_all(&dir);
    }
}
