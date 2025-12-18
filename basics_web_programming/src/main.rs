// =====================
// Basics of Web Programming
// =====================

// ================================
// TCP Server that listens for incoming connections and prints HTTP requests
// And 
// Writing Responses 
// ================================



use std::net::{TcpListener, TcpStream};
use std::io::{BufReader, BufRead, Write};
use std::io::prelude::*;
use std::fs;
use std::os::linux::raw::stat;



fn main() {
   let listener = TcpListener::bind("127.0.0.1:8000").unwrap();
    println!("Server running on http:// {:?}", listener.local_addr().unwrap()); 


    let stream = listener.accept();
//     // println!("The stream is: {:?} \n the Socket is : {:?}", stream.as_ref().unwrap().0, stream.as_ref().unwrap().1);

//     for i in 0..10 {
//         match listener.accept() {
//             Ok((socket, addr)) => {
//                 println!("The Client Info: {:?} ", addr);
//             }            Err(e) => {
//                 println!("Couldn't get Client connection: {:?}", e);
//         }
//     }
// }

    for stream in listener.incoming() {

        let stream = stream.unwrap();
       
        handle_connection(stream);
    }
}

fn handle_connection (mut stream: TcpStream) {
   let mut buf_reader = BufReader::new(&mut stream);

//    let http_request: Vec<_> = buf_reader.by_ref().lines()
//        .map(|result| result.unwrap())
//        .take_while(|lines| !lines.is_empty())
//        .collect::<Vec<String>>();
//     println!("Request: {:#?}",http_request);

    /*
        Response syntax
        HTTP-version Status-Code Reason-Phrase CRLF
        headers CRLF
        message-body

        example:
        HTTP/1.1 200 OK\r\n\r\n
     */

    // let response = "HTTP/1.1 200 OK\r\n\r\n";
    // stream.write(response.as_bytes()).unwrap();
    // stream.flush().unwrap();


    // let status_line = "HTTP/1.1 200 OK\r\n";
    // let contents = fs::read_to_string("index.html").unwrap();
    // let length = contents.len();

    // let response = format!(
    //     "{}Contents-Length: {}\r\n\r\n{}",
    //     status_line, length, contents
    // );
    // stream.write_all(response.as_bytes()).unwrap();
    // stream.flush().unwrap();


    let  request_line = buf_reader.by_ref().lines().next();
    let (status_line, filename) = match request_line.unwrap().unwrap().as_str() {

        "GET / HTTP/1.1" =>  (Some("HTTP/1.1 200 OK\r\n"), Some("index.html")),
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