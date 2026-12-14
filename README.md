# EVO Launcher

> NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.
> EVO Launcher is an independent community fork of Cinnabar and is not affiliated with Mojang or Microsoft.
> Minecraft is a trademark of Microsoft Corporation; its code and assets belong to Mojang and Microsoft
> under the [Minecraft EULA](https://www.minecraft.net/eula).

> [!WARNING]
> EVO Launcher inherits a client that is still in development. Its movement and combat may not yet
> match the official client exactly, so server anticheats may flag you and some servers may ban
> you. Play on servers at your own risk.

EVO Launcher is built on Cinnabar, an independent Minecraft: Bedrock Edition client. The game
client is written in Rust with Bevy/wgpu, while a Go core handles Xbox sign-in and network
transports. This fork keeps the upstream engine and license notices while EVO-specific packaging
and device validation are prepared.

**Fork status:** The app name and Windows/Android installation identities are separated from
Cinnabar. The supplied EVO LAUNCHER wordmark is used by the startup screen and the in-menu title
slot. Native app icons and installer artwork use the companion EVO block icon. In-game Home, Play and Settings layouts are still
inherited upstream and are being adapted in later launcher work. EVO release packages have not
yet been built or published.

The following images show inherited upstream gameplay, not the final EVO in-game menu design.

<img width="1282" height="752" alt="Upstream Cinnabar client in game" src="https://github.com/user-attachments/assets/ca040799-e00e-4a6e-85f8-a0e28af6ea72" />

| | |
| --- | --- |
| <img alt="Sunset with a shader pack" src="https://github.com/user-attachments/assets/25a2e8fa-23d8-4aeb-8e80-aca9d09dcee3" /> | <img alt="Moonlit river with a shader pack" src="https://github.com/user-attachments/assets/c0a8cdd8-03f2-4188-ae3c-36f516260060" /> |
| <img alt="Light shafts in a cave with a shader pack" src="https://github.com/user-attachments/assets/1622104f-7ea2-4dde-a433-219a5f09103b" /> | <img alt="PvP on iOS" src="https://github.com/user-attachments/assets/b6135da0-ff6a-4b75-ade0-56439be56ca0" /> |

## What you need

**Your own copy of Minecraft.** EVO Launcher is for players who own the game. It ships no Minecraft
files: on first launch it downloads Mojang's public resource pack after you accept the Minecraft
EULA.

## Download

There are no EVO Launcher release builds in this fork yet. The upstream Cinnabar downloads are not
EVO builds and should not be installed as EVO Launcher. Once the Windows and Android packages pass
their platform checks, their release files will be published in this repository.

No sound? See [docs/audio-troubleshooting.md](docs/audio-troubleshooting.md).

## Build and run

```sh
make play
```

This fetches the vanilla assets, builds the Go core and opens the launcher. Sign in with the
Microsoft device code; the token stays in `.local/auth/`, so never share or commit it. Use
`make play PROFILE=release` for an optimised build, and `make help` for every target.

On Debian/Ubuntu, install `libwayland-dev` and `libudev-dev` first.

## Inherited features

The current Cinnabar baseline includes these additions to vanilla behaviour:

| Feature | What it does |
| --- | --- |
| **Performance** | Frame pacing, latency and chunk streaming built to beat vanilla. |
| **Debug overlay** | The configurable F3 overlay reports FPS, rolling attack CPS and world/render diagnostics. |
| **Motion blur** | Optional camera motion blur with Off, Low, Medium and High quality; disabled by default. |
| **1.12 PvP feel** | Ships with Bedrock 1.12-style combat visuals: the classic attack swing, hurt flash, enchantment glint and view bob, plus Java-style first-person hand sway and nametags. |
| **Live resource packs** | Add, remove or reorder packs without leaving the world. |
| **Multi-account manager** | Sign in with several Microsoft accounts and switch between them from the launcher, no signing out. |
| **Custom skins** | Import custom-geometry (4D/5D) skins and skin packs. See [docs/custom-skins.md](docs/custom-skins.md). |
| **Discord** | Rich presence and friend integration are inherited. The community invite still points to the upstream Cinnabar server and must be replaced before an EVO public release. See [docs/discord.md](docs/discord.md). |
| **Cinnabar network integration** | The protocol support is inherited, but EVO does not start the Cinnabar API connection by default. Player badges, Cinnabar release notices and shared Cinnabar presence are therefore disabled in EVO test builds. See [docs/cinnabar-api.md](docs/cinnabar-api.md) for the upstream protocol that remains in the source tree. |
| **Mods** *(preview)* | Personal WebAssembly mods with reload and explicit grants, plus paired server/client mods with declared blocks, items and typed messages. Start with [the mod guide](docs/modding/src/appendix/paired-mods.md); server client-code execution currently requires the developer switch. |
| **JSON-UI editor** | Preview and edit pack UI exactly as Cinnabar renders it, at [jsonui.cinnabar.gg](https://jsonui.cinnabar.gg/). |
| **Figma to JSON-UI** | A Figma plugin that turns a frame into a JSON-UI screen and resource pack. [Download it](https://jsonui.cinnabar.gg/figma-plugin.zip), or see [tools/figma-plugin](tools/figma-plugin/README.md). |

## How it works

```text
EVO Launcher (Rust, Bevy/wgpu) ── local socket ── bedrock-core (Go)
                                                        ├─ RakNet ──── servers
                                                        └─ NetherNet ─ Realms and friend worlds
```

The inherited Rust client owns everything you see and play. The Go core owns Xbox sign-in,
encryption and the network transports. The target game version is pinned in `assets/bedrock-target.json`.

Built on these libraries:

| Library | Used for |
| --- | --- |
| [protocolgen](https://github.com/cinnabar-mc/protocolgen) | Generates the Bedrock packet codec vendored in `crates/protocol/vendor`. |
| [Axolotl Stack](https://github.com/axolotl-stack/axolotl-stack) | Jolyne (client session library), whose raw packet entries and spawn sequence `crates/protocol` adapts. MIT; see `THIRD_PARTY_NOTICES.md`. |
| [gophertunnel](https://github.com/Sandertv/gophertunnel) | Bedrock login, encryption, resource packs and the packet relay. |
| [go-raknet](https://github.com/Sandertv/go-raknet) | RakNet transport to servers, plus server-list pings. |
| [go-nethernet](https://github.com/df-mc/go-nethernet) | WebRTC transport for Realms and friend worlds. |
| [go-xsapi](https://github.com/df-mc/go-xsapi) | Xbox Live identity, friends, presence and signaling. |
| [go-playfab](https://github.com/df-mc/go-playfab) | PlayFab sign-in and the menu catalog (featured servers). |
| [dragonfly](https://github.com/df-mc/dragonfly) | Checkout-only server and mod development tools in `tools/localserver`; player worlds use BDS. |

Crate-by-crate layout: [docs/architecture/workspace.md](docs/architecture/workspace.md).
Benchmarks: [docs/benchmarks.md](docs/benchmarks.md).
Roadmap: [plan.md](plan.md).
EVO-specific feature roadmap: [docs/evo-features.md](docs/evo-features.md).
Change history: [CHANGELOG.md](CHANGELOG.md).

## Contributing

Open pull requests against `main`, the default and release branch. Before pushing, check only what
your change affects:

```sh
cargo run -p devtool --locked -- verify-affected --base origin/main
```

Contributor rules are in [AGENTS.md](AGENTS.md) and [docs/agents/](docs/agents/).

## License

[PolyForm Noncommercial 1.0.0](LICENSE). Contact the maintainers for a commercial license.
Third-party code and assets keep their own licenses; see
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
