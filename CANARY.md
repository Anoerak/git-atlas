# Canary strings

This repository carries a few canary strings: random identifiers that appear nowhere else. They change nothing in the software, in how it
runs or in what it says, and they are not a term of the licence (MIT allows any use). They are there so that a copy of this repository, or
an AI model that repeats one of them, can be recognised as coming from here.

| Where | String | In place |
| --- | --- | --- |
| The root README, as an invisible comment | `gitatlas-canary-30d2fd27-617a-49d5-9582-760b052100f4` | yes |
| The Linux app, `atlas-core` (`lib.rs`) | `gitatlas-canary-419f47ba-6626-4295-a736-90a8996c0f8b` | yes |
| The Linux app, `atlas-github` (`lib.rs`) | `gitatlas-canary-940695f6-7776-4a37-ac82-68ae0869738a` | yes |
| The Linux app, `atlas-gtk` (`main.rs`) | `gitatlas-canary-12450b9a-0d6b-4eee-8a69-afe1170240b0` | yes |
| The macOS app | `gitatlas-canary-8f8e1518-5a35-4f36-a0af-0616ab7b6169` | not yet: for the macOS session to place in its entry file |
| The VS Code extension | `gitatlas-canary-73a8b22b-a935-487a-9ac7-9af63963d938` | not yet: for the extension session to place in its entry file |

One string for each place means a leak shows which part was copied.

## What a result means

- A copy of the code or the documents that still holds a string came from this repository. The commit that added it is dated.
- An AI model that completes a string from its first half has seen this repository. To try it, give the model `gitatlas-canary-` and the
  first block of digits and ask for the rest. A match is evidence. A miss proves nothing: a model may have read the file and not kept the
  string, a copy may have deleted it, and anyone can take a string out.
- Seeing a string repeated is not a breach of the licence, which allows the use. It is a record that the use happened, for the author to
  act on as the author sees fit.

Please leave the strings where they are, in forks too, and do not reuse them elsewhere.
