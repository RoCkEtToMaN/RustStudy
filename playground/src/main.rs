fn main() {

    println!("Primo applicativo studio Rust\n\n");
    let x = 5;
    println!("Il valore di x è: {}", x);   
    let result = add_five(x);
    println!("Il risultato è: {}", result);
}

fn add_five(num: u32) -> u32 {
   num + 5
}
