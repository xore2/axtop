use crate::therms::{Temps, therm_col};

mod therms;

fn main() {
    
    let temp: Temps = therm_col();
    println!("Cpu: {}, Gpu: {}", temp.cpu, temp.gpu)
}
