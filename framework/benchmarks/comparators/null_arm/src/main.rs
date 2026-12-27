//! The null arm: the floor the generator and operating system impose with no framework in the
//! path.
//!
//! It is deliberately not a competitor. A blocking accept loop per worker and one OS thread per
//! connection answer a fixed response; the figure it produces is "what this box costs before any
//! framework work", so a framework row can be read as work above that floor rather than as an
//! absolute number. Its memory number is dominated by thread stacks and is not comparable to an
//! event-loop server's — the README says so.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

const RESPONSE: &[u8] =
    b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 20\r\n\r\n{\"status\":\"healthy\"}";

fn workers() -> usize {
    std::env::var("AETHER_WORKERS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|count| *count > 0)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|count| count.get())
                .unwrap_or(1)
        })
}

/// One keep-alive connection: read request heads until the peer closes, answer each with the same
/// fixed response. A read error just ends this connection.
fn serve(mut stream: TcpStream) {
    let _ = stream.set_nodelay(true);
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    loop {
        let mut head_bytes = 0usize;
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => return,
                Ok(read) => {
                    head_bytes += read;
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    if head_bytes > 64 * 1024 {
                        return;
                    }
                }
                Err(_) => return,
            }
        }
        if stream.write_all(RESPONSE).is_err() {
            return;
        }
        let _ = stream.flush();
    }
}

fn main() {
    let port: u16 = std::env::var("AETHER_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let workers = workers();
    let listener = Arc::new(TcpListener::bind(("0.0.0.0", port)).expect("bind null arm"));
    println!("http://0.0.0.0:{port}");
    println!(
        "Workers     : {workers} (configured; blocking accept loops, one thread per connection)"
    );

    let mut acceptors = Vec::with_capacity(workers);
    for _ in 0..workers {
        let listener = Arc::clone(&listener);
        acceptors.push(std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                std::thread::spawn(move || serve(stream));
            }
        }));
    }
    for acceptor in acceptors {
        let _ = acceptor.join();
    }
}
