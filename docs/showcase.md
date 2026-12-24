# Showcase

Every image is real program output, generated offline with no network and no keys. Test data is invented and keeps the real upstream layout.

```sh
docs/showcase/make-screenshots.sh           # both stages
docs/showcase/make-screenshots.sh --text    # run the commands (needs cargo)
docs/showcase/make-screenshots.sh --render  # SVG and PNG (needs rsvg-convert, from librsvg)
```

## Population decoded from an invented survey response

```sh
cargo run -q --example acs_showcase
```

![Population decoded from an invented survey response](showcase/acs_showcase.png)

## Business dynamics decoded from an invented response

```sh
cargo run -q --example bds_showcase
```

![Business dynamics decoded from an invented response](showcase/bds_showcase.png)
