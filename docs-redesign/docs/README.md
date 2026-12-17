# FiveRust docs

Built with [mdBook](https://rust-lang.github.io/mdBook/) **0.4.52** (the custom theme targets the 0.4 series).

```bash
cargo install mdbook --version 0.4.52 --locked
cd docs
mdbook serve --open     # live preview
mdbook build            # output in docs/build
```

Theme: `theme/` (`css/variables.css` holds the colours for Light / Dark / Midnight, `css/components.css` the landing-page components).
