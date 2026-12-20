fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("нужны аргументы: borr-unpack <файл.borr> --key <пароль>");
        return std::process::ExitCode::from(2);
    }
    borr::unpack_cli(&args)
}
