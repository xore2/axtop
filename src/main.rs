use crate::therms::{Temps, therm_col};
use std::time::Duration;
use std::thread::sleep;

mod therms;

fn main() {

    let reset_time = Duration::new(5 , 0);
    loop {

    let temp: Temps = therm_col();
    
    let exit = temp.exit_code;

    if exit == 0 {
            continue;
        } else if exit == 1 {
            // TODO: add proper err msgs 
            println!("Error occured while ");
            std::process::exit(1);
        } else if exit == 2 {
            println!("Error occured while ");
            std::process::exit(1);
        }

    println!("Cpu: {}, Gpu: {}", temp.cpu, temp.gpu);
    sleep(reset_time); 

    }
}
