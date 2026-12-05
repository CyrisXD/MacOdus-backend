//! The anti-cheat services that a package ships, from its file names. The file
//! list is in the package metadata, so this is known before the game downloads.

/// (name, folder or file names that mark it, compared without case).
const MARKS: &[(&str, &[&str])] = &[
    ("Easy Anti-Cheat", &["easyanticheat", "easyanticheat_eos", "start_protected_game.exe"]),
    ("BattlEye", &["battleye", "beservice.exe", "beservice_x64.exe"]),
    ("EA Anti-Cheat", &["eaanticheat", "eaanticheat.gameservicelauncher.exe"]),
    ("nProtect GameGuard", &["gameguard", "gamemon.des", "gamemon64.des"]),
    ("XIGNCODE3", &["xigncode", "x3.xem"]),
];

/// The anti-cheat services named by any path part of the files, in table order.
pub(super) fn find<'a>(paths: impl IntoIterator<Item = &'a String>) -> Vec<&'static str> {
    let mut found = vec![false; MARKS.len()];
    for path in paths {
        for part in path.split(['\\', '/']) {
            let part = part.to_ascii_lowercase();
            for (i, (_, marks)) in MARKS.iter().enumerate() {
                if marks.contains(&part.as_str()) {
                    found[i] = true;
                }
            }
        }
    }
    MARKS.iter().zip(found).filter(|(_, f)| *f).map(|((name, _), _)| *name).collect()
}

#[cfg(test)]
mod tests {
    use super::find;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_package_with_easy_anti_cheat_files_is_found() {
        let files = names(&["Game.exe", "start_protected_game.exe", "EasyAntiCheat\\Settings.json"]);
        assert_eq!(find(&files), vec!["Easy Anti-Cheat"]);
    }

    #[test]
    fn folders_match_in_any_case_and_with_either_separator() {
        let files = names(&["Binaries/Win64/BattlEye/BEClient_x64.dll", "x/EASYANTICHEAT/a.sys"]);
        assert_eq!(find(&files), vec!["Easy Anti-Cheat", "BattlEye"]);
    }

    #[test]
    fn a_name_that_only_contains_a_mark_does_not_match() {
        let files = names(&["Content/NotBattlEyeAtAll.pak", "EasyAntiCheatGuide.txt", "Game.exe"]);
        assert!(find(&files).is_empty());
    }
}

/// Run with XODUS_PACKAGE=<a local .xodus-streaming.msixvc>: names the anti-cheat in a real package.
#[cfg(test)]
#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn names_the_anti_cheat_of_a_local_package() {
    let path = std::env::var("XODUS_PACKAGE").expect("XODUS_PACKAGE");
    let mut file = tokio::fs::File::open(path).await.unwrap();
    let xvd = msixvc::xvd::XvdFile::parse(&mut file).await.unwrap();
    let mut names: Vec<String> = Vec::new();
    for (k, v) in &xvd.parse_user_package_files(&mut file).await.unwrap() {
        if k == "SegmentMetadata.bin" {
            names.extend(xvd.parse_segment_metadata(&mut file, v).await.unwrap().into_keys());
        }
    }
    let segment = !names.is_empty();
    names.extend(xvd.parse_ntfs_segment_metadata(&mut file, segment).await.unwrap().into_keys());
    println!("{} files; anti-cheat: {:?}", names.len(), find(&names));
}
