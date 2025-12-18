// ================================
// multiple_request_using_thread
// ================================




use std::net::{TcpListener, TcpStream};
use std::io::{BufReader, BufRead, Write};
use std::io::prelude::*;
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;


fn main() {
     let listener = TcpListener::bind("127.0.0.1:8000").unwrap();
    println!("Server running on http:// {:?}", listener.local_addr().unwrap()); 

    let mut active_requests = Arc::new(Mutex::new(0));


    let stream = listener.accept();

     for stream in listener.incoming() {
        let active_requests = Arc::clone(&active_requests);

        let stream = stream.unwrap();
       thread::spawn(move || {
        {
        let mut connections = active_requests.lock().unwrap();
        *connections += 1;
         if *connections >= 3{
            thread::sleep(Duration::from_secs(2));
        }
        }
           handle_connection(stream);

           {
            let mut connections = active_requests.lock().unwrap();
            *connections -= 1;


           }
       });
    }
}

fn handle_connection (mut stream: TcpStream) {
   let mut buf_reader = BufReader::new(&mut stream);


    let  request_line = buf_reader.by_ref().lines().next();
    let (status_line, filename) = match request_line.unwrap().unwrap().as_str() {

        "GET / HTTP/1.1" => {thread::sleep(Duration::from_secs(10));
            (Some("HTTP/1.1 200 OK\r\n"), Some("index.html"))
        
        },

        "GET /page1 HTTP/1.1" => (Some("HTTP/1.1 200 OK\r\n"), Some("page1.html")),
        
        "GET /page2 HTTP/1.1" => (Some("HTTP/1.1 200 OK\r\n"), Some("page2.html")),
        _ => (Some("HTTP/1.1 404 NOT FOUND\r\n"), Some("404.html")),
    };



    let contents = fs::read_to_string(filename.unwrap()).unwrap();
    let response = format!(
        "{}Contents-Length: {}\r\n\r\n{}",
        status_line.unwrap(),
        contents.len(),
        contents
    );
    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}