//! Local, redacted history. Only the owner writes the live archive. Work is
//! triggered by durable events, never by UI refreshes or a polling timer.
use crate::{
    book::Entry,
    win::calendar::{local, Date},
};
use serde::{de::IgnoredAny, Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

const MAX_DAYS: usize = 100;
pub const WRITE_FAILED: &str = "Couldn’t update JSON logs. Check access to the logs folder.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Day<'a> {
    date: &'a str,
    events: Vec<IgnoredAny>,
}

struct Span {
    date: String,
    start: u64,
    end: u64,
}

#[derive(Serialize)]
struct Event {
    time: String,
    event: &'static str,
    rank: u8,
}

fn date_key(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, c)| match i {
            4 | 7 => c == b'-',
            _ => c.is_ascii_digit(),
        })
}

fn range(name: &str) -> Option<(&str, &str)> {
    let (start, end) = name
        .strip_prefix("LOG_")?
        .strip_suffix(".json")?
        .split_once("_to_")?;
    (date_key(start) && date_key(end) && start <= end).then_some((start, end))
}

fn active(dir: &Path, date: &str) -> io::Result<Option<PathBuf>> {
    let mut latest = None::<String>;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some((start, _)) = range(name) else {
            continue;
        };
        if start <= date
            && latest.as_deref().is_none_or(|p| p < name)
            && entry.file_type()?.is_file()
        {
            latest = Some(name.to_owned());
        }
    }
    Ok(latest.map(|name| dir.join(name)))
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

