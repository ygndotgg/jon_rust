use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]

enum Gender {
    Male,
    Female,
}

#[derive(Deserialize, Serialize)]
struct Fans {
    name: String,
    age: usize,
    gender: Gender,
}

#[derive(Deserialize, Serialize)]
enum Ballaya {
    Login { user_id: u64 },
    Logout { user_id: u64 },
}

#[derive(Serialize, Deserialize)]
struct BallayaBabu {
    account: Ballaya,
    #[serde(flatten)]
    fans: Fans,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
#[serde(default)]
struct Config {
    kk: u32,
    retries: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "DateTime<Utc>")]
struct dtdc {
    #[serde(getter = "DateTime::to_rfc3339")]
    value: String,
}

impl From<dtdc> for DateTime<Utc> {
    fn from(value: dtdc) -> Self {
        DateTime::parse_from_rfc3339(&value.value)
            .unwrap()
            .with_timezone(&Utc)
    }
}
struct UserProfile {
    name: String,
    login: DateTime<Utc>,
    logout: DateTime<Utc>,
    subscribers_count: usize,
}

struct UserWire {
    name: String,
    login: DateTime<Utc>,
    logout: DateTime<Utc>,
    subscribers_count: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self { kk: 0, retries: 0 }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct UserId(u32);

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct Amount(u32);

fn charge(user_id: u32, amount: u32, hs: &mut HashMap<u32, u32>) {
    *hs.entry(user_id).or_insert(0) += amount;
}

// impl Serialize for Foo {
//     fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
//     where
//         S: serde::Serializer,
//     {
//         let mut s = serializer.serialize_struct("Foo", 2)?;
//         s.serialize_field("a", &self.id)?;
//         s.serialize_field("b", &self.name)?;
//         s.end()
//     }
// }

fn main() {
    let mut hs = HashMap::new();
    charge(19, 1000, &mut hs);
    // let k = Config { kk: 3, retries: 10 };
    // let pk = Ballaya::Login { user_id: (32) };
    // let mut dpk = serde_json::to_string(&pk).unwrap();
    // dpk = dpk.replace("32", "-32");
    // let dk: Ballaya = serde_json::from_str(&dpk).unwrap();

    // let mut ds = serde_json::to_string(&k).unwrap();
    // ds = ds.replace("retries", "retry");
    // let sd: Config = serde_json::from_str(&ds).unwrap();
    // println!("{:?}", sd);
}
