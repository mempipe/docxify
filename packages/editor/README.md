# @mempipe/docxify-editor

The browser editor for DOCX, as a package. It wraps the engine's WebAssembly module, lays a document out on pages as Word does, and lets people edit on the pages, alone or together.

It is published to npm:

```bash
npm install @mempipe/docxify-editor
```

The published package holds the built modules, their types, the stylesheet and the WebAssembly module, so a host needs no Rust toolchain. The [demo's README](../../apps/demo/README.md) says what the editor does.

## The React component

`DocxEditor` is the editor with its interface: the pages, a toolbar, the popups an edit asks for, a toast for what the editor refuses, and a status bar.

```tsx
import { alone } from "@mempipe/docxify-editor/collab";
import { loadDocxEngine } from "@mempipe/docxify-editor/engine";
import { DocxEditor } from "@mempipe/docxify-editor/react";
import "@mempipe/docxify-editor/styles.css";

const engine = await loadDocxEngine();
const session = alone(engine, bytes, { refused() {} }, () => {});

<DocxEditor session={session} user={{ name: "Ada" }} defaultMode="edit" />;
```

- The host makes the session with `alone` or `connect`, and frees its replica when done.
- `styles.css` is the one stylesheet to load. The component brings the pages' own rules itself.
- A host may mount the component, unmount it and mount it again on the same session, as React's Strict Mode does.
- The component fills its parent, so the parent needs a height.

| Prop | What it does |
| --- | --- |
| `session`, `user` | The document, and the name that goes on comments and tracked changes |
| `mode`, `defaultMode`, `onModeChange` | `"edit"`, `"suggest"` or `"view"`. Pass `mode` to hold it yourself, or `defaultMode` to let the editor hold it |
| `modeLocked` | Hides the mode switch, so the person stays in the host's mode |
| `onFollowLink` | Called in place of opening a followed link in a new tab |
| `onNotice` | Called with everything the editor says in a toast, such as why it refused an edit |
| `onSurface`, `onError` | The pages are ready or gone, or the document could not be shown |
| `fonts` | The address the fonts are served under, when it is not the default. See [What a host provides](#what-a-host-provides) |

### View-only

In `"view"` mode nothing changes the document. The session refuses `apply`, `undo` and `redo`, which every change passes through, so no key, paste, drop or button gets past it. The pages show no caret. Selecting, copying, following a link with a click, and reading balloons still work.

A session the server made read-only has `canEdit` false. It stays view-only whatever asks it to edit, and the component then shows Viewing with no mode switch, whatever `mode` says. A host need not lock anything itself.

### Colours for people

A person's colour comes from their name, by `authorColor`. A host that wants its own colours passes `palette` to `alone` or `connect`. That one palette then colours the person's balloons, the shading of their comments, their caret, and their entry in `Presence`.

### Styling

The controls are [Base UI](https://base-ui.com)'s, which have no look of their own. The package's `styles.css` gives them a layout and a plain look. A host changes the look from outside the package:

- **Custom properties.** Colours, fonts, the radius and the shadow are `--docxify-*` properties, such as `--docxify-surface`, `--docxify-text`, `--docxify-accent` and `--docxify-font`. `styles.css` lists them all at its top. Set them on `:root`, because popups are drawn outside the editor's element.
- **Class names.** Each part has a class, such as `docxify-toolbar`, `docxify-button`, `docxify-menu`, `docxify-popup`, `docxify-toast` and `docxify-status`. Base UI's state attributes, such as `data-disabled`, `data-pressed` and `data-highlighted`, are on the elements.
- **Names.** Each control carries a `data-docxify` name, such as `bold`, `style` or `linkurl`, for a host's styles and tests.
- **The pages.** `--docxify-canvas`, `--docxify-markup`, `--docxify-page-shadow`, `--docxify-balloon`, `--docxify-balloon-outline` and `--docxify-balloon-radius` style what is around the page and the balloons beside it. The page itself is the document's.

The demo's `web/theme.css` is a worked example.

## Modules

Without the component, a host builds its own interface on the modules. Import a module by its name:

```ts
import { loadDocxEngine } from "@mempipe/docxify-editor/engine";
import { Surface, SURFACE_CSS } from "@mempipe/docxify-editor/surface";
import { alone, connect } from "@mempipe/docxify-editor/collab";
```

| Module | What it holds |
| --- | --- |
| `engine` | `loadDocxEngine`, a typed wrapper over the WebAssembly module |
| `types`, `wire.generated` | The types of commands and inspections. `wire.generated` is generated from the Rust types |
| `model` | One ProseMirror document for each story, built from the engine's inspection |
| `blocks`, `lines`, `paginate`, `markup` | The layout, a stage in each: blocks, lines, pages, and the balloons beside a page |
| `borders` | The lines of each border style, and the room they take |
| `measure` | Text measurement behind an interface, with a fixed measurer for tests |
| `numbering` | List and note numbers, formatted by the engine |
| `fonts` | Which face draws each font family, and loading those faces |
| `paint` | Drawing the pages |
| `editor` | `createEditor`: a ProseMirror view whose every edit becomes engine commands |
| `surface` | `Surface`: the pages, with the views that take the keyboard |
| `collab` | `alone` and `connect`: a session that edits through a replica, by itself or shared through a Hocuspocus server |
| `colors` | `authorColor`: one colour for each person, from their name |
| `react` | `DocxEditor`, the editor with its interface, and the rules for link addresses |
| `collab-deps` | Yjs and the Hocuspocus provider, exported again for a host that does not list them itself |

Some modules run with no page. The demo's Node programs use `engine`, `collab`, `collab-deps`, `blocks`, `markup`, `measure` and `paginate`. `fonts`, `paint`, `surface` and `react` draw, so they need a browser.

## What a host provides

- **The WebAssembly module.** In a browser, `loadDocxEngine()` fetches `docx_engine_wasm_bg.wasm` from beside the script that holds the engine's code. A bundler must put the file there, or the host passes its URL. In Node, pass the bytes. The package exports the file as `@mempipe/docxify-editor/docx_engine_wasm_bg.wasm`.
- **The fonts.** The host serves five Fontsource packages, each directory as it is: `arimo`, `caladea`, `carlito`, `cousine` and `tinos`. By default `fonts` loads their stylesheets from `./node_modules/@fontsource/<family>/` under the page's address. A host whose pages are not at one address serves them elsewhere and passes that address as `DocxEditor`'s `fonts` prop, or as `options.fonts` to `Surface.open`: with `fonts="/fonts/"`, Carlito's regular face is fetched from `/fonts/carlito/400.css`.
- **React.** `react` and `react-dom`, 18 or 19, are peer dependencies of the `react` module. The other modules do not need them.
- **Yjs.** `yjs` 13.6.8 or later below 14, and `y-protocols` 1.0.6 or later below 2, are peer dependencies. A host that uses Yjs keeps its own version, and the editor and the Hocuspocus provider use that copy. Two copies in one page would stop a shared room from sharing. npm and pnpm install both packages when the host does not list them. A host whose package manager does not install peer dependencies, such as Yarn 1 or npm with `--legacy-peer-deps`, adds `yjs` and `y-protocols` itself. A host whose Yjs is out of range is told when it installs: npm refuses, and pnpm warns.
- **A bundler, or an import map.** The modules import ProseMirror, Yjs and the Hocuspocus provider by package name. An import map needs an entry for every bare name those packages import in turn, each pointing at its browser build. That includes every `lib0` subpath, such as `lib0/encoding`, and the provider's own dependencies. The prototype bundled Yjs and the provider to avoid listing theirs.
- **The third-party notices.** The package carries open-source work whose licenses ask that their notices go with every copy. `NOTICES.md` lists it, and `engine.notices()` returns the same text from inside the WebAssembly module. A host that serves the module makes those notices available to its users, for example behind a Licenses link. Its bundle also needs the license files of the packages it bundles, such as ProseMirror, Yjs and React. The Fontsource directories it serves keep their `LICENSE` files beside the fonts.

## Publishing

Raise the version in `package.json` on `main` first. Below `1.0.0`, a change that breaks a host raises the second number.

Then run the **Publish editor** workflow from the repository's Actions tab, on `main`. It builds, runs the package's checks, and publishes the version with provenance. npm trusts the workflow, so there is no token. The workflow stops if the version is already on npm.

The first version was published by hand, because npm sets up a trusted publisher only for a package that exists. The workflow runs `publish.sh`, and anyone with publish rights can run it the same way after `npm login`. `packages/editor/publish.sh --dry-run` lists what would ship. [Pipeline 00016](../../docs/pipelines/00016-published-editor-package/spec.md) records what ships and why.

## Building and checking

From the repository's root:

```bash
moon run editor:build
moon run editor:test
moon run editor:types
```

- `build` compiles the WebAssembly module, runs `wasm-bindgen` into `src/pkg/`, and compiles `src/` to `dist/` with the TypeScript compiler. A type error fails it.
- `test` runs the layout with a fixed measurer, where the editor places a typed change, a view-only session on a real replica, and the rules for link addresses. Node runs the sources directly. The component itself is checked in a browser, by the demo's `demo:browser`.
- `types` fails when `src/wire.generated.ts` is not what the Rust types generate. After changing a command or an inspection field, run `node src/generate-types.mjs` here.
