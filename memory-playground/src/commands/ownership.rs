pub fn run() {
    println!("\n=== RUST OWNERSHIP PLAYGROUND ===\n");
    
    let device_name = String::from("LYD smart Inverter");
    println!("original device name: {}", device_name);

    let transferred_name = device_name;
    println!("Transferred device name: {transferred_name});

    println!("{}", device_name);
    println!("\nOwnership demonstration completed.");
}
