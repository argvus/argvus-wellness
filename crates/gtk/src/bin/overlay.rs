//! `argvus-wellness-overlay`: shows the reminder or break of the service.

fn main() -> std::process::ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  argvus_wellness_gtk::run_overlay()
}
