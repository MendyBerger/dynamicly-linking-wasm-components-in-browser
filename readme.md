In `/host` and in `/guest`
```shell
cargo build --target wasm32-wasip2 --release
```

In root:
```shell
jco transpile host/target/wasm32-wasip2/release/host.wasm -o browser/host

jco transpile guest/target/wasm32-wasip2/release/guest.wasm -o browser/guest --map 'my-namespace:my-package/my-interface=../host/host.js#myInterface'
```

Then serve `/browser`
index.html should log 84 (42*2) in the console.
