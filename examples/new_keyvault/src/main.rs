use std::path::Path;

use bonanca::keyvault::KeyVault;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // make a new keyvault
    let (kv, mnemonic) = KeyVault::new("english", &args[1]).expect("failed to make new keyvault");

    // print mneomonic (This is not safe but done here for example)
    println!("{}", mnemonic.as_str());

    // write keyvault to file
    let fname = Path::new(&args[2]);
    kv.write(fname).expect("failed to write keyvault to file");
}
