use crate::domain::{Execution, MAX_PILOT};
use chrono::Utc;
use keyring::Entry;
use rusqlite::{params, Connection};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Mutex};
use tokio::sync::Mutex as AsyncMutex;

const SERVICE: &str = "es.buscadorempresas.desktop";
const ACCOUNT: &str = "Brave Search";

pub struct Storage {
    db: Mutex<Connection>,
    pub active: AsyncMutex<()>,
}

#[derive(Serialize)]
pub struct Billing {
    pub confirmed: bool,
    pub remaining: u32,
    pub has_key: bool,
}

type StoreResult<T> = Result<T, String>;

fn db_error(error: rusqlite::Error) -> String {
    format!("No se pudo acceder al historial SQLite ({error}).")
}

fn fingerprint(key: &str) -> String {
    format!("{:x}", Sha256::digest(key.as_bytes()))
}

impl Storage {
    pub fn open(path: PathBuf) -> rusqlite::Result<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(std::time::Duration::from_secs(2))?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS executions (id TEXT PRIMARY KEY, started TEXT NOT NULL, snapshot TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS brave_budget (
               singleton INTEGER PRIMARY KEY CHECK(singleton=1), checked TEXT NOT NULL DEFAULT '',
               remaining INTEGER NOT NULL DEFAULT 0, pilot_used INTEGER NOT NULL DEFAULT 0
             );
             INSERT OR IGNORE INTO brave_budget(singleton) VALUES(1);",
        )?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let version: u32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version == 0 {
            tx.execute_batch(
                "ALTER TABLE brave_budget ADD COLUMN credential TEXT NOT NULL DEFAULT '';
                              PRAGMA user_version=1;",
            )?;
        }
        tx.commit()?;
        Ok(Self {
            db: Mutex::new(db),
            active: AsyncMutex::new(()),
        })
    }

    pub fn save(&self, run: &Execution) -> StoreResult<()> {
        let snapshot = serde_json::to_string(run).map_err(|error| error.to_string())?;
        let started = run
            .started
            .to_rfc3339_opts(chrono::SecondsFormat::Nanos, true);
        self.db
            .lock()
            .map_err(|_| "Historial no disponible.")?
            .execute(
                "INSERT INTO executions VALUES (?1,?2,?3)",
                params![run.id, started, snapshot],
            )
            .map_err(db_error)?;
        Ok(())
    }

    pub fn history(&self) -> StoreResult<Vec<Execution>> {
        let db = self.db.lock().map_err(|_| "Historial no disponible.")?;
        let mut statement = db
            .prepare("SELECT snapshot FROM executions ORDER BY started DESC, id DESC")
            .map_err(db_error)?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(db_error)?;
        rows.map(|row| {
            serde_json::from_str(&row.map_err(db_error)?)
                .map_err(|error| format!("Ejecución guardada ilegible ({error})."))
        })
        .collect()
    }

    fn entry() -> StoreResult<Entry> {
        Entry::new(SERVICE, ACCOUNT)
            .map_err(|_| "No se pudo abrir el almacén de credenciales de Windows.".into())
    }

    pub fn key(&self) -> StoreResult<Option<String>> {
        match Self::entry()?.get_password() {
            Ok(key) => Ok(Some(key)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err("No se pudo leer la credencial de Windows.".into()),
        }
    }

    pub fn billing_status(&self) -> StoreResult<Billing> {
        let today = Utc::now().date_naive().to_string();
        let key = self.key()?;
        let (checked, remaining, pilot_used, credential): (String, u32, u32, String) = self
            .db
            .lock()
            .map_err(|_| "Historial no disponible.")?
            .query_row(
                "SELECT checked, remaining, pilot_used, credential FROM brave_budget WHERE singleton=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(db_error)?;
        let confirmed = checked == today
            && key
                .as_deref()
                .is_some_and(|key| fingerprint(key) == credential);
        Ok(Billing {
            confirmed,
            remaining: if confirmed {
                remaining.min(MAX_PILOT.saturating_sub(pilot_used))
            } else {
                0
            },
            has_key: key.is_some(),
        })
    }

    pub fn configure(&self, key: &str, available: u32, confirmed: bool) -> StoreResult<Billing> {
        if available > 100_000 {
            return Err("El número de consultas confirmadas excede el valor permitido.".into());
        }
        let key = key.trim();
        if !key.is_empty() {
            if key.len() > 512 || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
                return Err("Formato de clave de Brave inválido.".into());
            }
            self.suspend_credit()?;
            Self::entry()?
                .set_password(key)
                .map_err(|_| "No se pudo guardar la credencial de Windows.")?;
        }
        let checked = if confirmed {
            Utc::now().date_naive().to_string()
        } else {
            String::new()
        };
        let current = self.key()?;
        let credential = current.as_deref().map(fingerprint).unwrap_or_default();
        self.db
            .lock()
            .map_err(|_| "Historial no disponible.")?
            .execute(
                "UPDATE brave_budget SET checked=?1, remaining=?2, credential=?3 WHERE singleton=1",
                params![checked, if confirmed { available } else { 0 }, credential],
            )
            .map_err(db_error)?;
        self.billing_status()
    }

    pub fn reserve_search(&self, key: &str) -> StoreResult<()> {
        let today = Utc::now().date_naive().to_string();
        let updated = self
            .db
            .lock()
            .map_err(|_| "Historial no disponible.")?
            .execute(
                "UPDATE brave_budget SET remaining=remaining-1, pilot_used=pilot_used+1
             WHERE singleton=1 AND checked=?1 AND remaining>0 AND pilot_used<?2 AND credential=?3",
                params![today, MAX_PILOT, fingerprint(key)],
            )
            .map_err(db_error)?;
        if updated == 0 {
            return Err("Crédito sin confirmar, agotado o límite del piloto alcanzado.".into());
        }
        Ok(())
    }

    pub fn suspend_credit(&self) -> StoreResult<()> {
        self.db
            .lock()
            .map_err(|_| "Historial no disponible.")?
            .execute(
                "UPDATE brave_budget SET checked='', remaining=0 WHERE singleton=1",
                [],
            )
            .map_err(db_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Limits, Query, Usage, MAX_SEARCHES, MAX_SECONDS};

    #[test]
    fn budget_reservations_survive_restart_and_cannot_exceed_pilot() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite3");
        let store = Storage::open(path.clone()).unwrap();
        let key = "fictitious-test";
        assert!(store.reserve_search(key).is_err());
        let today = Utc::now().date_naive().to_string();
        store
            .db
            .lock()
            .unwrap()
            .execute(
                "UPDATE brave_budget SET checked=?1,remaining=100,credential=?2",
                [today, fingerprint(key)],
            )
            .unwrap();
        assert!(store.reserve_search("another-test").is_err());
        for _ in 0..(MAX_PILOT - 1) {
            store.reserve_search(key).unwrap();
        }
        drop(store);
        let store = Storage::open(path).unwrap();
        store.reserve_search(key).unwrap();
        assert!(store.reserve_search(key).is_err());
        store.suspend_credit().unwrap();
        assert!(store.reserve_search(key).is_err());
    }

    #[test]
    fn sqlite_recovers_previous_execution_after_repeat_and_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite3");
        let store = Storage::open(path.clone()).unwrap();
        let started = Utc::now();
        let mut run = Execution {
            id: "first".into(),
            started,
            ended: started,
            elapsed: 0,
            query: Query {
                segment: "constructoras-edificios".into(),
                province: "28".into(),
                municipality: "".into(),
                goal: 10,
                mode: "demo".into(),
                scenario: "vacio".into(),
            },
            reason: "Sin resultados".into(),
            stop: "escasez".into(),
            issues: vec![],
            discovery: None,
            rows: vec![],
            raw: 0,
            limits: Limits {
                seconds: MAX_SECONDS,
                searches: MAX_SEARCHES,
                pilot: MAX_PILOT,
            },
            usage: Usage {
                currency: "EUR".into(),
                ..Usage::default()
            },
        };
        store.save(&run).unwrap();
        run.id = "retry".into();
        run.started += chrono::Duration::seconds(1);
        run.ended = run.started;
        store.save(&run).unwrap();
        drop(store);
        let entries = Storage::open(path).unwrap().history().unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>(),
            ["retry", "first"]
        );
        assert_eq!(entries[1].query.province, "28");
        assert_eq!(entries[1].reason, "Sin resultados");
    }
}
