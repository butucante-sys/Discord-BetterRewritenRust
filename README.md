# Discord Rust

This repository tracks the installer and Sunbird source at specific Git commits.

| Component | Source |
| --- | --- |
| `phoenix-installer` | [Installer maintained in this account](https://github.com/butucante-sys/phoenix-installer) |
| `sunbird` | [Sunbird upstream](https://github.com/sunbird-tools/sunbird) |

The `folder @ commit` links on GitHub open the exact revisions recorded by this project. Each component keeps its own Git history.

## Clone the source

```powershell
git clone --recurse-submodules https://github.com/butucante-sys/Discord-BetterRewritenRust.git
```

## Commit changes

Open the component folder as a local repository in GitHub Desktop and commit the changes there first. To share a component update, push that commit to the component’s published repository, then commit the updated submodule reference in this repository. The parent commit records the new revision.
