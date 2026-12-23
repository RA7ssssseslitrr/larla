# AI programs

What the program does when you connect it to an AI, and where it puts a skill or an assistant when you install it.

## Before anything

- **The connection is off** until you turn it on in **AI programs**, and there you choose which libraries it opens.
- It works inside your computer: the AI program starts this one and they talk to each other. No port is opened, and
  the connector does not use the internet. What the AI reads does go to the company of that AI.
- **Before changing a file of another program, a copy of it is kept**, in `settings-copies/<program>/` inside the folder of
  this program ([where it is](PRIVACY.md#what-the-program-keeps-and-where)), with the last two of each one. It is not beside
  the original, because these files can have keys of yours and some people send that folder somewhere.
- Only our entry changes: your comments, your order and the rest stay. A file that cannot be understood, or that another
  program changed at that moment, is left alone. If the file is a link, the link stays.
- Disconnecting takes out our entry and nothing else. Close and open the AI program after each change.
- Only a program that is on this computer can be connected: its folder has to be there.

## What an AI can do

- **Read** the libraries that you opened, and nothing of the others: it cannot even know that they are there. The secret
  keys that this program recognizes are covered before they go out, and what a person does not see (hidden letters, HTML
  comments) is taken out. What is covered finds nothing either, so it cannot be guessed by asking many times.
- **Write** only if you choose a library for it, and only one that lives on this computer and nowhere else: «My library» or
  another one that you have not shared. In a shared one it would leave with the next update without anybody having seen
  it. If you share the library later, AIs stop writing in it.
- It never deletes, and what it corrects leaves the text of before among the versions.
- All the AIs together save at most 60 items in an hour, new or corrected.
- **What an AI wrote is not yours until you say so.** It is marked until you look at it and say that it is fine, or change
  it yourself. Meanwhile it cannot be installed, the other AIs are told, and it does not leave this computer: sharing the
  library, or proposing that text, stops there until you look at it or say that it can go as it is.

## The path of the program

What is written in the settings of the others is the full path of this program. Here it is `<program>`:

| System | Usual path |
| --- | --- |
| Windows | `C:\Users\you\AppData\Local\Larla\larla.exe` |
| macOS | `/Applications/Larla.app/Contents/MacOS/larla` |
| Linux | `/usr/bin/larla` |

If you move the program, connect it again.

## Which file changes

| Program | File |
| --- | --- |
| Claude Desktop | Windows: `%APPDATA%\Claude\claude_desktop_config.json`. If it comes from the Microsoft Store: `%LOCALAPPDATA%\Packages\Claude_…\LocalCache\Roaming\Claude\claude_desktop_config.json`<br>macOS: `~/Library/Application Support/Claude/claude_desktop_config.json`<br>Linux: `~/.config/Claude/claude_desktop_config.json` |
| Claude Code | none: you paste a command |
| Codex | `~/.codex/config.toml` |
| Cursor | `~/.cursor/mcp.json` |
| Gemini CLI | `~/.gemini/settings.json` |
| GitHub Copilot CLI and Visual Studio Code | `~/.copilot/mcp-config.json`, the same for the two |

Copilot reads the same file in the terminal and in Visual Studio Code, so connecting or disconnecting one of the two does it
in both. The file that Visual Studio Code has of its own (`Code/User/mcp.json`) is not touched: it is of the way of
working that it is leaving behind.

If you told one of them to keep its things in another place, that place is used: `CLAUDE_CONFIG_DIR`, `CODEX_HOME`,
`GEMINI_CLI_HOME` (its `.gemini` folder goes inside), `COPILOT_HOME` (`$COPILOT_HOME/mcp-config.json`) and, on Linux,
`XDG_CONFIG_HOME`.

## What is written

**Claude Desktop, Cursor and Gemini CLI**

```json
{
  "mcpServers": {
    "larla": {
      "command": "<program>",
      "args": ["mcp"]
    }
  }
}
```

**GitHub Copilot CLI and Visual Studio Code**

```json
{
  "mcpServers": {
    "larla": {
      "type": "local",
      "command": "<program>",
      "args": ["mcp"],
      "tools": ["*"]
    }
  }
}
```

If it is connected from Visual Studio Code, `type` says `stdio`, which means the same for the two.

**Codex**

```toml
[mcp_servers.larla]
command = "<program>"
args = ["mcp"]
```

**Claude Code** changes its own settings while it works, so nothing is written there. Paste this in a terminal:

```sh
claude mcp add --scope user larla -- <program> mcp
claude mcp remove --scope user larla   # to take it away
```

If your libraries are not in the usual place (`LIBRARY_DATA_DIR`), the entry says that place too, in `env`: the AI program
does not know it. An entry that names another folder is not counted as connected: that AI goes on reading the libraries of
the other folder, with what is open there, until you connect it again. Then the variable is changed, or taken out if it is
no longer needed.

**Any other program** that takes MCP servers of the kind «stdio»: the first text, or `<program>` as the command and
`mcp` as its argument.

## Where skills and assistants go

| Program | Skills | Agents |
| --- | --- | --- |
| Claude Code | `~/.claude/skills/<name>/` | `~/.claude/agents/<name>.md` |
| Codex, Cursor, Gemini CLI, GitHub Copilot CLI | `~/.agents/skills/<name>/` | copy the text |
| Claude Desktop, Visual Studio Code | not from here yet: save it as a file and add it there | copy the text |

- `~/.agents/skills` is one folder that several programs read. A skill that you install for one of them is seen by all.
- Only from a library that you trust, because an AI obeys what it reads there. And what an AI wrote, only after you say that
  it is fine.
  Saving a skill as a file, to add it yourself in another program, does not ask for either: read it first.
- If you changed the installed files by hand, the program asks before replacing them. It never writes over something
  that it did not put there.
- You are told when the library has something newer than what is installed. Also when this program learns to break one more
  order of those of below: what was installed before needs to be put again.
- If the AI program already has a skill or an agent of its own with that name, you are told: one of them hides the other.
- Taking a skill away sends it to the trash. So does putting it again when it has another name: the one with the old name
  goes.

What is installed is what you read, and not always letter by letter what is in the library:

- The first lines of a skill or an assistant (its `description` and, in a skill, its `compatibility`) are read by the AI program
  in every conversation, also if you never use it. In a skill the first one is when to use it, and not the description of
  its card. The page of the item has the two exactly as they will be written, and they go through the same checks as the text.
- The help for you (`## How to use it`), the hidden letters and the HTML comments are taken out.
- **What would run or open by itself does not work any more.** Some programs run `` !`command` `` or read `@~/file` as soon
  as they load the text: both are written so that they are only text.
- What gives permissions or changes how the AI program works (`allowed-tools`, `hooks`, `model`…) is never written. An
  agent of Claude Code gets the limits of the permissions that it declares.
- Beside a skill go only its files of text. Those that are not a text stay out, and also the ones that some program looks
  for by their name and obeys: another `SKILL.md`, `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `hooks.json`, `mcp.json`,
  `openai.yaml`, hidden files and others like them.
- For Claude Code, `$1` is written `\$1`: it would put there what you write after the name of the skill.

## What was checked

These places were compared with what each project publishes, on 23 December 2026. AI programs change often: if
something no longer works, [tell us](https://github.com/RA7ssssseslitrr/larla/issues/new/choose).

| Program | Checked against | Result |
| --- | --- | --- |
| Claude Desktop | [guide of MCP](https://modelcontextprotocol.io/docs/develop/connect-local-servers) | file and text. The folder of the Microsoft Store is not in that guide |
| Claude Code | [connectors](https://code.claude.com/docs/en/mcp), [skills](https://code.claude.com/docs/en/skills), [agents](https://code.claude.com/docs/en/sub-agents) | command and folders |
| Codex | [its source code](https://github.com/openai/codex) | file, name of the list and folder of skills |
| Cursor | nothing | not checked: its documentation could not be opened that day |
| Gemini CLI | [connectors](https://github.com/google-gemini/gemini-cli/blob/main/docs/tools/mcp-server.md), [skills](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/skills.md) | file, text and folder of skills |
| GitHub Copilot CLI | [connectors](https://docs.github.com/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers), [skills](https://docs.github.com/copilot/concepts/customizations/agent-skills) | file, text and folder of skills |
| Visual Studio Code | [reference](https://github.com/microsoft/vscode-docs/blob/main/docs/agents/reference/mcp-configuration.md) | file. It calls its own `mcp.json` the old way and recommends the file of GitHub Copilot CLI, which is the one that is used |

The documentation was read. Connecting each of these programs for real, on each system, is not done yet.
