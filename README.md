3.5.4

```bash
# rm -rf jniLibs
# cargo ndk -t arm64-v8a -o jniLibs build
    Building arm64-v8a (aarch64-linux-android)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
     Copying libraries to /root/ndk-test/jniLibs
# tree jniLibs
jniLibs
└── arm64-v8a
    └── libndk_test_ffi.so
```


4.1.2

```bash
# rm -rf jniLibs
# cargo ndk -t arm64-v8a -o jniLibs build
    Building arm64-v8a (aarch64-linux-android)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Copying libraries to /root/ndk-test/jniLibs
# tree jniLibs
jniLibs
└── arm64-v8a
    ├── libndk_test_ffi.so
    └── libndk_test.so # Unexpected
```