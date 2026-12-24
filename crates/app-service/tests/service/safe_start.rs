//! The program always opens, and it never forgets or writes over what it could not read.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use app_service::{Service, Sites, connector};
use app_shared::*;
use git2::{Repository, RepositoryInitOptions};
use library_core::ItemKind;
use serde_json::{Value, json};

use crate::team::TEAM;
use crate::{Person, World, code};

const MINE: &str = "personal";

fn data(p: &Person) -> PathBuf {
    p.dir.path().join("data")
}

fn folder(p: &Person, id: &str) -> PathBuf {
    data(p).join("libraries").join(id)
}

fn names(p: &Person) -> Vec<String> {
    let mut names: Vec<String> = p
        .ask(ListLibraries {})
        .unwrap()
        .into_iter()
        .map(|l| l.name)
        .collect();
    names.sort();
    names
}

fn notices(p: &Person) -> Vec<(NoticeKind, Vec<String>)> {
    p.ask(ListNotices {})
        .unwrap()
        .into_iter()
        .map(|n| (n.what, n.values))
        .collect()
}

fn try_open(world: &World, p: &Person) -> ApiResult<Service> {
    let sites = Sites::for_tests(world.github.client(), world.site.path());
    Service::open(&data(p), p.desk.clone(), p.keychain.clone(), sites)
}

fn settings(p: &Person) -> Settings {
    p.ask(GetSettings {}).unwrap()
}

/// What `git init` leaves, before the first version.
fn only_started(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
    let mut options = RepositoryInitOptions::new();
    options.initial_head("main").unwrap();
    Repository::init_opts(dir, &options).unwrap();
}

/// Everything in the folder of the program, with its content.
fn everything(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                pending.push(entry.path());
            } else {
                found.push((entry.path(), fs::read(entry.path()).unwrap_or_default()));
            }
        }
    }
    found.sort();
    found
}

/// Another program holds the file: it is there, and it cannot be read. Here, a link that goes round in circles.
#[cfg(unix)]
fn cannot_be_read(file: &Path) -> PathBuf {
    let real = file.with_extension("real");
    fs::rename(file, &real).unwrap();
    std::os::unix::fs::symlink(file, file).unwrap();
    assert!(fs::read(file).is_err());
    real
}

#[test]
fn a_broken_community_library_does_not_close_the_rest() {
    let world = World::new();
    let break_it: [fn(&Path); 4] = [
        |dir| {
            fs::remove_dir_all(dir).unwrap();
            fs::create_dir_all(dir).unwrap();
        },
        only_started,
        |dir| {
            for file in ["HEAD", "refs/heads/main"] {
                fs::write(dir.join(".git").join(file), "").unwrap();
            }
        },
        // It opens, and there is nothing to read in it.
        |dir| {
            let pieces = dir.join(".git/objects");
            fs::remove_dir_all(&pieces).unwrap();
            fs::create_dir_all(pieces.join("pack")).unwrap();
        },
    ];
    for (n, breaks) in break_it.into_iter().enumerate() {
        let mut ana = world.person();
        ana.save(MINE, ItemKind::Prompt, "Mine", "x");
        ana.service.stop();
        breaks(&folder(&ana, "community"));
        fs::remove_file(data(&ana).join("community.json")).unwrap();
        world.again(&mut ana);
        assert_eq!(ana.titles(MINE), ["Mine"], "{n}");
        assert!(ana.library("community").items > 50, "{n}: made again");
    }
}

#[test]
fn a_community_library_that_cannot_be_made_is_left_out_and_tried_again() {
    let world = World::new();
    let mut ana = world.person();
    ana.save(MINE, ItemKind::Prompt, "Mine", "x");
    ana.service.stop();
    // Something that is not a folder is in its place, and it cannot be moved because the folder above is a file too.
    fs::remove_dir_all(folder(&ana, "community")).unwrap();
    let list = data(&ana).join("libraries");
    let aside = data(&ana).join("elsewhere");
    fs::rename(&list, &aside).unwrap();
    fs::write(&list, "a file").unwrap();
    world.again(&mut ana);
    assert!(
        notices(&ana)
            .iter()
            .any(|(what, _)| *what == NoticeKind::LibraryClosed),
        "{:?}",
        notices(&ana)
    );
    // The disk is well again.
    ana.service.stop();
    fs::remove_file(&list).unwrap();
    fs::rename(&aside, &list).unwrap();
    world.again(&mut ana);
    assert_eq!(ana.titles(MINE), ["Mine"]);
    assert!(ana.library("community").items > 50);
}

