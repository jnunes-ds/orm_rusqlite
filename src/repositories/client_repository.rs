use rusqlite::{params, Connection, Error};
use crate::models::client::Client;

pub fn create(cnn: &mut Connection, name_str: &str, phone_str: &str) -> Result<(), Error> {
    cnn.execute(
        "INSERT INTO clients (name, phone) VALUES (?1, ?2)",
        (&name_str, &phone_str)
    )?;
    Ok(())
}

pub fn list(cnn: &mut Connection) -> Result<Vec<Client>, Error> {
    let mut stmt = cnn.prepare("SELECT id, name, phone FROM clients")?;
    let clients_iter = stmt.query_map(params![], |row| {
        Ok(Client {
            id: row.get(0)?,
            name: row.get(1)?,
            phone: row.get(2)?,
        })
    })?;
    
    clients_iter.collect()
}

pub fn update(cnn: &mut Connection, client_id: i32, new_name: &str, new_phone: &str) -> Result<(), Error> {
    cnn.execute(
        "UPDATE clients SET name = ?1, phone = ?2 WHERE id = ?3",
        params![new_name, new_phone, client_id]
    )?;
    Ok(())
}

pub fn delete(cnn: &mut Connection, client_id: i32) -> Result<(), Error> {
    cnn.execute(
        "DELETE FROM clients WHERE id = ?1",
        params![client_id]
    )?;
    Ok(())
}