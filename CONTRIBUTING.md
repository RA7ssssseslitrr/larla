# Take part

Thank you. You do not have to be a programmer: a good text or a clear description of what went wrong is worth as much as
code. Please read the [code of conduct](CODE_OF_CONDUCT.md).

## A text

Open it in the program and choose **Propose to a library**. You need a free GitHub account. A person reads it and answers
there, in the program.

What makes a good one, and what is not accepted, is in the page of the community library
([its rules](templates/community-library/CONTRIBUTING.md)). The texts do not go in this repository: `library/` is only the
copy that the installer carries.

## A problem or an idea

[Tell us](https://github.com/RA7ssssseslitrr/larla/issues/new/choose). Everybody can read it, so leave out private
texts, keys and data of other people. A security problem goes [in private](SECURITY.md).

## A translation

The words of the program are in `crates/app-ui/locales/`, one folder for each language. Use plain words, the ones that
somebody who knows nothing about computers would use. In the screens we never say *repository*, *commit*, *push*, *fork*
or *pull request*.

## Code

For something big, open an idea first, so that nobody works for nothing.

1. Prepare your computer as the [README](README.md#build-it-from-the-source) says.
   [How it is made](docs/ARCHITECTURE.md) explains which part does what. The screens can be seen
   [without the program](crates/app-ui/README.md).
2. Write a test that fails, and then the change. Small proposals are read sooner.
3. Before sending it:

   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --exclude app-ui --all-targets -- -D warnings
   cargo clippy -p app-ui --target wasm32-unknown-unknown -- -D warnings
   cargo clippy -p app-ui --target wasm32-unknown-unknown --features demo,dev-bridge -- -D warnings
   cargo test --workspace
   cargo run -p library-cli -- check library --community
   ```

   If you change a screen, use it as a person would too: `node tests/flows.mjs`, in the
   [guide of the interface](crates/app-ui/README.md).

   To try the program without touching your own libraries, set `LIBRARY_DATA_DIR` to an empty folder. If you change how
   libraries are saved or updated, let the three people who do things at random try more:
   `RUNS=100 cargo test -p library-store --test three_people`.
4. Open a pull request to the main branch. The same checks run there on Windows, macOS and Linux.

What we ask of the code:

- **What comes from a file, the internet or the screens can be wrong or hostile.** It never stops the program, it is never
  executed, and Rust checks it even if the screen already did.
- The screens only do what is in `crates/app-shared/src/api.rs`. Rust answers with codes, and the sentences are in
  `locales`, in the four languages.
- `library-core` does not touch the disk or the internet.
- Few dependencies, all looked after by somebody, with a license that [deny.toml](deny.toml) accepts.
- Simple English, and comments only to say why.
- No keys or data of real people, not even in a test. Invent them, and make it plain that they are invented. An invented
  key is written also in [.gitleaks.toml](.gitleaks.toml), or the check of the secrets stops.
- A new connection to the internet goes also in [Privacy](docs/PRIVACY.md).

## License

What you send is shared with the license of the project: [MIT](LICENSE) for the code, [CC BY 4.0](LICENSE-CONTENT) for the
texts. You keep your rights over it. Send only what is yours, or what its license allows, and say where it comes from.
