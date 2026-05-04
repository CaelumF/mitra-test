# Running the demo:

Importing the data
```bash
mitra() { cargo run -- "$@"; }
export -f mitra
chmod +x toImport/out/import.sh
bash ./toImport/out/import.sh
```
## 1. Start the servers:
```shell
npm --prefix ../mitra-web run build && cargo run -- server
```
```shell
npx coral-server@1.1.0 start --registry.enable-marketplace-agent-registry-source=true --auth.keys=dev
```
## 2. Visit page
go to http://localhost:8381