#[test]
fn a_first_start_that_was_cut_is_made_again() {
    let world = World::new();
    let break_it: [fn(&Path); 2] = [|dir| fs::create_dir_all(dir).unwrap(), only_started];
    for breaks in break_it {
        let mut ana = world.person();
        ana.service.stop();
        fs::remove_dir_all(data(&ana)).unwrap();
        breaks(&folder(&ana, MINE));
        world.again(&mut ana);
        ana.save(MINE, ItemKind::Prompt, "Mine", "x");
        assert_eq!(names(&ana), ["Community", "My library"]);
        world.again(&mut ana);
        assert_eq!(ana.titles(MINE), ["Mine"]);
        assert_eq!(
            notices(&ana),
            [],
            "nothing was lost, so there is nothing to say"
        );
    }
}

#[test]
fn my_library_with_damaged_versions_starts_again_from_its_texts() {
    let world = World::new();
    let break_it: [fn(&Path); 2] = [
        |git| {
            for file in ["HEAD", "refs/heads/main"] {
                fs::write(git.join(file), "").unwrap();
            }
        },
        |git| {
            fs::remove_dir_all(git.join("objects")).unwrap();
            fs::create_dir_all(git.join("objects/pack")).unwrap();
        },
    ];
    for breaks in break_it {
        let mut ana = world.person();
        ana.save(MINE, ItemKind::Prompt, "Mine", "years of work");
        ana.service.stop();
        breaks(&folder(&ana, MINE).join(".git"));
        world.again(&mut ana);
        assert_eq!(ana.titles(MINE), ["Mine"]);
        ana.save(MINE, ItemKind::Prompt, "Another", "x");
        assert_eq!(
            notices(&ana),
            [(
                NoticeKind::LibraryRepaired,
                vec!["My library".to_owned(), "versions.damaged".to_owned()]
            )]
        );
    }
}

#[test]
fn a_library_that_opens_and_cannot_be_read_is_told() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(&id, ItemKind::Prompt, "First", "one");
    ana.service.stop();
    // As in a folder where nothing can be written: whoever reads waits for their turn with this file.
    let turn = folder(&ana, &id).join(".git/library.lock");
    let _ = fs::remove_file(&turn);
    fs::create_dir(&turn).unwrap();
    world.again(&mut ana);
    assert_eq!(
        notices(&ana),
        [(NoticeKind::LibraryClosed, vec!["Work".to_owned()])]
    );
    let SyncState::Failed { error } = ana.library(&id).sync else {
        panic!("it cannot be read");
    };
    assert_eq!(error.field.as_deref(), Some("folder"));
}

#[test]
fn a_library_that_does_not_open_is_told_and_can_be_taken_away() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Work", "");
    ana.save(MINE, ItemKind::Prompt, "Mine", "x");
    ana.service.stop();
    fs::remove_dir_all(folder(&ana, &id)).unwrap();
    world.again(&mut ana);
    assert_eq!(ana.titles(MINE), ["Mine"]);
    assert_eq!(
        notices(&ana),
        [(NoticeKind::LibraryClosed, vec![id.clone()])]
    );
    ana.ask(RemoveLibrary { library: id }).unwrap();
    assert_eq!(names(&ana), ["Community", "My library"]);
}

#[cfg(unix)]
#[test]
fn a_list_that_cannot_be_read_now_is_not_written_over() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Clients", "");
    ana.save(&id, ItemKind::Prompt, "Important", "x");
    ana.service.stop();
    let list = data(&ana).join("libraries.json");
    let before = fs::read(&list).unwrap();
    let real = cannot_be_read(&list);
    world.again(&mut ana);
    // Meanwhile the libraries are here all the same, without trust because nobody knows if they had it.
    assert_eq!(names(&ana), ["Clients", "Community", "My library"]);
    assert_eq!(ana.titles(&id), ["Important"]);
    assert!(!ana.library(&id).trusted);
    assert_eq!(
        code(ana.ask(CreateLibrary {
            draft: LibraryDraft {
                name: "Other".into(),
                description: String::new(),
                color: String::new(),
            }
        })),
        ErrorCode::DiskFailed
    );
    assert!(fs::symlink_metadata(&list).unwrap().is_symlink());
    assert_eq!(fs::read(&real).unwrap(), before);
    // The other program let it go.
    fs::rename(&real, &list).unwrap();
    world.again(&mut ana);
    assert!(names(&ana).contains(&"Clients".to_owned()));
    assert!(ana.library(&id).trusted, "the real list says it");
}

