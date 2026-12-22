# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.18.0] - 2026-12-22

### Removed

- ⚠️ Intel macOS is no longer supported; releases no longer include a `darwin_amd64` binary, and `install.sh` exits with an error on Intel Macs

### Fixed

- Requests send a `rw/<version>` `User-Agent`, so environments such as QA return the API response instead of the web app's HTML
- `rw config doctor` fails the `api` check when a successful response is not JSON

## [0.17.1] - 2026-12-22

### Fixed

- `rw update` installs the newest release even when it is a new minor version, instead of reinstalling the latest patch of the current minor version

## [0.17.0] - 2026-12-18

### Added

- `rw events --event <event>` filters by an event group (e.g. `ProgramEvent`) or a single event type (e.g. `ActionCreated`); repeatable
- `rw events --resource-name <name> --resource-id <uuid>` filters events by resource

### Changed

- ⚠️ `rw events --name` is replaced by `--event`
- ⚠️ `rw events --resource` is replaced by `--resource-name` and `--resource-id`, which must be used together
- ⚠️ `rw events --patient` is renamed to `--patient-id`

## [0.16.0] - 2026-12-06

### Added

- `rw events --patient <uuid>` filters events by patient

### Changed

- ⚠️ `rw events` takes the event type as a repeatable `--name` option instead of a positional argument; omitting it lists events of every type

## [0.15.0] - 2026-12-01

### Added

- `rw events <name>` lists events of a type, newest first, with `--start`, `--end`, `--resource`, `--limit` (default 25), and `--cursor` for paging

### Security

- Updated `quinn-udp` and `rustix` to address RUSTSEC-2026-0538 and RUSTSEC-2026-0486

## [0.14.1] - 2026-10-26

### Fixed

- `rw api -f` request bodies now default to `Content-Type: application/vnd.api+json`, which JSON:API routes require; a `Content-Type` passed with `-H` still wins

## [0.14.0] - 2026-10-09

### Added

- Client credentials authentication for non-interactive use: `rw config profile auth <name> --client-id <id> [--client-secret <secret>]` stores credentials that `rw` exchanges for an access token and renews automatically

## [0.13.0] - 2026-08-06

### Added

- Global `-g`/`--stage` flag to override the active profile's configured stage for a single invocation

### Removed

- ⚠️ `rw api --jq`/`-q` is removed; pipe output to an external `jq` instead

## [0.12.0] - 2026-04-28

### Added

- `rw actions trace <uuid>` — surface workspace misalignment for an action

## [0.11.0] - 2026-04-28

### Added

- `rw config doctor` — setup diagnostics for verifying CLI configuration

## [0.10.1] - 2026-04-28

### Fixed

- `jsonapi`: default `Resource` relationships to `serde_json::Value`

## [0.10.0] - 2026-04-27

### Added

- Global `-A`/`--auth=<name>` flag to override the credential-source profile for a single invocation; `--profile` continues to control organization, stage, base URL, and defaults

## [0.9.0] - 2026-04-08

### Added

- `rw skills install` — install an agent skill from a URL or local path
- `rw artifacts list` — list all artifacts
- `rw clinicians show` — show a clinician by UUID or email

## [0.8.0] - 2026-04-07

### Added

- `rw teams list` — list all teams
- `rw teams show` — show a team by UUID
- `rw roles list` — list all roles
- `rw roles show` — show a role by UUID
- `rw workspaces list` — list all workspaces
- `rw workspaces show` — show a workspace by UUID
- `rw config` supports default config values

## [0.7.0] - 2026-04-05

### Changed

- ⚠️ `rw clinicians assign` is renamed to `rw clinicians grant`

### Added

- `rw clinicians assign` — assign a clinician to a team by UUID or email
- `rw clinicians register` — register a new clinician by email and name
- `rw clinicians update` — update a clinician attribute by UUID, email, or "me"

## [0.6.0] - 2026-04-05

### Added

- `rw api` supports dot-path keys for `--field` (e.g. `--field data.attributes.name=Alice`)

## [0.5.0] - 2026-03-31

### Changed

