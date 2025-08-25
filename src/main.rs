
#[allow(unused_imports)]
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::io::{BufRead, BufReader};

fn main() {

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    let response = b"HTTP/1.1 200 OK\r\n\r\n";

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("Stream: {}", _stream.peer_addr().unwrap());
                println!("accepted new connection");
                _stream.write_all(response).unwrap();
                handle_client(_stream);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream) {
    let reader = BufReader::new(&stream);
    if let Ok(request) = reader.lines().next().unwrap() {
        println!("Request: {}", request);
        
        let status_line = match &request[..] {
            "GET / HTTP/1.1" => "HTTP/1.1 200 OK\r\n\r\n",
            _ => "HTTP/1.1 404 Not Found\r\n\r\n",
        };
        
        let response = format!("{}\r\n\r\n", status_line);
        stream.write_all(response.as_bytes()).unwrap();
    } else {
        eprintln!("Could not get request")
    }
}
