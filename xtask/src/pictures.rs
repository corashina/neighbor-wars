//! Lets the game draw the pictures for its menus. A page of `wars_art_viewer` draws them in a browser
//! without a window and sends them here, and `xtask/avif` makes small files of them.

use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{Sender, channel},
    thread,
};

use crate::{Result, serve, web};

const PAGE: &str = "wars_art_viewer";
/// Browsers that draw side by side. Each needs about one core and 1 GB of memory.
const BROWSERS: usize = 3;

/// What a page says.
enum Word {
    Done,
    Failed(String),
}

/// Draws all pictures, or only those whose names contain one of the words in `only`.
pub fn take(root: &Path, only: Option<&str>) -> Result<()> {
    web::build(root, PAGE)?;
    let work = root.join("target/pictures");
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    let (page, raw) = (root.join("dist").join(PAGE), work.join("raw"));
    fs::create_dir_all(&raw)?;

    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let (says, hears) = channel();
    let keeps = raw.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (page, raw, says) = (page.clone(), keeps.clone(), says.clone());
            thread::spawn(move || {
                if let Err(error) = answer(&stream, &page, &raw, &says) {
                    eprintln!("a page hung up: {error}");
                }
            });
        }
    });

    let browser = browser()?;
    let only = only.map_or(String::new(), |only| format!("?only={only}"));
    let mut open = Vec::new();
    for part in 0..BROWSERS {
        let address = format!("http://127.0.0.1:{port}/pictures.html{only}#{part}/{BROWSERS}");
        open.push(start(
            &browser,
            &work.join(format!("browser-{part}")),
            &address,
        )?);
    }
    let mut end: Result<()> = Ok(());
    for _ in 0..BROWSERS {
        if let Word::Failed(error) = hears.recv()? {
            end = Err(error.into());
            break;
        }
    }
    for mut browser in open {
        // It may have closed by itself.
        let _ = browser.kill();
        browser.wait()?;
    }
    end?;

    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["run", "--release", "--locked", "--manifest-path"])
        .arg(root.join("xtask/avif/Cargo.toml"))
        .arg("--target-dir")
        .arg(root.join("target/avif"))
        .arg("--")
        .arg(&raw)
        .arg(root.join("crates/wars_app/web/pictures"))
        .status()?;
    if !status.success() {
        return Err("could not make small files of the pictures".into());
    }
    println!("Look at all of them before you commit them.");
    Ok(())
}

/// A browser of the Chrome family. `CHROME` names one that stands somewhere else.
fn browser() -> Result<PathBuf> {
    let known = [
        "/opt/pw-browsers/chromium",
        "/usr/bin/chromium",
        "/usr/bin/google-chrome",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    ];
    env::var_os("CHROME")
        .map(PathBuf::from)
        .or_else(|| known.map(PathBuf::from).into_iter().find(|p| p.exists()))
        .ok_or_else(|| "found no Chrome. Set CHROME to its path.".into())
}

fn start(browser: &Path, profile: &Path, address: &str) -> Result<Child> {
    let mut command = Command::new(browser);
    command
        .args([
            "--headless",
            "--no-first-run",
            // Every computer draws the same pixels without its graphics card.
            "--use-angle=swiftshader",
            "--enable-unsafe-swiftshader",
            "--remote-debugging-port=0",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(address)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // A container has only its root user, and Chrome refuses that one without this.
    if env::var_os("USER").is_none_or(|user| user == "root") && cfg!(target_os = "linux") {
        command.arg("--no-sandbox");
    }
    Ok(command.spawn()?)
}

/// Hands out the files of the page, and keeps the pictures that it sends.
fn answer(stream: &TcpStream, page: &Path, raw: &Path, says: &Sender<Word>) -> Result<()> {
    stream.set_nodelay(true)?;
    let mut reader = BufReader::new(stream);
    loop {
        let mut request = String::new();
        if reader.read_line(&mut request)? == 0 {
            return Ok(());
        }
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            let line = line.trim().to_ascii_lowercase();
            if line.is_empty() {
                break;
            }
            if let Some(value) = line.strip_prefix("content-length:") {
                length = value.trim().parse()?;
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;

        let (mut kind, mut reply) = ("text/plain", Some(Vec::new()));
        if let Some(sent) = request.strip_prefix("POST /") {
            match sent.split(' ').next().unwrap_or_default() {
                "done" => says.send(Word::Done)?,
                "failed" => says.send(Word::Failed(String::from_utf8_lossy(&body).into_owned()))?,
                name => {
                    let line = format!("GET /{name} ");
                    let file = serve::file_for(&line, raw).ok_or("a strange name")?;
                    fs::create_dir_all(file.parent().ok_or("a strange name")?)?;
                    fs::write(file, body)?;
                    println!("{name}");
                }
            }
        } else {
            let file = serve::file_for(&request, page);
            kind = file.as_deref().map_or(kind, serve::content_type);
            reply = file.and_then(|file| fs::read(file).ok());
        }
        let status = if reply.is_some() {
            "200 OK"
        } else {
            "404 Not Found"
        };
        let reply = reply.unwrap_or_default();
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n",
            reply.len()
        );
        (&*stream).write_all(&[head.as_bytes(), &reply].concat())?;
    }
}
