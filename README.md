# Computer Graphics: Principles and Practice

Independent study notes keyed to the **third edition** of *Computer Graphics: Principles and Practice*, by John E. Hughes, Andries van Dam, Morgan McGuire, David F. Sklar, James D. Foley, Steven K. Feiner, and Kurt Akeley. Addison-Wesley/Pearson, 2013 first printing (copyright 2014), ISBN 9780321399526.

The [publisher's detailed contents](https://ptgmedia.pearsoncmg.com/images/9780321399526/samplepages/0321399528.pdf) establish chapter and section order. The notes use original explanations and check questions. They are not the textbook, its exercise solutions, its sample programs, or an official companion. WPF and historical graphics interfaces are explained in context; the two labs below do not require them or a GPU.

## Read the notes

From the repository root:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/>. The static reader has chapter and section links, full-text search, syntax highlighting, and expandable Python and Rust previews. It loads its rendering libraries from a pinned CDN; the Markdown and runnable labs also work without the web reader. Start with the [reading map](chapters/start.md), or open the chapter files on GitHub.

## Run the examples

Python uses only the standard library. Rust has no crate dependencies.

```sh
for lab in raster slabs; do
  python3 "code/python/$lab.py" || exit 1
  rustc --edition=2021 -D warnings -O "code/rust/$lab.rs" -o "/tmp/cg-$lab" || exit 1
  "/tmp/cg-$lab" || exit 1
done
```

- [Shared-edge coverage](chapters/lab-raster.md): test ownership against half-open rectangles.
- [Ray–box intersection](chapters/lab-slabs.md): compare interval clipping with an independent rational reference.

The [MIT license](LICENSE) applies only to original material in this repository.
