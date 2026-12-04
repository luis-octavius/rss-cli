use std::{io::ErrorKind::ConnectionReset, path::Path};

use rusqlite::Connection;

use crate::rss::RssFeed;


fn add_feeds_table(conn: &Connection) {
    match conn.execute(
        "CREATE TABLE IF NOT EXISTS feeds (
    id uuid primary key,
    name text,
    url text
 );",
        [],
    ) {
        Ok(updated) => println!("success on creating table feeds, {}", updated),
        Err(e) => eprintln!("error on creating table feeds: {}", e),
    }
}

fn add_feed(conn: &Connection, feed: &RssFeed) {
    match conn.execute("INSERT INTO feeds VALUES ( ?1, ?2 )", [&feed.name, &feed.url]) {
        Ok(updated) => println!("feeds updated: {}", updated),
        Err(e) => {
            eprintln!("error on inserting feed: {}", e)
        }
    }
}

fn init_database() -> Result<Connection, Err> {
    let db_path = Path::new("~/.config/rss-reader/rss.db");

    let conn = Connection::open(db_path);

    match conn {
        Ok => conn,
        Err(e) => eprintln!("error opening database: {}", e),
    }
}
