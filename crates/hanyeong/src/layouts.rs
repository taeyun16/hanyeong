//! 모델 설정은 사용자별로 저장한다. 기기에 쓴 값을 복구하기 위한 기록과 구분한다.
use hanyeong_core::args::Keys;
use hanyeong_core::install::Paths;
use hanyeong_core::keyboard::{MAX_PROFILES, Profile};
use std::fs;
use std::io::{self, Read};

const LIMIT: u64 = 256 * 1024;

pub fn path(home: &str) -> String {
    format!("{home}/Library/Application Support/hanyeong/keyboards.v1")
}

fn read(path: &str) -> io::Result<Option<String>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut text = String::new();
    file.take(LIMIT.saturating_add(1))
        .read_to_string(&mut text)?;
    if text.len() as u64 > LIMIT {
        return Err(io::Error::other("설정 파일이 너무 큽니다"));
    }
    Ok(Some(text))
}

pub fn load(home: &str, keys: &mut Keys) -> io::Result<()> {
    if let Some(text) = read(&path(home))? {
        return keys.merge_saved(&text).map_err(io::Error::other);
    }
    // 이전 버전이 직접 만든 XML 형식의 로그인 항목에서만 가져온다.
    if let Some(agent) = read(&Paths::under(home).agent)? {
        let mut words = agent.lines().filter_map(|line| {
            line.trim()
                .strip_prefix("<string>")?
                .strip_suffix("</string>")
        });
        while let Some(flag) = words.next() {
            if flag != "--keyboard" {
                continue;
            }
            let profile = words
                .next()
                .and_then(Profile::parse)
                .ok_or_else(|| io::Error::other("이전 모델 설정을 읽을 수 없습니다"))?;
            if keys.profiles.iter().any(|p| p.scope == profile.scope) {
                continue;
            }
            if !profile.valid_for(keys) || keys.profiles.len() >= MAX_PROFILES {
                return Err(io::Error::other("이전 모델 설정이 충돌합니다"));
            }
            keys.profiles.push(profile);
        }
    }
    Ok(())
}

pub fn prepare<'a>(
    home: &str,
    keys: &Keys,
    dest: &'a str,
) -> io::Result<crate::install::Staged<'a>> {
    fs::create_dir_all(format!("{home}/Library/Application Support/hanyeong"))?;
    if fs::symlink_metadata(dest).is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::other("키보드 설정 경로를 확인하세요"));
    }
    let file = crate::install::Staged::prepare(dest, "new", crate::install::remove_file)?;
    fs::write(&file.new, keys.encode())?;
    Ok(file)
}

pub fn save(keys: &Keys) -> io::Result<()> {
    let home =
        crate::install::home().ok_or_else(|| io::Error::other("홈 폴더를 알 수 없습니다"))?;
    let dest = path(&home);
    let file = prepare(&home, keys, &dest)?;
    fs::rename(&file.new, &dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_agent_profiles_and_preserves_newer_edits_on_reinstall() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("hanyeong-layouts-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let home = dir.to_string_lossy();
        let paths = Paths::under(&home);
        fs::create_dir_all(&paths.agents)?;
        fs::write(
            &paths.agent,
            "<string>--keyboard</string>\n<string>08ac:0301,left-alt=command</string>\n",
        )?;
        let mut old = Keys::default();
        load(&home, &mut old)?;
        assert_eq!(old.profiles.len(), 1);
        let dest = path(&home);
        let next = Keys {
            profiles: vec![
                Profile::parse("08ac:0301,left-control=caps-lock")
                    .ok_or_else(|| io::Error::other("invalid profile"))?,
            ],
            ..Keys::default()
        };
        {
            let file = prepare(&home, &next, &dest)?;
            fs::rename(&file.new, &dest)?;
        }
        let mut loaded = Keys::default();
        load(&home, &mut loaded)?;
        assert_eq!(loaded, next);
        fs::write(&dest, "unknown version")?;
        assert!(load(&home, &mut loaded).is_err());
        assert_eq!(loaded, next);
        fs::remove_dir_all(dir)
    }
}