#[test]
fn a_damaged_list_brings_the_libraries_back_without_trust() {
    let world = World::new();
    let mut ana = world.person();
    let clients = ana.new_library("Clients", "");
    ana.save(&clients, ItemKind::Prompt, "Important", "x");
    let team = world.shared_by(&ana, true);
    ana.service.stop();
    let list = data(&ana).join("libraries.json");
    // Not made by the program: a download that was cut, a name that somebody gave, and a link to another place.
    fs::create_dir_all(folder(&ana, ".joining-abc")).unwrap();
    fs::create_dir_all(folder(&ana, "lib-mine")).unwrap();
    fs::write(folder(&ana, "lib-mine/library.yaml"), "x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(folder(&ana, &clients), folder(&ana, "lib-0123456789abcdef"))
        .unwrap();
    for (n, damage) in ["", "{ half"].into_iter().enumerate() {
        fs::write(&list, damage).unwrap();
        world.again(&mut ana);
        assert_eq!(
            names(&ana),
            ["Clients", "Community", "My library", "Team"],
            "{n}"
        );
        assert_eq!(ana.titles(&clients), ["Important"]);
        let (clients, team) = (ana.library(&clients), ana.library(&team));
        assert_eq!((clients.kind, clients.trusted), (LibraryKind::Local, false));
        assert_eq!((team.kind, team.trusted), (LibraryKind::Shared, false));
        assert_eq!(
            team.remote.unwrap().url,
            format!("https://github.com/{TEAM}")
        );
        assert!(ana.library(MINE).trusted);
        ana.service.stop();
    }
    assert_eq!(
        notices(&ana),
        [(NoticeKind::ListDamaged, vec!["2".to_owned()])]
    );
    // Each damaged one is kept, and none is written over another.
    let kept = |name: &str| fs::read_to_string(data(&ana).join(name)).unwrap();
    assert_eq!(kept("libraries.json.damaged"), "");
    assert_eq!(kept("libraries.json.damaged-2"), "{ half");
}

#[test]
fn one_unknown_value_in_the_list_does_not_lose_the_rest() {
    let world = World::new();
    let mut ana = world.person();
    let (one, two) = (ana.new_library("One", ""), ana.new_library("Two", ""));
    ana.service.stop();
    let file = data(&ana).join("libraries.json");
    let mut list: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for record in list.as_array_mut().unwrap() {
        if record["id"] == one.as_str() {
            record["kind"] = "of_the_future".into();
        }
    }
    fs::write(&file, list.to_string()).unwrap();
    world.again(&mut ana);
    assert_eq!(names(&ana), ["Community", "My library", "One", "Two"]);
    assert!(ana.library(&two).trusted, "this one was understood");
    assert!(!ana.library(&one).trusted);
    assert!(data(&ana).join("libraries.json.damaged").exists());
}

#[test]
fn a_library_that_is_not_in_the_list_comes_back_with_a_notice() {
    let world = World::new();
    let mut ana = world.person();
    let id = ana.new_library("Lost", "");
    ana.service.stop();
    fs::remove_file(data(&ana).join("libraries.json")).unwrap();
    world.again(&mut ana);
    assert!(!ana.library(&id).trusted);
    assert_eq!(
        notices(&ana),
        [(NoticeKind::ListDamaged, vec!["1".to_owned()])]
    );
    // One that the person took away does not.
    ana.ask(RemoveLibrary { library: id }).unwrap();
    world.again(&mut ana);
    assert_eq!(names(&ana), ["Community", "My library"]);
}

#[test]
fn settings_of_a_newer_version_keep_the_rest() {
    let world = World::new();
    let mut ana = world.person();
    let mut now = settings(&ana);
    now.privacy.offline = true;
    now.author_name = "Ana".into();
    ana.ask(SaveSettings { settings: now }).unwrap();
    ana.service.stop();
    let file = data(&ana).join("settings.json");
    let mut written: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    written["language"] = "fr".into();
    written["layout"]["sidebar"] = json!([
        { "what": "tags", "shown": true },
        { "what": "of_the_future", "shown": true },
    ]);
    fs::write(&file, written.to_string()).unwrap();
    world.again(&mut ana);
    let read = settings(&ana);
    assert!(read.privacy.offline);
    assert_eq!(read.author_name, "Ana");
    assert_eq!(read.language, None);
    assert_eq!(read.layout.sidebar[0].what, SidebarBlock::Tags);
    assert_eq!(notices(&ana), [], "it was understood that it was offline");
    assert_eq!(
        fs::read_to_string(data(&ana).join("settings.json.damaged")).unwrap(),
        written.to_string()
    );
}

#[test]
fn settings_that_cannot_be_understood_never_turn_the_network_on() {
    let world = World::new();
    for damage in ["{ half", "", r#"{"privacy":{"offline":"perhaps"}}"#] {
        let mut ana = world.person();
        ana.service.stop();
        fs::write(data(&ana).join("settings.json"), damage).unwrap();
        for _ in 0..2 {
            world.again(&mut ana);
            assert!(settings(&ana).privacy.offline, "{damage}");
            assert_eq!(
                code(ana.ask(JoinLibrary {
                    url: format!("https://github.com/{TEAM}"),
                    site_is_known: false,
                })),
                ErrorCode::Offline
            );
            assert_eq!(notices(&ana), [(NoticeKind::SettingsDamaged, vec![])]);
        }
    }
    assert!(world.github.lines().is_empty());
}

#[cfg(unix)]
#[test]
fn settings_that_cannot_be_read_now_are_not_written_over() {
    let world = World::new();
    let mut ana = world.person();
    let mut now = settings(&ana);
    now.author_name = "Ana".into();
    ana.ask(SaveSettings { settings: now }).unwrap();
    ana.service.stop();
    let file = data(&ana).join("settings.json");
    let before = fs::read(&file).unwrap();
    let real = cannot_be_read(&file);
    world.again(&mut ana);
    let mut now = settings(&ana);
    assert!(
        now.privacy.offline,
        "nobody knows what the person had chosen"
    );
    now.look.text_size = 120;
    assert_eq!(
        code(ana.ask(SaveSettings {
            settings: now.clone()
        })),
        ErrorCode::DiskFailed
    );
    assert_eq!(fs::read(&real).unwrap(), before);
    // As soon as it can be read, only what the person changed is changed.
    fs::rename(&real, &file).unwrap();
    now.look.text_size = 120;
    let saved = ana.ask(SaveSettings { settings: now }).unwrap();
    assert_eq!(
        (saved.author_name.as_str(), saved.look.text_size),
        ("Ana", 120)
    );
}

#[test]
fn work_offline_does_not_need_the_disk() {
    let world = World::new();
    let ana = world.person();
    let file = data(&ana).join("settings.json");
    // Nothing can take the place of the file: the same as a full disk.
    let _ = fs::remove_file(&file);
    fs::create_dir_all(file.join("x")).unwrap();
    let mut now = settings(&ana);
    now.privacy.offline = true;
    let e = ana
        .ask(SaveSettings {
            settings: now.clone(),
        })
        .unwrap_err();
    assert_eq!(
        (e.code, e.field.as_deref()),
        (ErrorCode::DiskFailed, Some("offline")),
        "it says that it will not be remembered"
    );
    assert!(settings(&ana).privacy.offline, "the switch shows it on");
    assert_eq!(
        code(ana.ask(JoinLibrary {
            url: format!("https://github.com/{TEAM}"),
            site_is_known: false,
        })),
        ErrorCode::Offline
    );
    // To turn it off it does have to be saved.
    now.privacy.offline = false;
    assert_eq!(
        code(ana.ask(SaveSettings {
            settings: now.clone()
        })),
        ErrorCode::DiskFailed
    );
    assert!(settings(&ana).privacy.offline);
    assert!(world.github.lines().is_empty());
    // And once the disk is well, another change remembers it.
    fs::remove_dir_all(&file).unwrap();
    now = settings(&ana);
    now.look.text_size = 120;
    ana.ask(SaveSettings { settings: now }).unwrap();
    let mut ana = ana;
    world.again(&mut ana);
    assert!(settings(&ana).privacy.offline);
}

#[test]
fn two_programs_at_once_do_not_undo_each_other() {
    let world = World::new();
    let mut ana = world.person();
    let item = |title: &str| ana.save(MINE, ItemKind::Prompt, title, "x").card.item;
    let (one, two) = (item("One"), item("Two"));
    let other = try_open(&world, &ana).unwrap();
    let make = |name: &str| CreateLibrary {
        draft: LibraryDraft {
            name: name.into(),
            description: String::new(),
            color: String::new(),
        },
    };
    let favorite = |item: &ItemRef| SetFavorite {
        item: item.clone(),
        favorite: true,
    };
    ana.ask(make("First")).unwrap();
    other.create_library(make("Second")).unwrap();
    ana.ask(favorite(&one)).unwrap();
    other.set_favorite(favorite(&two)).unwrap();
    let mut here = settings(&ana);
    here.author_name = "Ana".into();
    ana.ask(SaveSettings { settings: here }).unwrap();
    let mut there = other.get_settings(GetSettings {}).unwrap();
    there.look.text_size = 120;
    let saved = other
        .save_settings(SaveSettings { settings: there })
        .unwrap();
    assert_eq!(
        (saved.author_name.as_str(), saved.look.text_size),
        ("Ana", 120)
    );
    drop(other);
    world.again(&mut ana);
    assert_eq!(names(&ana), ["Community", "First", "My library", "Second"]);
    let favorites = ana.list(ItemsQuery {
        favorites: true,
        ..ItemsQuery::default()
    });
    assert_eq!(favorites.items.len(), 2);
    assert_eq!(settings(&ana).author_name, "Ana");
}

#[test]
fn the_connector_only_looks() {
    let world = World::new();
    let ana = world.person();
    ana.service.stop();
    for file in [
        "settings.json",
        "libraries.json",
        "activity.json",
        "installed.json",
        "account.json",
        "community.json",
        "notices.json",
    ] {
        fs::write(data(&ana).join(file), "{ half").unwrap();
    }
    let before = everything(&data(&ana));
    let shelf = connector(&data(&ana), None);
    assert!(library_mcp::Shelf::access(&shelf).is_err());
    assert_eq!(everything(&data(&ana)), before);
}

#[test]
fn a_notice_stays_until_it_is_dismissed() {
    let world = World::new();
    let mut ana = world.person();
    ana.service.stop();
    let file = data(&ana).join("settings.json");
    fs::write(&file, "{ half").unwrap();
    world.again(&mut ana);
    fs::write(&file, "{ another half").unwrap();
    world.again(&mut ana);
    world.again(&mut ana);
    let list = ana.ask(ListNotices {}).unwrap();
    assert_eq!(list.len(), 1, "the same one is not said twice: {list:?}");
    for _ in 0..2 {
        ana.ask(DismissNotice {
            id: list[0].id.clone(),
        })
        .unwrap();
        assert_eq!(notices(&ana), []);
    }
    world.again(&mut ana);
    assert_eq!(notices(&ana), []);
}

#[test]
fn a_notice_that_could_not_be_written_is_not_lost_with_another() {
    let world = World::new();
    let ana = world.person();
    let tell = |name: &str| {
        let values = vec![name.to_owned()];
        ana.service.notice(NoticeKind::LibraryRepaired, values);
    };
    tell("one");
    let file = data(&ana).join("notices.json");
    let written = fs::read(&file).unwrap();
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    tell("two");
    fs::remove_dir(&file).unwrap();
    fs::write(&file, written).unwrap();
    let list = ana.ask(ListNotices {}).unwrap();
    assert_eq!(list.len(), 2);
    let id = list[0].id.clone();
    ana.ask(DismissNotice { id }).unwrap();
    assert_eq!(
        notices(&ana),
        [(NoticeKind::LibraryRepaired, vec!["two".to_owned()])]
    );
}

#[cfg(unix)]
#[test]
fn nobody_else_in_the_computer_can_look_inside() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    let mut ana = world.person();
    let mode = |p: &Person| fs::metadata(data(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&ana), 0o700);
    fs::set_permissions(data(&ana), fs::Permissions::from_mode(0o755)).unwrap();
    world.again(&mut ana);
    assert_eq!(mode(&ana), 0o700);
}

#[test]
fn what_a_crash_left_half_downloaded_goes_away_when_it_is_old() {
    let world = World::new();
    let mut ana = world.person();
    ana.service.stop();
    let (old, new) = (folder(&ana, ".joining-old"), folder(&ana, ".joining-new"));
    for dir in [&old, &new] {
        fs::create_dir_all(dir.join("prompts")).unwrap();
        fs::write(dir.join("prompts/a.en.md"), "a text of others").unwrap();
    }
    let long_ago = SystemTime::now() - Duration::from_secs(3 * 24 * 3600);
    let mut options = fs::File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_BACKUP_SEMANTICS: without it, Windows does not open a folder.
        options.write(true).custom_flags(0x0200_0000);
    }
    options.open(&old).unwrap().set_modified(long_ago).unwrap();
    world.again(&mut ana);
    assert!(!old.exists());
    assert!(new.exists(), "another window can be joining a library now");
}
