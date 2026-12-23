# dev-bridge

The real program without windows, behind a small web server that only this computer can reach. It serves to see the
interface in a browser while it is being written, and to test it whole with Playwright. It is never shipped.

```sh
cd crates/app-ui && trunk build --features dev-bridge && cd ../..
cargo run -p dev-bridge -- --page crates/app-ui/dist --github
# open http://127.0.0.1:8790/?bridge=http://127.0.0.1:8790
```

With `trunk serve --features dev-bridge` the page is at `http://127.0.0.1:8080/?bridge=http://127.0.0.1:8790`.

| Option | What it does |
| --- | --- |
| `--data <folder>` | where the libraries live; without it, a temporary folder that disappears at the end |
| `--port <number>` | 8790 by default; 0 takes a free one. The first line that it prints is the address |
| `--page <folder>` | also serves the interface, with the content policy of the program |
| `--language <es-ES>` | the language of the system |
| `--no-keychain` | a computer without a place for passwords |
| `--update <9.0.0>` | there is a newer version of the program, that it can bring by itself |
| `--github` | a pretend GitHub on this computer. Without it, the program talks to the real one |

| Request | What it does |
| --- | --- |
| `POST /order` `{"name": …, "data": …}` | an order. Status 200 brings the answer; any other, an `ApiError` |
| `POST /order?window=quick` | the same, given by the quick window |
| `POST /dialogs` `[{"files": ["/a.md"]}, {"folder": "/b"}, {"save": "/c.md"}, {"save_in": "/d"}, "cancel"]` | what the person will answer to the next dialogs, in order. Without an answer prepared, a dialog is cancelled |
| `GET /seen` | what the program did outside its window: opened, copied, revealed, thrown away, dialogs, notices, updated |
| `DELETE /seen` | forgets it |
| `POST /github/answers` `{"line": "GET /api/user", "status": 200, "json": …, "headers": {…}}` | how GitHub will answer to that request; it replaces what was prepared for it |
| `POST /github/repository` `{"name": "acme/team"}` | an empty repository, ready to receive a library, and its page in the API |
| `GET /github` | what was asked to GitHub |

With `--github` there is already an account, `acme`: sign in with the token `gho_made_up_secret_for_the_tests` and share a
library with the name `team`.

Nothing here touches the real files of the person: the programs of AI are looked for in `<data>/home` and what is thrown
away goes to `<data>/trash`.
