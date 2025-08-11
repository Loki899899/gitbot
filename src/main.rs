use std::{
    io::{prelude::*, BufReader},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {

    // # SOLUTION 4
    // stream.set_nodelay(true).unwrap();

    let mut buffer = [0u8; 8192];
    let size = stream.read(&mut buffer).unwrap();
    let request = &buffer[..size];

    // Find end of headers
    if let Some(pos) = request.windows(4).position(|w| w == b"\r\n\r\n") {
        let headers = &request[..pos];
        let body_start = pos + 4;

        // Get first line (request line)
        if let Some(line_end) = headers
            .windows(2)
            .position(|w| w == b"\r\n")
        {
            let first_line = &headers[..line_end];
            if let Ok(line_str) = std::str::from_utf8(first_line) {
                let mut parts = line_str.split_whitespace();
                let method = parts.next().unwrap_or("");
                let path = parts.next().unwrap_or("");
                println!("Method: {}, Path: {}", method, path);

                    
                let (status_line, contents) = if path == "/git-webhook/" {
                    ("HTTP/1.1 200 Ok", r#"{"message":"Done"}"#)
                } else {
                    ("HTTP/1.1 404 NOT FOUND", "")
                };
                
                let length = contents.len();
                
                let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
                stream.write_all(response.as_bytes()).unwrap();
            }
        }

        // Copy initial body data
        let mut body = Vec::new();
        body.extend_from_slice(&request[body_start..]);

        // Try to get Content-Length
        let content_length = String::from_utf8_lossy(headers)
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with("content-length"))
            .and_then(|line| line.split(':').nth(1))
            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
            .unwrap_or(0);

        // Read remaining body if needed
        if body.len() < content_length {
            let remaining = content_length - body.len();
            let mut rest = vec![0u8; remaining];
            stream.read_exact(&mut rest).unwrap();
            body.extend_from_slice(&rest);
        }

        println!("Headers:\n{}", String::from_utf8_lossy(headers));
        println!("Body:\n{}", String::from_utf8_lossy(&body));
       
    }
    
    stream
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK")
        .unwrap();
    
}