// Finish a valid JSON file beside its destination before replacing anything.
// If the range changes, move the old name first, so two archives can never
// both claim the same days. Roll back that move if replacement fails.
fn replace(
    old: Option<&Path>,
    dest: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<()> {
    if old != Some(dest) && dest.try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let stage = dest.with_extension(format!("{}.tmp", std::process::id()));
    let file = File::create_new(&stage)?;
    let result = (|| {
        let mut writer = BufWriter::new(file);
        write(&mut writer)?;
        writer.flush()?;
        writer.get_ref().sync_all()?;
        drop(writer);
        let renamed = old.filter(|p| *p != dest);
        if let Some(path) = renamed {
            fs::rename(path, dest)?;
        }
        if let Err(e) = fs::rename(&stage, dest) {
            if let Some(path) = renamed {
                let _ = fs::rename(dest, path);
            }
            return Err(e);
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(stage);
    }
    result
}

// One JSON object per line inside the array. Only one day's bytes and a
// bounded index of offsets are needed, even for a full 100-day archive.
fn scan(source: &mut File, path: &Path) -> io::Result<Vec<Span>> {
    let (first, last) = path
        .file_name()
        .and_then(|v| v.to_str())
        .and_then(range)
        .ok_or_else(invalid)?;
    let mut file = BufReader::new(source);
    let mut buf = Vec::new();
    let mut spans = Vec::<Span>::new();
    let mut offset = file.read_until(b'\n', &mut buf)? as u64;
    if buf != b"[\n" {
        return Err(invalid());
    }
    loop {
        buf.clear();
        let len = file.read_until(b'\n', &mut buf)? as u64;
        let Some(line) = buf.strip_suffix(b"\n") else {
            return Err(invalid());
        };
        let record = line.strip_suffix(b",").unwrap_or(line);
        let d: Day<'_> = serde_json::from_slice(record)?;
        if spans.len() == MAX_DAYS
            || !date_key(d.date)
            || d.events.is_empty()
            || !record.ends_with(b"]}")
            || spans.last().is_some_and(|s| s.date.as_str() >= d.date)
        {
            return Err(invalid());
        }
        spans.push(Span {
            date: d.date.into(),
            start: offset,
            end: offset + record.len() as u64,
        });
        offset += len;
        if line.len() == record.len() {
            break;
        }
    }
    buf.clear();
    if file.read_until(b'\n', &mut buf)? != 2
        || buf != b"]\n"
        || !file.fill_buf()?.is_empty()
        || spans[0].date != first
        || spans[spans.len() - 1].date != last
    {
        return Err(invalid());
    }
    Ok(spans)
}

fn copy(file: &mut File, out: &mut BufWriter<File>, bytes: u64) -> io::Result<()> {
    if io::copy(&mut file.take(bytes), out)? != bytes {
        return Err(invalid());
    }
    Ok(())
}

fn write_rows(out: &mut BufWriter<File>, entries: &[Entry], mut comma: bool) -> io::Result<()> {
    for e in entries {
        if comma {
            out.write_all(b",")?
        }
        let at = local(e.at).ok_or_else(invalid)?;
        serde_json::to_writer(
            &mut *out,
            &Event {
                time: at.clock().to_string(),
                event: e.event.text(),
                rank: e.rank,
            },
        )?;
        comma = true;
    }
    Ok(())
}

fn update(dir: &Path, day: Date, additions: &[Entry]) -> io::Result<Option<PathBuf>> {
    let date = day.to_string();
    let mut path = active(dir, &date)?;
    let mut source = path.as_ref().map(File::open).transpose()?;
    let mut days = match (&mut source, &path) {
        (Some(file), Some(p)) => scan(file, p)?,
        _ => Vec::new(),
    };
    let existing = days.binary_search_by(|d| d.date.cmp(&date));
    if additions.is_empty() {
        let Ok(i) = existing else { return Ok(None) };
        days.remove(i);
        if days.is_empty() {
            fs::remove_file(path.ok_or_else(invalid)?)?;
            return Ok(None);
        }
    } else if let Err(mut i) = existing {
        if days.len() == MAX_DAYS {
            if i != MAX_DAYS {
                return Err(invalid());
            }
            days.clear();
            path = None;
            source = None;
            i = 0;
        }
        days.insert(
            i,
            Span {
                date: date.clone(),
                start: 0,
                end: 0,
            },
        );
    }
    let last = &days[days.len() - 1].date;
    let destination = dir.join(format!("LOG_{}_to_{}.json", days[0].date, last));
    replace(path.as_deref(), &destination, |out| {
        out.write_all(b"[\n")?;
        for (i, span) in days.iter().enumerate() {
            if i > 0 {
                out.write_all(b",\n")?;
            }
            let append = span.date == date;
            if span.end != 0 {
                let input = source.as_mut().ok_or_else(invalid)?;
                input.seek(SeekFrom::Start(span.start))?;
                copy(
                    input,
                    out,
                    span.end - span.start - if append { 2 } else { 0 },
                )?;
            } else {
                write!(out, "{{\"date\":\"{date}\",\"events\":[")?;
            }
            if append {
                write_rows(out, additions, span.end != 0)?;
                out.write_all(b"]}")?;
            }
        }
        out.write_all(b"\n]\n")
    })?;
    Ok((*last == date).then_some(destination))
}

pub fn clear_today(dir: &Path, day: Date) -> io::Result<()> {
    if !dir.try_exists()? {
        return Ok(());
    }
    update(dir, day, &[]).map(|_| ())
}

// Keep a small descriptor of the last archive we published. Once verified,
// a same-day append can stream prior bytes without rebuilding its JSON tree.
// Missing, edited or older files always go back through the parser.
#[derive(Default)]
pub struct Writer {
    last: Option<Tail>,
}
struct Tail {
    path: PathBuf,
    day: Date,
    bytes: u64,
    modified: std::time::SystemTime,
}

impl Tail {
    const END: &'static [u8] = b"]}\n]\n";

    fn remember(path: PathBuf, day: Date) -> Option<Self> {
        let info = fs::symlink_metadata(&path).ok()?;
        if !info.is_file() {
            return None;
        }
        Some(Self {
            path,
            day,
            bytes: info.len(),
            modified: info.modified().ok()?,
        })
    }

    fn append(&self, additions: &[Entry]) -> io::Result<bool> {
        let Ok(meta) = fs::symlink_metadata(&self.path) else {
            return Ok(false);
        };
        if !meta.is_file()
            || meta.len() != self.bytes
            || meta.modified().ok() != Some(self.modified)
        {
            return Ok(false);
        }
        let mut file = File::open(&self.path)?;
        let mut end = [0; Self::END.len()];
        let prefix = file.seek(SeekFrom::End(-(end.len() as i64)))?;
        file.read_exact(&mut end)?;
        if end != Self::END {
            return Ok(false);
        }
        file.rewind()?;
        replace(Some(&self.path), &self.path, |out| {
            copy(&mut file, out, prefix)?;
            write_rows(out, additions, true)?;
            out.write_all(Self::END)
        })?;
        Ok(true)
    }
}

impl Writer {
    pub fn append(&mut self, dir: &Path, history: &[Entry], pending: &mut usize) -> io::Result<()> {
        if *pending == 0 {
            return Ok(());
        }
        *pending = (*pending).min(history.len());
        while *pending > 0 {
            let tail = &history[history.len() - *pending..];
            let day = local(tail[0].at).ok_or_else(invalid)?.date;
            let count = 1 + tail[1..]
                .iter()
                .take_while(|e| local(e.at).is_some_and(|at| at.date == day))
                .count();
            let rows = &tail[..count];
            let prior = self
                .last
                .take()
                .filter(|p| p.day == day && p.path.parent() == Some(dir));
            let path = match prior {
                Some(prev) if prev.append(rows)? => Some(prev.path),
                _ => {
                    fs::create_dir_all(dir)?;
                    update(dir, day, rows)?
                }
            };
            self.last = path.and_then(|p| Tail::remember(p, day));
            *pending -= count;
        }
        Ok(())
    }
}
