# PNG_test
![photo_2023-08-07_12-06-04](https://github.com/Richard-exp/PNG_test/assets/82885191/1cc68553-ba60-4d17-8831-f04aa56c1196)



Counts the black pixels of a PNG image (pixel is black when the mean of R, G, B is `<= 42`).

## Try it without keys / hardware

Needs only Rust (`rustup`/`cargo`). The repository ships a small `example.png`:

```
cargo run
```

Expected output:

```
1068 pixels are black
```

Any other image: `cargo run -- path/to/image.png`. Tests (use an image generated in code): `cargo test`.
