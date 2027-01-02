//! Saved passwords and the backup file. Nothing here touches macOS, so all of
//! it is tested. `mac/extras.rs` keeps the keys in the Mac's Keychain.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};

pub type Key = [u8; 32];

pub fn random<const N: usize>() -> Option<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).ok()?;
    Some(b)
}

/// nonce + encrypted data. `label` must be the same again when opening.
fn seal(key: &Key, label: &[u8], plain: &[u8]) -> Option<Vec<u8>> {
    let nonce = random::<24>()?;
    let sealed = XChaCha20Poly1305::new(key.into())
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: plain, aad: label })
        .ok()?;
    Some([&nonce[..], &sealed].concat())
}

fn open(key: &Key, label: &[u8], data: &[u8]) -> Option<Vec<u8>> {
    let (nonce, sealed) = data.split_at_checked(24)?;
    XChaCha20Poly1305::new(key.into())
        .decrypt(XNonce::from_slice(nonce), Payload { msg: sealed, aad: label })
        .ok()
}

// ---------------------------------------------------------------- passwords

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Login {
    pub id: u64,
    /// The exact host, such as "accounts.example.com". Always https.
    pub host: String,
    pub user: String,
    pub password: String,
    pub time: u64,
}

// So that a password can never end up in a log by accident.
impl std::fmt::Debug for Login {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Login({})", self.host)
    }
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Vault {
    pub logins: Vec<Login>,
    /// Sites where you chose "Never".
    pub never: Vec<String>,
}

pub enum Change {
    New,
    Update,
    Same,
}

const VAULT: &[u8] = b"peak-vault-1";

impl Vault {
    pub fn seal(&self, key: &Key) -> Option<Vec<u8>> {
        seal(key, VAULT, &serde_json::to_vec(self).ok()?)
    }
    pub fn open(key: &Key, data: &[u8]) -> Option<Vault> {
        serde_json::from_slice(&open(key, VAULT, data)?).ok()
    }
    pub fn of(&self, host: &str) -> Vec<&Login> {
        self.logins.iter().filter(|l| l.host == host).collect()
    }
    pub fn compare(&self, host: &str, user: &str, password: &str) -> Change {
        match self.logins.iter().find(|l| l.host == host && l.user == user) {
            None => Change::New,
            Some(l) if l.password == password => Change::Same,
            Some(_) => Change::Update,
        }
    }
    pub fn put(&mut self, host: &str, user: &str, password: &str, time: u64) {
        if let Some(l) = self.logins.iter_mut().find(|l| l.host == host && l.user == user) {
            l.password = password.into();
            l.time = time;
            return;
        }
        let id = self.logins.iter().map(|l| l.id).max().unwrap_or(0) + 1;
        self.logins.push(Login { id, host: host.into(), user: user.into(), password: password.into(), time });
    }
    /// Adds what is missing and keeps the newer of two.
    pub fn merge(&mut self, other: Vault) -> usize {
        let mut n = 0;
        for l in other.logins {
            let mine = self.logins.iter().find(|m| m.host == l.host && m.user == l.user);
            if mine.is_none_or(|m| m.time < l.time && m.password != l.password) {
                self.put(&l.host, &l.user, &l.password, l.time);
                n += 1;
            }
        }
        for h in other.never {
            if !self.never.contains(&h) {
                self.never.push(h);
            }
        }
        n
    }
}

/// Reads the passwords file that Chrome, Edge, Brave, Firefox and Safari export.
pub fn from_csv(text: &str, time: u64) -> Vault {
    let rows = csv(text);
    let mut v = Vault::default();
    let Some(head) = rows.first() else { return v };
    let col = |names: &[&str]| head.iter().position(|h| names.contains(&h.trim().trim_start_matches('\u{feff}').to_lowercase().as_str()));
    let (Some(url), Some(user), Some(pass)) = (col(&["url", "login_uri"]), col(&["username", "login_username"]), col(&["password", "login_password"]))
    else {
        return v;
    };
    for r in &rows[1..] {
        let (Some(u), Some(n), Some(p)) = (r.get(url), r.get(user), r.get(pass)) else { continue };
        if let Some(host) = https_host(u).filter(|_| !p.is_empty()) {
            v.put(&host, n, p, time);
        }
    }
    v
}

