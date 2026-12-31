#[cfg(unix)]
mod unix {
    use bat::module_loader::{is_loadable_help, load_and_run};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    fn built_cmd() -> std::path::PathBuf {
        Path::new(env!("CARGO_BIN_EXE_bat"))
            .with_file_name("dos")
            .join("cmd.exe")
    }

    #[test]
    fn loads_runs_and_unloads_the_builtin_cmd_module() {
        assert_eq!(load_and_run(&built_cmd()).unwrap(), 1);
    }

    #[test]
    fn rejects_unrecognized_and_replaced_files() {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("module-loader");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let module = directory.join("cmd.exe");
        fs::copy(built_cmd(), &module).unwrap();
        assert_eq!(load_and_run(&module).unwrap(), 1);
        fs::write(&module, b"not a module").unwrap();
        assert_eq!(
            load_and_run(&module).unwrap_err().kind(),
            std::io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn executable_help_marker_is_not_loadable() {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("executable-help");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let module = directory.join("help.exe");
        let help = Path::new(env!("CARGO_BIN_EXE_bat"))
            .with_file_name("dos")
            .join("help.exe");
        fs::copy(help, &module).unwrap();
        assert!(is_loadable_help(&module).unwrap());
        fs::set_permissions(&module, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!is_loadable_help(&module).unwrap());
    }
}
