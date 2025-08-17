default:
	rm -rf jniLibs
	cargo ndk -t arm64-v8a -o jniLibs build
	tree jniLibs