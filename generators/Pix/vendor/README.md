**Languages:** [English](README.md) | [Português](README.pt-BR.md) | [Español](README.es.md)

# Vendored Pix crates

`pix-core` and `pix-brcode` are vendored, unmodified source copies from the
MIT-licensed [pixcli](https://github.com/pixcli/pixcli) project (version 0.0.2).
They are included so the Pix BR Code generator builds inside this repository
without an external checkout. See `LICENSE` in this directory.

The generator does not need to be rebuilt for the demo: the committed
`scenarios/payloads.pix.json` fixtures were produced by it.
