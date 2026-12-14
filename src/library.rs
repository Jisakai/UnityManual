use flate2::read::ZlibDecoder;
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;
use std::io::Read;
use std::path::Path;

pub const HOME: &str = "Manual/UnityManual";
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Edition {
    pub name: &'static str,
    pub series: &'static str,
    pub mb: u32,
    pub id: u32,
}
impl Edition {
    pub fn filename(self) -> String {
        format!("Manual-{}.db", self.name)
    }
    pub fn config(self) -> String {
        format!("reader-{}.json", self.id)
    }
    pub fn title(self) -> String {
        format!("Unity {}  |  Manual", self.name)
    }
}
pub const EDITIONS: &[Edition] = &[
    Edition {
        name: "6.7",
        series: "6000.7",
        mb: 596,
        id: 67,
    },
    Edition {
        name: "6.6",
        series: "6000.6",
        mb: 540,
        id: 66,
    },
    Edition {
        name: "6.5",
        series: "6000.5",
        mb: 507,
        id: 65,
    },
    Edition {
        name: "6.3",
        series: "6000.3",
        mb: 474,
        id: 63,
    },
    Edition {
        name: "6.0",
        series: "6000.0",
        mb: 392,
        id: 60,
    },
    Edition {
        name: "2022.3",
        series: "2022.3",
        mb: 347,
        id: 20223,
    },
];
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub type Span = (String, u8, String);

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Block {
    pub kind: String,
    pub runs: Vec<Span>,
    pub text: String,
    pub lang: String,
    pub rows: Vec<Vec<Vec<Span>>>,
    pub header: bool,
    pub level: usize,
    pub src: String,
    pub target: String,
    pub anchors: Vec<String>,
}

pub struct Page {
    pub path: String,
    pub title: String,
    pub blocks: Vec<Block>,
}
pub struct Library(pub Connection, pub Edition);
impl Library {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let db = Connection::open_with_flags(
            path.as_ref(),
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        db.execute_batch(
            "PRAGMA query_only=ON; PRAGMA cache_size=-768; PRAGMA mmap_size=0; PRAGMA trusted_schema=OFF;",
        )?;
        let version: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let edition = EDITIONS
            .iter()
            .copied()
            .find(|v| v.id == version)
            .ok_or("Unsupported manual database. Import a supported Unity version.")?;
        if path.as_ref().file_name() != Some(std::ffi::OsStr::new(&edition.filename())) {
            return Err(format!(
                "This is Unity {}. Rename the database to {}.",
                edition.name,
                edition.filename()
            )
            .into());
        }
        Ok(Self(db, edition))
    }
    pub fn page(&self, path: &str) -> Result<Page> {
        let (canonical, title, blob): (String, String, Vec<u8>) = self
            .0
            .prepare_cached("SELECT path,title,body FROM pages WHERE path=?1 COLLATE NOCASE")?
            .query_row([path], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let mut json = Vec::with_capacity(blob.len() * 3);
        ZlibDecoder::new(&blob[..])
            .take(8 * 1024 * 1024)
            .read_to_end(&mut json)?;
        Ok(Page {
            path: canonical,
            title,
            blocks: serde_json::from_slice(&json)?,
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
pub struct Entry {
    pub path: String,
    pub title: String,
    pub depth: usize,
}
impl Entry {
    pub fn is_api(&self) -> bool {
        self.path.starts_with("ScriptReference/")
    }
}
impl Library {
    pub fn contents(&self) -> Result<Vec<Entry>> {
        let mut stmt = self
            .0
            .prepare("SELECT path,title,depth FROM toc ORDER BY rowid")?;
        let rows = stmt.query_map([], |r| {
            Ok(Entry {
                path: r.get(0)?,
                title: r.get(1)?,
                depth: r.get::<_, u32>(2)? as usize,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    pub fn image(&self, path: &str) -> Result<Vec<u8>> {
        Ok(self
            .0
            .prepare_cached("SELECT data FROM media WHERE path=?")?
            .query_row([path], |r| r.get(0))?)
    }
    pub fn dimensions(&self, path: &str) -> Result<(u32, u32)> {
        Ok(self
            .0
            .prepare_cached("SELECT w,h FROM media WHERE path=?")?
            .query_row([path], |r| Ok((r.get(0)?, r.get(1)?)))?)
    }
    pub fn search(&self, query: &str, scope: u8) -> Result<Vec<Entry>> {
        // Escape FTS syntax: punctuation in a C# signature is not an operator.
        let tokens: Vec<_> = query
            .split(|ch: char| !ch.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .take(12)
            .collect();
        if tokens.is_empty() {
            return Ok(vec![]);
        }
        let mut expr = tokens
            .iter()
            .map(|s| format!(r#""{s}""#))
            .collect::<Vec<_>>()
            .join(" AND ");
        if tokens.last().is_some_and(|s| s.len() >= 2) {
            expr.push('*')
        }
        if tokens.len() == 1 && tokens[0].len() < 3 {
            expr = format!("title : {expr}")
        }
        let mut stmt=self.0.prepare_cached("SELECT p.path,p.title FROM search JOIN pages p ON p.id=search.rowid
            WHERE search MATCH ?1 AND (?2=0 OR (?2=1 AND p.path GLOB 'Manual/*') OR (?2=2 AND p.path GLOB 'ScriptReference/*'))
            ORDER BY (rtrim(p.title,'()')=?3 COLLATE NOCASE) DESC, (p.title LIKE ?4) DESC,
            bm25(search,16.0,1.0) * CASE WHEN p.path GLOB 'Manual/*' THEN 1.4 ELSE 1 END LIMIT 100")?;
        let lookup = query.trim().trim_end_matches(['(', ')']);
        let rows = stmt.query_map(
            rusqlite::params![expr, scope, lookup, format!("{lookup}%")],
            |r| {
                Ok(Entry {
                    path: r.get(0)?,
                    title: r.get(1)?,
                    depth: 0,
                })
            },
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}
