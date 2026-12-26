type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[test]
fn simple_stdout_stderr() -> Result {
    let l = raalog::init()?;

    l.set_stdout_mode();
    log::info!("mini info");

    l.set_stderr_mode();
    log::info!("mini info");
    log::info!("");
    log::info!("mini\ninfo");
    log::error!("mini\ninfo\nrmation!");

    l.set_silent_mode();
    log::error!("mini info");

    Ok(())
}
