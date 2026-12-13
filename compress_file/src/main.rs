extern crate flate2;

use flate2::write::GzEncoder; // This is for gzip format of the file
use flate2::Compression; // It will decide the level of compression of the file which is already in default level
use std::env::args; // It will only accept three file and for the first input which is the arg(0) it will be the program that we will execute
use std::fs::File; // File is used for creating file
use std::io::copy; // It will copy the no. of bytes and it will give the bytes to the encoder which will further compress the no. of bytes
use std::io::BufReader; // Used for reading the input
use std::time::Instant;

fn main() {
    if args().len() != 3 {
        eprintln!("Usage: `source` `target`"); // The arg will consist of three things the file u gave to this software and the file it will give u in a compressed version and the Usage of it.
        return;
    }
    let mut input = BufReader::new(File::open(args().nth(1).unwrap()).unwrap());
    //This is the input or the source file u will give to the Compressor
    let ouput = File::create(args().nth(2).unwrap()).unwrap();
    let mut encoder = GzEncoder::new(ouput, Compression::default());
    let start = Instant::now();
    copy(&mut input, &mut encoder).unwrap();
    let output = encoder.finish().unwrap();
    println!(
        "Source len: {:?}",
        input.get_ref().metadata().unwrap().len()
    );
    println!("Target len:{:?}", output.metadata().unwrap().len());
    println!("Elapsed: {:?}", start.elapsed());
}
