use std::env;
use std::net::UdpSocket;

use tezcore::Packet;

const HELP_MSG: &str = r#"
tezcore connect <addr> - sends one datagram with no delivery check
tezcore listen <addr> - listens on given addr
"#;

fn connect(addr: &str) -> color_eyre::Result<()> {
    let sock = UdpSocket::bind("127.0.0.1:0")?;
    sock.connect(addr)?;
    sock.send(
        &Packet::Data {
            seq: 0,
            payload: vec![1, 2, 3],
        }
        .encode()?,
    )?;
    Ok(())
}

fn run() -> color_eyre::Result<()> {
    let args_raw: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args_raw.iter().map(|arg| arg.as_str()).collect();

    match args.as_slice() {
        &["--help"] | &["-h"] => println!("{HELP_MSG}"),
        &["connect", addr] => {
            connect(addr)?;
        }
        &["listen", addr] => {
            let sock = UdpSocket::bind(addr)?;
            let mut buf = [0u8; 65_536];

            loop {
                let (amt, src) = sock.recv_from(&mut buf)?;
                let bytes = &buf[..amt];
                let packet = match Packet::decode(bytes) {
                    Ok(packet) => packet,
                    Err(err) => {
                        println!("Dropping packet due to error: {err}");
                        continue;
                    }
                };
                println!("New packet arrived from {src}:");
                println!("{packet:?}");
            }
        }
        _ => println!("{HELP_MSG}"),
    };
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("tezcore: {err}");
        std::process::exit(1);
    }
}
