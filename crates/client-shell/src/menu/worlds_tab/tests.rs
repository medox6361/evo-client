mod tests {
    use {
        super::*,
        launcher::local_worlds::model::Screen,
        launcher::local_worlds::progress::Progress,
        launcher::menu::worlds_tab::LocalWorldAction,
        launcher::menu::{MenuAction, MenuField, MenuScreen},
    };

    #[test]
    fn backend_prompt_only_retains_gameplay_return_for_available_join_actions() {
        use launcher::local_worlds::prompt::{Prompt, PromptButton, PromptFor, PromptKind};

        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        for (kind, blocking, expected) in [
            (
                PromptKind::DockerMissing,
                PromptFor::CreateBds,
                &[PromptButton::Retry][..],
            ),
            (
                PromptKind::DockerNotRunning,
                PromptFor::CreateBds,
                &[PromptButton::Retry][..],
            ),
            (
                PromptKind::DockerMissing,
                PromptFor::Play,
                &[PromptButton::Retry][..],
            ),
            (
                PromptKind::DockerNotRunning,
                PromptFor::Play,
                &[PromptButton::Retry][..],
            ),
        ] {
            menu.local_ui.view.prompt = Some(Prompt { kind, blocking });
            for button in [
                PromptButton::Retry,
                PromptButton::GetDocker,
                PromptButton::Cancel,
            ] {
                menu.local_ui.actions.clear();
                assert!(!menu.gameplay_return_pending());
                menu.queue_local_action(LocalWorldAction::Prompt(button));
                assert_eq!(
                    menu.gameplay_return_pending(),
                    expected.contains(&button),
                    "{kind:?}, {blocking:?}, {button:?}",
                );
            }
        }
        menu.local_ui.view.prompt = None;
        menu.local_ui.actions.clear();
        menu.queue_local_action(LocalWorldAction::Prompt(PromptButton::Retry));
        assert!(!menu.gameplay_return_pending());
    }

    /// Starts wait for a signed-in account's profile, and a failed profile load grants nobody.
    #[test]
    fn the_local_world_host_follows_the_account() {
        let mut profile = MenuProfile::default();
        assert_eq!(local_world_host(&profile, false), Host::SignedOut);
        assert_eq!(local_world_host(&profile, true), Host::Loading);
        assert_eq!(
            local_world_host(&MenuProfile::unavailable(), true),
            Host::SignedOut
        );
        profile.loaded = true;
        profile.xuid = "2535400000000002".to_owned();
        assert_eq!(
            local_world_host(&profile, true),
            Host::Xuid("2535400000000002".to_owned())
        );
    }

    #[test]
    fn a_chosen_card_selects_the_world_in_the_module() {
        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        let mut worlds = LocalWorlds::default();
        menu.sync_local_worlds(&mut worlds, false);
        assert!(menu.view().local_worlds.is_empty());
        menu.activate(MenuAction::PlayLocalWorld(0));
        assert_eq!(menu.take_local_world_request(), None);
    }

    /// Keyboard and gamepad focus cannot reach the tab or navigation behind the import modal.
    #[test]
    fn importing_blocks_focus_behind_its_modal() {
        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        menu.activate(MenuAction::Navigate(MenuScreen::Play));
        menu.local_ui.view.screen = Screen::Importing;
        assert_eq!(menu.focus_actions(), Vec::<MenuAction>::new());
        menu.move_focus(1);
        menu.activate_focused();
        assert_eq!(menu.view().screen, MenuScreen::Play);
        assert!(
            menu.local_ui.actions.is_empty(),
            "nothing reached the module"
        );
    }

    #[test]
    fn local_world_join_uses_the_launcher_accounts_auth_cache() {
        use launcher_host::auth::test_support::{event_child_holding, supervisor};

        let mut signed_out = MenuRuntime::new(true, 2, "Offline Player".to_owned());
        assert!(signed_out.launcher_auth_cache().is_none());
        signed_out.request_local_world_join("Offline world".to_owned(), false);
        assert!(
            signed_out
                .intents
                .join
                .as_ref()
                .is_some_and(|join| join.auth_cache.is_none()),
            "signed-out local worlds keep the unauthenticated account-core mode"
        );

        let (child, directory) = event_child_holding(&[]);
        let auth = supervisor(child, AuthState::Authenticated, true);
        let mut signed_in = MenuRuntime::new(true, 2, "Signed-in Player".to_owned());
        signed_in.auth_process = Some(auth);
        let expected = signed_in.launcher_auth_cache();
        assert!(
            expected.is_some(),
            "the authenticated fixture exposes its cache"
        );
        signed_in.request_local_world_join("Authenticated world".to_owned(), false);
        assert_eq!(
            signed_in
                .intents
                .join
                .as_ref()
                .and_then(|join| join.auth_cache.clone()),
            expected,
            "local-world joins must match the authenticated launcher core"
        );
        drop(signed_in);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn a_local_world_session_closes_the_world_when_it_ends() {
        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        let mut worlds = LocalWorlds::default();
        menu.request_local_world_join("Home".to_owned(), false);
        assert!(
            menu.intents
                .join
                .as_ref()
                .is_some_and(|join| join.local_world)
        );
        menu.sync_local_worlds(&mut worlds, false);
        assert!(menu.local_world_active, "connecting counts as live");
        assert_eq!(
            menu.view().local.progress,
            Some(Progress::connecting("Home")),
            "the loading screen's last stage is the join"
        );
        menu.intents.join = None;
        menu.sync_local_worlds(&mut worlds, false);
        assert!(!menu.local_world_active && !menu.local_world_joined);
    }

    #[test]
    fn only_a_dedicated_server_world_with_a_signed_in_host_is_joinable_and_only_while_open() {
        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        let mut worlds = LocalWorlds::default();
        menu.request_local_world_join("Home".to_owned(), true);
        assert_eq!(menu.hosted_world_address(), None, "no signed-in XUID yet");
        menu.feeds.profile.xuid = "2535400000000001".to_owned();
        assert_eq!(
            menu.hosted_world_address(),
            Some(format!(
                "{}2535400000000001",
                launcher::menu::FRIEND_ADDRESS_PREFIX
            ))
        );
        menu.request_local_world_join("Flat".to_owned(), false);
        assert_eq!(
            menu.hosted_world_address(),
            None,
            "dragonfly worlds are not hosted"
        );
        menu.request_local_world_join("Home".to_owned(), true);
        menu.sync_local_worlds(&mut worlds, false);
        menu.intents.join = None;
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(
            menu.hosted_world_address(),
            None,
            "the closed world is no longer hosted"
        );
    }

    /// Create-screen presses reach the module, and typed text lands in its form before submit.
    /// Back during a saved world's Docker probe must reach the module, or a late verdict joins it.
    #[test]
    fn back_during_the_docker_probe_reaches_the_module() {
        use launcher::local_worlds::world::{Prefs, UnavailableReason, World, WorldStatus};
        use launcher::local_worlds::{Event, Input, WorldsMenu};

        let mut worlds = WorldsMenu::default();
        worlds.apply(Event::Listed(vec![World {
            id: "saved".into(),
            name: "Saved".into(),
            game_mode: Default::default(),
            generator: Default::default(),
            difficulty: Default::default(),
            backend: bridge::Backend::Bds,
            seed: 1,
            created_unix: 0,
            last_played_unix: 0,
            size_bytes: 0,
            options: Default::default(),
            options_unavailable: false,
        }]));
        worlds.apply(Event::Prefs(
            Prefs::default(),
            WorldStatus {
                state: bridge::WorldState::Idle,
                world_id: None,
                backend: None,
                paused: false,
                pause_supported: true,
                error: None,
                setup: None,
                backend_unavailable_reason: Some(UnavailableReason::DockerMissing),
                max_players: None,
            },
        ));
        assert!(!worlds.update(Input::Play).is_empty());
        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        menu.activate(MenuAction::Navigate(MenuScreen::Play));
        menu.local_ui.view = worlds.view();
        menu.local_ui.actions.clear();
        menu.go_back();
        assert_eq!(menu.local_ui.actions, vec![LocalWorldAction::Back]);
    }

    #[test]
    fn create_screen_presses_and_text_reach_the_module() {
        let mut menu = MenuRuntime::new(true, 2, "Steve".to_owned());
        let mut worlds = LocalWorlds::default();
        menu.activate(MenuAction::Navigate(MenuScreen::Play));
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::BeginCreate));
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(menu.view().local.screen, Screen::Create);
        assert_eq!(
            menu.local_ui.name.as_str(),
            "My World",
            "the form's text loads"
        );
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::NameField));
        assert_eq!(menu.field, Some(MenuField::WorldName));
        menu.local_ui.name.set_text("Castle");
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::GameMode(
            GameMode::Creative,
        )));
        menu.sync_local_worlds(&mut worlds, false);
        let form = worlds.menu().create_form();
        assert_eq!(
            (form.name.as_str(), form.game_mode),
            ("Castle", GameMode::Creative)
        );
        assert!(menu.local_screen_open());
        menu.go_back();
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(menu.view().local.screen, Screen::List);
        assert_eq!(menu.field, None, "leaving the form drops its field");
    }
    #[test]
    fn world_options_numeric_edits_survive_losing_field_focus() {
        use launcher::local_worlds::options::WorldOption as O;
        let mut menu = MenuRuntime::new(true, 2, "Fixture".into());
        let mut worlds = LocalWorlds::default();
        menu.activate(MenuAction::Navigate(MenuScreen::Play));
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::BeginCreate));
        menu.sync_local_worlds(&mut worlds, false);
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Tab(Tab::Advanced)));
        menu.sync_local_worlds(&mut worlds, false);
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::OptionField(
            O::SleepPercentage,
        )));
        menu.local_ui
            .options
            .get_mut(&O::SleepPercentage)
            .unwrap()
            .set_text("35");
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Tab(Tab::Cheats)));
        assert_eq!(menu.field, None);
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(
            worlds.menu().create_form().options.get(O::SleepPercentage),
            35
        );
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Tab(Tab::Advanced)));
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::OptionField(
            O::SleepPercentage,
        )));
        assert_eq!(menu.local_ui.options[&O::SleepPercentage].as_str(), "35");
        menu.local_ui
            .options
            .get_mut(&O::SleepPercentage)
            .unwrap()
            .set_text("999");
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Create));
        menu.sync_local_worlds(&mut worlds, false);
        assert!(worlds.menu().form_error().is_some());
        assert!(!worlds.menu().busy());
    }
    /// Leaving a field keeps its invalid text instead of reverting to the last valid prefix.
    #[test]
    fn invalid_numeric_text_survives_losing_field_focus() {
        use launcher::local_worlds::options::WorldOption as O;
        let mut menu = MenuRuntime::new(true, 2, "Fixture".into());
        let mut worlds = LocalWorlds::default();
        menu.activate(MenuAction::Navigate(MenuScreen::Play));
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::BeginCreate));
        menu.sync_local_worlds(&mut worlds, false);
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Tab(Tab::Advanced)));
        menu.sync_local_worlds(&mut worlds, false);
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::OptionField(
            O::SleepPercentage,
        )));
        let editor = menu.local_ui.options.get_mut(&O::SleepPercentage).unwrap();
        editor.set_text("35");
        menu.sync_local_worlds(&mut worlds, false);
        let editor = menu.local_ui.options.get_mut(&O::SleepPercentage).unwrap();
        editor.set_text("355");
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Tab(Tab::Cheats)));
        assert_eq!(menu.field, None);
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(worlds.menu().view().numeric_text(O::SleepPercentage), "355");
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Create));
        menu.sync_local_worlds(&mut worlds, false);
        assert!(worlds.menu().form_error().is_some());
        assert!(!worlds.menu().busy());
    }

    /// Settings' Game section shows only while the world is played, and its presses and typed
    /// numbers change that world through the module.
    #[test]
    fn game_section_changes_reach_the_played_world() {
        use launcher::local_worlds::{
            in_world::Action, model::Event, options::WorldOption as O, world::World,
        };
        let mut menu = MenuRuntime::new(true, 2, "Fixture".into());
        let mut worlds = LocalWorlds::default();
        worlds.apply(Event::Listed(vec![World {
            options: Default::default(),
            id: "world-id".into(),
            name: "Saved".into(),
            game_mode: GameMode::Survival,
            generator: launcher::local_worlds::world::Generator::Normal,
            difficulty: Difficulty::Normal,
            backend: Backend::Bds,
            seed: 1,
            created_unix: 0,
            last_played_unix: 0,
            options_unavailable: false,
            size_bytes: 0,
        }]));
        menu.local_ui.world_id = Some("world-id".into());
        menu.local_world_joined = true;
        menu.sync_local_worlds(&mut worlds, false);
        assert!(menu.view().world_settings.is_none(), "not yet in the world");
        menu.sync_local_worlds(&mut worlds, true);
        assert!(menu.view().world_settings.is_some());
        menu.activate(MenuAction::WorldSettings(Action::Difficulty(
            Difficulty::Hard,
        )));
        menu.sync_local_worlds(&mut worlds, true);
        assert_eq!(worlds.menu().worlds()[0].difficulty, Difficulty::Hard);
        menu.screen = MenuScreen::Settings;
        menu.activate(MenuAction::WorldSettings(Action::OptionField(
            O::RespawnRadius,
        )));
        assert_eq!(menu.field, Some(MenuField::WorldOption(O::RespawnRadius)));
        assert_eq!(menu.local_ui.options[&O::RespawnRadius].as_str(), "10");
        menu.local_ui
            .options
            .get_mut(&O::RespawnRadius)
            .unwrap()
            .set_text("24");
        menu.sync_local_worlds(&mut worlds, true);
        assert_eq!(worlds.menu().worlds()[0].options.get(O::RespawnRadius), 24);
        assert_eq!(
            menu.view()
                .world_settings
                .map(|world| world.numeric_text(O::RespawnRadius)),
            Some("24".to_owned())
        );
        worlds.apply(Event::ApplyFailed {
            id: "world-id".into(),
            revision: 2,
            error: "Couldn't save the world".into(),
        });
        menu.sync_local_worlds(&mut worlds, true);
        menu.sync_local_worlds(&mut worlds, true);
        let view = menu.view().world_settings.unwrap();
        assert_eq!(view.numeric_text(O::RespawnRadius), "10");
        assert!(view.error.is_some(), "the failure reaches the Game section");
        assert_eq!(
            worlds.menu().worlds()[0].options.get(O::RespawnRadius),
            10,
            "the focused field does not automatically retry rejected text"
        );
        menu.local_ui
            .options
            .get_mut(&O::RespawnRadius)
            .unwrap()
            .set_text("24");
        menu.sync_local_worlds(&mut worlds, true);
        assert_eq!(worlds.menu().worlds()[0].options.get(O::RespawnRadius), 24);
    }

    /// Back saves an edit, so an invalid number must stop it before the last valid prefix saves.
    #[test]
    fn edit_back_refuses_an_invalid_numeric_option() {
        use launcher::local_worlds::{model::Event, options::WorldOption as O, world::World};
        let mut menu = MenuRuntime::new(true, 2, "Fixture".into());
        let mut worlds = LocalWorlds::default();
        worlds.apply(Event::Listed(vec![World {
            options: Default::default(),
            id: "world-id".into(),
            name: "Saved".into(),
            game_mode: GameMode::Survival,
            generator: launcher::local_worlds::world::Generator::Normal,
            difficulty: launcher::local_worlds::world::Difficulty::Normal,
            backend: Backend::Bds,
            seed: 1,
            created_unix: 0,
            last_played_unix: 0,
            options_unavailable: false,
            size_bytes: 0,
        }]));
        menu.activate(MenuAction::Navigate(MenuScreen::Play));
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Edit(0)));
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(worlds.menu().screen(), Screen::Edit);
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Tab(Tab::Advanced)));
        menu.sync_local_worlds(&mut worlds, false);
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::OptionField(
            O::SleepPercentage,
        )));
        let editor = menu.local_ui.options.get_mut(&O::SleepPercentage).unwrap();
        editor.set_text("35");
        menu.sync_local_worlds(&mut worlds, false);
        let editor = menu.local_ui.options.get_mut(&O::SleepPercentage).unwrap();
        editor.set_text("355");
        menu.activate(MenuAction::LocalWorld(LocalWorldAction::Back));
        menu.sync_local_worlds(&mut worlds, false);
        assert_eq!(worlds.menu().screen(), Screen::Edit);
        assert!(worlds.menu().form_error().is_some());
        assert!(!worlds.menu().busy(), "nothing was saved");
    }
}
