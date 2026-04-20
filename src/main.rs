use std::{
    fs,
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};
use hello::ThreadPool; // Sesuaikan 'hello' dengan nama package kamu

fn main() {
    let addr = "127.0.0.1:7878";
    let listener = TcpListener::bind(addr).expect("Could not bind to port");

    let pool = ThreadPool::build(4).unwrap_or_else(|err| {
        eprintln!("Initialization error: {err}");
        std::process::exit(1);
    });

    println!("Server listening on http://{}", addr);

    for stream in listener.incoming() {
        let stream = stream.expect("Failed to establish connection");

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&mut stream);
    let request_line = match buf_reader.lines().next() {
        Some(Ok(line)) => line,
        _ => return,
    };

    let (status_line, filename) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5)); // Sesuaikan durasi
            ("HTTP/1.1 200 OK", "hello.html")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "404.html"),
    };

    send_response(stream, status_line, filename);
}

fn send_response(mut stream: TcpStream, status: &str, file: &str) {
    let contents = fs::read_to_string(file).expect("Resource file not found");
    let length = contents.len();

    let response = format!(
        "{status}\r\nContent-Length: {length}\r\n\r\n{contents}"
    );

    stream.write_all(response.as_bytes()).unwrap();
}