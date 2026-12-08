# Share a host's copy of Yjs: decisions

## Method

Each check installs the package into an empty project outside this repository, beside a host's own Yjs, with npm 11.20.0 or pnpm 11.17.0. A Node program there then does three things:

- It imports `yjs` and the package's `collab-deps`, and compares their `Y.Doc`.
- It records whether Yjs warned "Yjs was already imported".
- It connects two replicas to the demo's `collab-server.ts` with `connect`, edits a text node in one, and waits up to 10 seconds for the other to show the edit.

The document is `fixtures/generated/simple-paragraphs.docx`. The checks were run on 2026-12-09.

| Package | Manager | Host's Yjs | One copy | Warned | Edit arrived |
| --- | --- | --- | --- | --- | --- |
| `0.1.1` from npm | npm | 13.6.30 | no | yes | no |
| `0.1.1` from npm | pnpm | 13.6.30 | no | yes | yes |
| this change, packed | npm | 13.6.30 | yes | no | yes |
| this change, packed | pnpm | 13.6.30 | yes | no | yes |
| this change, packed | npm | 13.6.8, with `y-protocols` 1.0.6 | yes | no | yes |
| this change, packed | pnpm | 13.6.8, with `y-protocols` 1.0.6 | yes | no | yes |
| this change, packed | npm | none | yes | no | yes |
| this change, packed | pnpm | none | not compared | no | yes |

- **Why 0.1.1 fails under npm.** npm put the host's 13.6.30 at the top of `node_modules`, and the Hocuspocus provider resolved it there. The editor's 13.6.33 was nested under the package, and `collab.ts` made its `Y.Doc` from that copy. Under pnpm, the provider and the editor both resolved 13.6.33, so the room still shared, beside the host's own copy.
- **Why one row was not compared.** pnpm lets a project import only the packages it lists. A host that lists no Yjs cannot import `yjs`, so it has no copy to compare. pnpm installed one Yjs, 13.6.33.

The same change was also packed with `yjs` `^13.6.8` and `y-protocols` `^1.0.6` as ordinary dependencies, in place of peer ones, and installed without running the program:

| Ranges as | Host's Yjs | npm | pnpm |
| --- | --- | --- | --- |
| dependencies | 13.6.30 | one copy, 13.6.30 | one copy, 13.6.30 |
| dependencies | 13.6.7 | two copies, installed without a warning | two copies, installed without a warning |
| peer dependencies | 13.6.7 | install refused with `ERESOLVE` | one copy, 13.6.7, with a warning about peer dependencies |

## Decisions

### D1 — Yjs and `y-protocols` are peer dependencies

The package names `yjs` `^13.6.8` and `y-protocols` `^1.0.6` as peer dependencies, as it names React. Its own checks and the demo use 13.6.33 and 1.0.7, now as development dependencies.

- **Peers, not caret dependencies.** Both give one copy to a host whose Yjs is in range. They differ for a host whose Yjs is not, as the second table shows. A caret range then installs a second copy without a word, and under npm that copy stops a shared room from sharing. A peer dependency makes npm refuse the install, and pnpm warn, so the host hears of it when it installs.
- **The ranges are the provider's.** The Hocuspocus provider declares the same two peer ranges. The editor's own code makes a `Y.Doc` and nothing else from Yjs, and imports nothing from `y-protocols`. The floor was checked: 13.6.8 with 1.0.6 shares a room under npm and pnpm.
- **A host without Yjs still works,** where its package manager installs peer dependencies. npm and pnpm do by default. Yarn 1, and npm with `--legacy-peer-deps`, leave them to the host, which then adds both packages itself.
- **`collab-deps` stays.** It still gives a host Yjs and the provider without the host listing them. Removing it would break a host that imports it.
- **The change releases as `0.2.0`.** It breaks two kinds of host that work on `0.1.1`, and below `1.0.0` a change that breaks a host raises the second number ([00016 D1](../00016-published-editor-package/spec.md)):
  - A host with no Yjs, whose package manager does not install peer dependencies. With npm's `--legacy-peer-deps`, or with Yarn 1.22.22, importing `collab` from `0.1.1` works, and from this change fails with `ERR_MODULE_NOT_FOUND: Cannot find package 'yjs'`. Yarn 1 warns of the unmet peer dependency when it installs; npm says nothing.
  - A host whose Yjs is outside `^13.6.8`. npm now refuses its install.
- **No check guards the peer dependencies.** Nothing in `moon check --all` fails if Yjs moves back into `dependencies`. A guard would have to pack the package and install it from npm into a project outside the workspace, which needs the network. That costs more than the risk, since the manifest changes rarely and a reviewer reads it. Build such a check if the package's dependencies start changing often.

What would overturn this: a host whose package manager neither installs peer dependencies nor lets the host add them. Or a Yjs release in range that the editor's shared rooms cannot use.
