step "Parts list and pkg-config file of the C library"
cargo build --offline --locked $J --release -p ricemath-qmc-capi
sbom_tmp=$(mktemp -d)
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$sbom_tmp"' EXIT
python3 -I tools/make_sbom.py ricemath-qmc-capi "$sbom_tmp/capi.cdx.json"
python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); assert d['bomFormat']=='CycloneDX' and d['metadata']['component']['name']=='ricemath-qmc-capi'" "$sbom_tmp/capi.cdx.json"
mkdir -p "$sbom_tmp/pkg/include" "$sbom_tmp/pkg/lib"
cp capi/include/*.h "$sbom_tmp/pkg/include/"
cp target/release/libricemath_qmc_capi.so "$sbom_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$sbom_tmp/pkg" ricemath_qmc_capi
export PKG_CONFIG_PATH="$sbom_tmp/pkg/lib/pkgconfig"
require_tool pkg-config
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(pkg-config --cflags --libs ricemath_qmc_capi) -Wl,-rpath,"$sbom_tmp/pkg/lib" -o "$sbom_tmp/example"
"$sbom_tmp/example" > "$sbom_tmp/example.out"
diff -u target/capi/example.expected "$sbom_tmp/example.out"
