mod capture;
mod model;
use capture::offline::read_pcap;

fn main() -> Result<(), pcap::Error> {
    //println!("Hello, world!");
    read_pcap("fixtures/test.pcap")?;
    Ok(())
}
