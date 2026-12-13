# @studio/react

studio-ui for React: the same tokens and components as `crates/ui`, for web apps.

- `src/generated/` (tokens.css, icons.ts) and `fonts/` are generated from `crates/ui` by
  `npm run sync`. Never edit them by hand; change the Rust source and sync. `npm run check` fails
  when they are out of date.
- `src/styles.css` holds the components' CSS; `src/components/index.tsx` the components. Each
  names the Rust file it mirrors, and reads only the tokens.

## Use

```sh
npm i @studio/react@file:../path/to/studio/web
```

```tsx
import '@studio/react/styles.css'
import { Button, Segmented, ChoiceRow } from '@studio/react'

// Put `st-root` on <body> (or a root element) for the page ground, ink and type.
<Button kind="primary" hint="↵">Start</Button>
```

The package ships TypeScript source, so the app's bundler compiles it. When it is linked from
outside the app's folder, let Vite serve it and resolve React from the app:

```ts
// vite.config.ts
resolve: { dedupe: ['react', 'react-dom'] },
server: { fs: { allow: ['.', realpathSync('node_modules/@studio/react')] } },
```

Light and dark follow the system; set `data-theme="light"` or `"dark"` on a root to fix one.

## What is here

Foundations: colour (every token in `color.rs`, as `var(--name)`), spacing (`--space-*`), radii
(`--radius-*`), type (`.st-title`, `.st-heading`, `.st-lead`, `.st-body`, `.st-body-strong`,
`.st-small`, `.st-small-strong`, `.st-mono`, and `--type-*` for `font:`), the named icons.

Components: `Button`, `Icon`, `Segmented`, `Chip`, `Card`, `ChoiceRow`, `Tag`, `Input`, `Switch`,
`ListRow`, `ListHeading`, `Pick`, `Clock`, `Trace`, `Reading`. The views (`crates/ui/src/views`)
and the rest of the components are not ported yet; port one when a web app needs it.
