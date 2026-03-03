use anyhow::{Context, bail};
use chrono::{TimeZone, Utc};
use chrono_tz::America::New_York;
use std::{fmt::Display, path::PathBuf, str::FromStr};

const DATE_FORMAT: &str = "%x %I:%M%p";
const SEPARATOR: &str = " || ";

pub fn store_location() -> PathBuf {
    let mut p = std::env::home_dir().expect("Unable to locate home dir");
    p.push("Desktop");
    p.push("bean_journal");
    if !p.exists() {
        std::fs::create_dir_all(p.clone())
            .expect("Unable to create store on $HOME/Desktop/bean_journal");
    }
    p
}

pub struct Category(String);

impl Default for Category {
    fn default() -> Self {
        Self("all".to_string())
    }
}

impl TryFrom<PathBuf> for Category {
    type Error = anyhow::Error;
    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        if let Some(file_stem) = value.file_stem() {
            Ok(Self(format!("{}", file_stem.display())))
        } else {
            bail!(
                "Could not identify Category from file path: {:?}",
                value.display()
            )
        }
    }
}

impl Category {
    pub fn new(category: String) -> Self {
        Self(category)
    }
    pub fn name(&self) -> &String {
        &self.0
    }
    /// The full path where this category data is stored
    pub fn full_path(&self) -> PathBuf {
        let mut file_name = PathBuf::new();
        file_name.push(self.0.clone());
        file_name.set_extension("txt");
        let p = store_location();
        p.join(file_name)
    }
}

pub struct DataRow {
    dt: chrono::DateTime<chrono_tz::Tz>,
    message: String,
}

impl Display for DataRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}{}",
            self.dt.format(DATE_FORMAT),
            SEPARATOR,
            self.message
        )
    }
}

impl FromStr for DataRow {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (dt_part, message) = s
            .split_once(SEPARATOR)
            .with_context(|| "missing separator")?;
        let naive = chrono::NaiveDateTime::parse_from_str(dt_part, DATE_FORMAT)?;
        let dt = New_York
            .from_local_datetime(&naive)
            .single()
            .context("ambiguous or invalid local time")?;
        Ok(DataRow {
            dt,
            message: message.to_string(),
        })
    }
}

impl DataRow {
    pub fn new(message: String) -> Self {
        Self {
            dt: Utc::now().with_timezone(&New_York),
            message,
        }
    }
}
