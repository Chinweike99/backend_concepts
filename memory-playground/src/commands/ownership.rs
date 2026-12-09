pub fn run () {
    println!("\n==================================");
    println!("       OWNERSHIP PLAYGROUND");
    println!("==================================\n");

    ownership_transfer();
    ownership_with_functions();
    returning_ownership();

    copy_vs_move();

    println!("\n==================================");
    println!("    OWNERSHIP DEMONSTRATION END");
    println!("==================================\n");
}

fn ownership_transfer() {
    println!("--- 1. OWNERSHIP TRANSFER ---");
    let device_name = String::from("LYD Smart Inverter");
    println!("Original owner: {}", device_name);
    let transferred_name = device_name;
    println!("New owner: {}", transferred_name);
    println!();
}

// Demonstrate onwership transfer into functions
fn ownership_with_functions() {
    println!("--- 2. OWNERSHIP WITH FUNCTIONS ---");

    let device_name = String::from("LYD Energy System");
    println!("Before function call: {}", device_name);

    display_device_name(device_name);

    println!();

}


fn display_device_name(name: String) {
    println!("insde function: {}", name);
}

// 3. Demonstrating how functions can return ownership
fn returning_ownership() {
    println!("--- 3. RETURNING OWNERSHIP ---");
    let device_name = create_device_name();
    println!("Returned device name: {}", device_name);
    println!();
}


fn create_device_name() -> String {
    let name = String::from("LYD Hybrid Inverter");

    name
}


// 4. Demonstrating Copy vs Move
fn copy_vs_move() {
    println!("--- 4. COPY VS MOVE ---");

    // Integer implements Copy.
    let battery_percentage = 85;

    let copied_percentage = battery_percentage;

    println!("Original percentage: {}", battery_percentage);
    println!("Copied percentage: {}", copied_percentage);

    // String does not implement Copy.
    let device_name = String::from("LYD Battery");

    let moved_device_name = device_name;

    println!("New String owner: {}", moved_device_name);

    // The original String variable is no longer valid.
    // println!("{}", device_name);

    println!();
}
