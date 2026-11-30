use std::{
    io,
    process::{Command, Output},
};

fn flux(args: &[&str]) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_flux")).args(args).output()
}

#[test]
fn help_and_version_work_without_a_tty() -> io::Result<()> {
    let help = flux(&["--help"])?;
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for option in ["--refresh", "--sort", "--theme", "--ascii"] {
        assert!(text.contains(option), "missing {option} in {text}");
    }
    assert_eq!(flux(&["--version"])?.stdout, b"flux 0.1.0\n");
    Ok(())
}

#[test]
fn invalid_options_are_rejected_before_terminal_setup() -> io::Result<()> {
    for args in [
        ["--refresh", "0"],
        ["--refresh", "199"],
        ["--refresh", "60001"],
        ["--refresh", "never"],
        ["--sort", "swap"],
        ["--theme", "unknown"],
    ] {
        let result = flux(&args)?;
        assert_eq!(result.status.code(), Some(2));
        assert!(!String::from_utf8_lossy(&result.stderr).contains("interactive terminal"));
        assert!(result.stdout.is_empty());
    }
    Ok(())
}

#[test]
fn valid_arguments_require_an_interactive_terminal() -> io::Result<()> {
    for args in [
        ["--refresh", "200"],
        ["--refresh", "500"],
        ["--refresh", "1000"],
        ["--refresh", "60000"],
        ["--sort", "memory"],
        ["--theme", "mono"],
    ] {
        let result = flux(&args)?;
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("interactive terminal"));
        assert!(result.stdout.is_empty());
    }
    Ok(())
}