/// The full host of an https address, keeping "www.".
pub fn https_host(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?.split(':').next()?.to_lowercase();
    (!host.is_empty()).then_some(host)
}

fn csv(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if quoted && it.peek() == Some(&'"') => {
                cell.push('"');
                it.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

// ---------------------------------------------------------------- backup

/// Everything Peak knew at one moment: file name to contents.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Snapshot {
    pub time: u64,
    pub files: BTreeMap<String, String>,
    pub vault: Vault,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Backup {
    pub snapshots: Vec<Snapshot>,
}

const MAGIC: &[u8; 8] = b"PEAKBAK1";
const BACKUP: &[u8] = b"peak-backup-1";
/// A backup is never bigger than this once unpacked, so a bad file can't fill the memory.
const MOST: u64 = 300 * 1024 * 1024;

/// What to keep in the Keychain so the backup can update by itself.
#[derive(Clone, Copy, PartialEq)]
pub struct BackupKey {
    pub salt: [u8; 16],
    pub key: Key,
}

impl BackupKey {
    /// Slow on purpose, which makes guessing the password slow too.
    pub fn from_password(password: &str, salt: [u8; 16]) -> Option<BackupKey> {
        let params = Params::new(64 * 1024, 3, 1, Some(32)).ok()?;
        let mut key = [0u8; 32];
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(password.as_bytes(), &salt, &mut key)
            .ok()?;
        Some(BackupKey { salt, key })
    }
    pub fn to_bytes(self) -> Vec<u8> {
        [&self.salt[..], &self.key].concat()
    }
    pub fn from_bytes(b: &[u8]) -> Option<BackupKey> {
        let (salt, key) = b.split_at_checked(16)?;
        Some(BackupKey { salt: salt.try_into().ok()?, key: key.try_into().ok()? })
    }
}

impl Backup {
    /// Adds today's copy, replacing an earlier one from the same day.
    pub fn add(&mut self, s: Snapshot) {
        let day = |t: u64| t / 86_400;
        self.snapshots.retain(|o| day(o.time) != day(s.time));
        self.snapshots.push(s);
        self.snapshots.sort_by_key(|s| s.time);
        // Keep the last 7, and before that one for each of the last 8 weeks.
        let recent = self.snapshots.len().saturating_sub(7);
        let mut weeks = vec![];
        let mut keep = vec![];
        for (i, s) in self.snapshots.iter().enumerate().rev() {
            let week = s.time / (7 * 86_400);
            let first = !weeks.contains(&week);
            if first {
                weeks.push(week);
            }
            keep.push(i >= recent || first && weeks.len() <= 8);
        }
        keep.reverse();
        let mut k = keep.into_iter();
        self.snapshots.retain(|_| k.next().unwrap_or(true));
    }

    pub fn write(&self, key: &BackupKey) -> Option<Vec<u8>> {
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        z.write_all(&serde_json::to_vec(self).ok()?).ok()?;
        let sealed = seal(&key.key, BACKUP, &z.finish().ok()?)?;
        Some([&MAGIC[..], &key.salt, &sealed].concat())
    }

    /// The salt in a backup file, needed to turn a password into its key.
    pub fn salt(file: &[u8]) -> Option<[u8; 16]> {
        file.strip_prefix(MAGIC)?.get(..16)?.try_into().ok()
    }

    /// None when the key is wrong or the file is damaged or changed.
    pub fn read(file: &[u8], key: &BackupKey) -> Option<Backup> {
        let packed = open(&key.key, BACKUP, file.strip_prefix(MAGIC)?.get(16..)?)?;
        let mut plain = vec![];
        flate2::read::ZlibDecoder::new(&packed[..]).take(MOST).read_to_end(&mut plain).ok()?;
        serde_json::from_slice(&plain).ok()
    }
}

/// The only files a backup may write, so a crafted one can't touch others.
pub fn allowed_file(name: &str) -> bool {
    let id = |s: &str| !s.is_empty() && s.len() < 30 && s.bytes().all(|b| b.is_ascii_digit());
    ["settings.json", "bookmarks.json", "history.json", "workspaces.json", "session.json", "notes.json", "habits.json", "blocklist.txt", "jokes.txt"]
        .contains(&name)
        || name.strip_prefix("reading/").and_then(|n| n.strip_suffix(".json")).is_some_and(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_round_trip() {
        let key = random::<32>().unwrap();
        let mut v = Vault::default();
        v.put("a.com", "me", "s3cret|\"ü", 5);
        v.put("a.com", "me", "new", 6);
        v.put("www.a.com", "me", "x", 6);
        let sealed = v.seal(&key).unwrap();
        assert!(!sealed.windows(3).any(|w| w == b"new") && !sealed.windows(5).any(|w| w == b"a.com"));
        assert!(Vault::open(&key, &sealed).unwrap() == v);
        assert!(Vault::open(&[0; 32], &sealed).is_none());
        let mut bad = sealed.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(Vault::open(&key, &bad).is_none());
        assert_ne!(sealed, v.seal(&key).unwrap(), "never the same bytes twice");
        assert_eq!(v.of("a.com").len(), 1); // exact host only
        assert!(v.of("evil-a.com").is_empty() && v.of("b.a.com").is_empty());
        assert!(!format!("{v:?}").contains("new"));
        assert!(matches!(v.compare("a.com", "me", "new"), Change::Same));
        assert!(matches!(v.compare("a.com", "me", "other"), Change::Update));
    }

    #[test]
    fn csv_import() {
        let t = "name,url,username,password\r\nA,https://www.a.com/login,me,\"p,\"\"q\"\"\n1\"\r\nB,http://b.com,x,y\r\nC,https://c.com,x,\r\n";
        let v = from_csv(t, 1);
        assert_eq!(v.logins.len(), 1);
        assert_eq!((v.logins[0].host.as_str(), v.logins[0].password.as_str()), ("www.a.com", "p,\"q\"\n1"));
        assert!(from_csv("hello", 1).logins.is_empty());
        assert_eq!(https_host("https://user@Evil.com:8443/x").unwrap(), "evil.com");
    }

    #[test]
    fn backup_round_trip() {
        let k = BackupKey::from_password("correct horse", random().unwrap()).unwrap();
        assert!(BackupKey::from_bytes(&k.to_bytes()) == Some(k));
        let mut b = Backup::default();
        let mut s = Snapshot { time: 1_800_000_000, ..Default::default() };
        s.files.insert("bookmarks.json".into(), "[]".into());
        s.vault.put("a.com", "me", "hunter2", 1);
        b.add(s.clone());
        let file = b.write(&k).unwrap();
        assert!(!file.windows(7).any(|w| w == b"hunter2"));
        // As on another Mac: only the file and the password.
        let again = BackupKey::from_password("correct horse", Backup::salt(&file).unwrap()).unwrap();
        assert!(Backup::read(&file, &again).unwrap().snapshots == [s]);
        let wrong = BackupKey::from_password("wrong", Backup::salt(&file).unwrap()).unwrap();
        assert!(Backup::read(&file, &wrong).is_none());
        assert!(Backup::salt(b"hello").is_none() && Backup::read(&file[..50], &again).is_none());
    }

    #[test]
    fn keeps_days_then_weeks() {
        let mut b = Backup::default();
        for d in 0..200u64 {
            for h in [1, 9] {
                b.add(Snapshot { time: 1_700_000_000 + d * 86_400 + h, ..Default::default() });
            }
        }
        let n = b.snapshots.len();
        assert!((13..=16).contains(&n), "{n}");
        let last = b.snapshots.last().unwrap().time;
        assert!(b.snapshots.iter().filter(|s| last - s.time < 7 * 86_400).count() == 7);
        assert!(last - b.snapshots[0].time > 40 * 86_400);
    }

    #[test]
    fn restore_is_contained() {
        for ok in ["settings.json", "reading/17.json"] {
            assert!(allowed_file(ok));
        }
        for bad in ["../x", "/etc/passwd", "reading/../../x.json", "reading/.json", "vault.bin", "reading/a.json", "crash.txt"] {
            assert!(!allowed_file(bad), "{bad}");
        }
    }
}
