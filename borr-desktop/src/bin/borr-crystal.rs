use std::env;
use std::fs;
use std::process::ExitCode;

use borr::crystal;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() != 4 || args[2] != "--out" {
        return Err("borr-crystal write <архив.borr> --out <карта>\nborr-crystal read <карта> --out <архив.borr>".into());
    }
    match args[0].as_str() {
        "write" => {
            let archive = fs::read(&args[1]).map_err(|err| err.to_string())?;
            let map = crystal::encode(&archive);
            let text = crystal::write_map(&map);
            fs::write(&args[3], text).map_err(|err| err.to_string())?;
            println!("точек: {}", map.spots.len());
            println!("архив: {} байт", map.payload_len);
            Ok(())
        }
        "read" => {
            let text = fs::read_to_string(&args[1]).map_err(|err| err.to_string())?;
            let map = crystal::read_map(&text).ok_or("карта кристалла не читается")?;
            let archive = crystal::decode(&map).ok_or("байты из карты не собрались")?;
            fs::write(&args[3], archive).map_err(|err| err.to_string())?;
            Ok(())
        }
        _ => Err("нужна команда write или read".into()),
    }
}