- ⚠️ `rw profiles`, `rw profile`, and `rw basic set` commands are replaced by `rw config profile *`
  - `rw config profile list` — list all configured profiles
  - `rw config profile show` — show the active profile
  - `rw config profile use <name>` — set default profile
  - `rw config profile add <name>` — add a profile (new `--use` flag sets it as default)
  - `rw config profile rm <name>` — remove a profile
  - `rw config profile set <name>` — update organization or stage for a profile
  - `rw config profile auth <name>` — store basic auth credentials for a profile
- ⚠️ `rw basic set` is replaced by `rw config profile auth <name>`

### Added

- `rw config updates show` — show current auto-update setting
- `rw config updates enable` — enable automatic updates
- `rw config updates disable` — disable automatic updates

## [0.4.1] - 2026-03-31

### Fixed

- Record version change after update

## [0.4.0] - 2026-03-30

### Added

- Version check on startup notifies when a newer release is available
- Automatic self-update via `rw update`

## [0.3.1] - 2026-03-30

### Fixed

- Clinician prepare refers to team name not abbreviation

## [0.3.0] - 2026-03-30

### Changed

- Auth cache files are now stored as `auth/{profile}.json` (previously `auth/{org}-{stage}.json`)

### Added

- One-time migration on first run automatically renames existing auth files to the new format

## [0.2.0] - 2026-03-30

### Added

- Config directory can now be set at runtime
- Clinician commands: `enable`, `disable`, `assign`, and `prepare`
- Basic auth commands: `set`

## [0.1.0] - 2026-03-29

### Added

- Initial release of the `rw` CLI tool

[Unreleased]: https://github.com/RoundingWell/app-cli/compare/0.18.0...main
[0.18.0]: https://github.com/RoundingWell/app-cli/compare/0.17.1...0.18.0
[0.17.1]: https://github.com/RoundingWell/app-cli/compare/0.17.0...0.17.1
[0.17.0]: https://github.com/RoundingWell/app-cli/compare/0.16.1...0.17.0
[0.16.0]: https://github.com/RoundingWell/app-cli/compare/0.15.0...0.16.0
[0.15.0]: https://github.com/RoundingWell/app-cli/compare/0.14.1...0.15.0
[0.14.1]: https://github.com/RoundingWell/app-cli/compare/0.14.0...0.14.1
[0.14.0]: https://github.com/RoundingWell/app-cli/compare/0.13.0...0.14.0
[0.13.0]: https://github.com/RoundingWell/app-cli/compare/0.12.0...0.13.0
[0.12.0]: https://github.com/RoundingWell/app-cli/compare/0.11.0...0.12.0
[0.11.0]: https://github.com/RoundingWell/app-cli/compare/0.10.1...0.11.0
[0.10.1]: https://github.com/RoundingWell/app-cli/compare/0.10.0...0.10.1
[0.10.0]: https://github.com/RoundingWell/app-cli/compare/0.9.0...0.10.0
[0.9.0]: https://github.com/RoundingWell/app-cli/compare/0.8.0...0.9.0
[0.8.0]: https://github.com/RoundingWell/app-cli/compare/0.7.0...0.8.0
[0.7.0]: https://github.com/RoundingWell/app-cli/compare/0.6.0...0.7.0
[0.6.0]: https://github.com/RoundingWell/app-cli/compare/0.5.0...0.6.0
[0.5.0]: https://github.com/RoundingWell/app-cli/compare/0.4.1...0.5.0
[0.4.1]: https://github.com/RoundingWell/app-cli/compare/0.4.0...0.4.1
[0.4.0]: https://github.com/RoundingWell/app-cli/compare/0.3.1...0.4.0
[0.3.1]: https://github.com/RoundingWell/app-cli/compare/0.3.0...0.3.1
[0.3.0]: https://github.com/RoundingWell/app-cli/compare/0.2.0...0.3.0
[0.2.0]: https://github.com/RoundingWell/app-cli/compare/0.1.0...0.2.0
[0.1.0]: https://github.com/RoundingWell/app-cli/releases/tag/0.1.0
