# KiCad API sources

These files are from the KiCad repository.  They are manually updated when needed.
The repository is not included here as a submodule because (1) it's quite large,
and (2) it requires a lot of dependencies to build, and building is required to
create the enum definitions file.  So, the update step is done only by maintainers
of this crate, and users of the crate just get the pre-baked files here.

The `proto` directory comes from `api/proto` in the KiCad repo.

The file `enums/enums.json` is created by the `enum_definitions` target in KiCad.

To generate it, run something like this in a working directory:

```sh
git clone https://gitlab.com/kicad/code/kicad.git
mkdir kicad/build && cd kicad/build
cmake -G Ninja -DKICAD_BUILD_ENUM_EXPORTER=ON ..
ninja enum_definitions
```

This will place an updated file in `kicad/build/api/enums.json` that can be copied here.
